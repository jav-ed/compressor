#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tempfile::Builder;

use crate::sidecar_Publication::{publish_File_With_Mode, replace_Staged_File};

#[derive(Debug, Clone, Copy)]
pub enum codec_Kind {
    Brotli,
    Gzip,
    Zstd,
}

impl codec_Kind {
    pub fn cache_Subdir(&self) -> &'static str {
        match self {
            codec_Kind::Brotli => "brotli",
            codec_Kind::Gzip => "gzip",
            codec_Kind::Zstd => "zstd",
        }
    }

    pub fn sidecar_Extension(&self) -> &'static str {
        match self {
            codec_Kind::Brotli => "br",
            codec_Kind::Gzip => "gz",
            codec_Kind::Zstd => "zst",
        }
    }
}

#[derive(Debug, Clone)]
pub struct cache_Paths {
    pub index_Path: PathBuf,
    pub artifacts_Base_Dir: PathBuf,
}

impl cache_Paths {
    pub fn resolve(
        target_Dir_Path: &Path,
        explicit_Cache_Dir: Option<&Path>,
    ) -> Result<Self, String> {
        let cwd = std::env::current_dir()
            .map_err(|error| format!("Failed to read the current directory: {error}"))?;
        let canonical_Cwd = fs::canonicalize(&cwd)
            .map_err(|error| format!("Failed to canonicalize {}: {error}", cwd.display()))?;
        let absolute_Target_Dir = if target_Dir_Path.is_absolute() {
            target_Dir_Path.to_path_buf()
        } else {
            canonical_Cwd.join(target_Dir_Path)
        };

        let canonical_Target_Dir = fs::canonicalize(&absolute_Target_Dir).map_err(|error| {
            format!(
                "Failed to canonicalize target dir {}: {error}",
                absolute_Target_Dir.display()
            )
        })?;

        let base = if let Some(cache_Dir) = explicit_Cache_Dir {
            let absolute_Cache_Dir = if cache_Dir.is_absolute() {
                cache_Dir.to_path_buf()
            } else {
                canonical_Cwd.join(cache_Dir)
            };

            // A cache inside the build output would be wiped by the next build and could be
            // discovered or packaged as a release artifact.
            if absolute_Cache_Dir.starts_with(&canonical_Target_Dir) {
                return Err(format!(
                    "Explicit cache directory {} must be outside compressed output {}.",
                    absolute_Cache_Dir.display(),
                    canonical_Target_Dir.display()
                ));
            }

            absolute_Cache_Dir
        } else {
            let project_Root = canonical_Target_Dir.parent().ok_or_else(|| {
                format!(
                    "Target dir has no parent from which to derive Cache/Super_Compressor: {}",
                    canonical_Target_Dir.display()
                )
            })?;
            project_Root.join("Cache").join("Super_Compressor")
        };

        Ok(Self {
            index_Path: base.join("index.json"),
            artifacts_Base_Dir: base.join("artifacts"),
        })
    }

    pub fn artifact_Path(&self, codec: codec_Kind, hash: &str) -> PathBuf {
        self.artifacts_Base_Dir
            .join(codec.cache_Subdir())
            .join(format!("{hash}.{}", codec.sidecar_Extension()))
    }
}

pub fn sidecar_Output_Path(input_Path: &Path, codec: codec_Kind) -> Result<PathBuf, String> {
    let file_Name = input_Path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid UTF-8 in file name: {}", input_Path.display()))?;

    let parent_Dir = input_Path.parent().unwrap_or_else(|| Path::new("."));
    Ok(parent_Dir.join(format!("{file_Name}.{}", codec.sidecar_Extension())))
}

pub fn restore_Sidecar_From_Cache(
    cache_Artifact_Path: &Path,
    dist_Output_Path: &Path,
    b_Allow_Copy_Fallback: bool,
) -> Result<(), String> {
    // Invariant: destination sidecar must not already exist.
    // We do not overwrite or delete silently; if this happens it's a logic/environment issue.
    if dist_Output_Path.exists() {
        return Err(format!(
            "Destination already exists (invariant violation): {}",
            dist_Output_Path.display()
        ));
    }

    // Default strategy: hardlink restore (fast, zero-copy, same inode).
    // This is mandatory by default and must fail loudly if the environment breaks the invariant.
    match fs::hard_link(cache_Artifact_Path, dist_Output_Path) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.kind() == io::ErrorKind::AlreadyExists {
                return Err(format!(
                    "Destination already exists (invariant violation): {}",
                    dist_Output_Path.display()
                ));
            }

            if !b_Allow_Copy_Fallback {
                if error.kind() == io::ErrorKind::CrossesDevices {
                    return Err(format!(
                        "Hardlink restore failed with EXDEV (cache + dist must be same filesystem): cache={} dist={} (fix: ensure both paths are on the same mount, or pass --allow-copy-fallback)",
                        cache_Artifact_Path.display(),
                        dist_Output_Path.display()
                    ));
                }

                return Err(format!(
                    "Hardlink restore failed: cache={} dist={} error={}",
                    cache_Artifact_Path.display(),
                    dist_Output_Path.display(),
                    error
                ));
            }

            eprintln!(
                "[Cache] WARN: hardlink failed, using copy fallback: cache={} dist={} error={}",
                cache_Artifact_Path.display(),
                dist_Output_Path.display(),
                error
            );

            // Copy fallback is a byte-for-byte copy (no recompression). It is opt-in only.
            match publish_Copy(cache_Artifact_Path, dist_Output_Path, false) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(format!(
                    "Destination already exists (invariant violation): {}",
                    dist_Output_Path.display()
                )),
                Err(copy_Error) => Err(format!(
                    "Copy fallback failed: cache={} dist={} error={}",
                    cache_Artifact_Path.display(),
                    dist_Output_Path.display(),
                    copy_Error
                )),
            }
        }
    }
}

pub fn store_Artifact_From_Dist(
    dist_Output_Path: &Path,
    cache_Artifact_Path: &Path,
    b_Allow_Copy_Fallback: bool,
    b_Replace_Artifact: bool,
) -> Result<(), String> {
    // Keep an existing content-addressed artifact unless a forced run is repairing it.
    if !b_Replace_Artifact && cache_Artifact_Path.exists() {
        return Ok(());
    }

    let parent = cache_Artifact_Path.parent().ok_or_else(|| {
        format!(
            "Cache artifact has no parent directory: {}",
            cache_Artifact_Path.display()
        )
    })?;
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "Failed to create cache artifacts directory {}: {error}",
            parent.display()
        )
    })?;

    let link_Result = if b_Replace_Artifact {
        // Rename changes the cached name to the fresh inode. Other links keep their old inode.
        let temporary = Builder::new()
            .prefix(".compressor-")
            .make_in(parent, |path| fs::hard_link(dist_Output_Path, path));
        match temporary {
            Ok(link) => {
                return replace_Staged_File(link, cache_Artifact_Path).map_err(|error| {
                    format!(
                        "Failed to replace cache artifact {} from {}: {error}",
                        cache_Artifact_Path.display(),
                        dist_Output_Path.display()
                    )
                });
            }
            Err(error) => Err(error),
        }
    } else {
        fs::hard_link(dist_Output_Path, cache_Artifact_Path)
    };

    match link_Result {
        Ok(()) => Ok(()),
        Err(error) => {
            if !b_Replace_Artifact && error.kind() == io::ErrorKind::AlreadyExists {
                return Ok(());
            }

            if !b_Allow_Copy_Fallback {
                if error.kind() == io::ErrorKind::CrossesDevices {
                    return Err(format!(
                        "Hardlink cache store failed with EXDEV (cache + dist must be same filesystem): dist={} cache={} (fix: ensure both paths are on the same mount, or pass --allow-copy-fallback)",
                        dist_Output_Path.display(),
                        cache_Artifact_Path.display()
                    ));
                }

                return Err(format!(
                    "Hardlink cache store failed: dist={} cache={} error={}",
                    dist_Output_Path.display(),
                    cache_Artifact_Path.display(),
                    error
                ));
            }

            eprintln!(
                "[Cache] WARN: hardlink failed, using copy fallback: dist={} cache={} error={}",
                dist_Output_Path.display(),
                cache_Artifact_Path.display(),
                error
            );

            match publish_Copy(dist_Output_Path, cache_Artifact_Path, b_Replace_Artifact) {
                Ok(()) => Ok(()),
                // Another store may already have published this content-addressed artifact.
                Err(error)
                    if !b_Replace_Artifact && error.kind() == io::ErrorKind::AlreadyExists =>
                {
                    Ok(())
                }
                Err(copy_Error) => Err(format!(
                    "Copy fallback failed: dist={} cache={} error={}",
                    dist_Output_Path.display(),
                    cache_Artifact_Path.display(),
                    copy_Error
                )),
            }
        }
    }
}

fn publish_Copy(
    source_Path: &Path,
    destination_Path: &Path,
    b_Replace_Existing: bool,
) -> io::Result<()> {
    let mut source = fs::File::open(source_Path)?;
    let permissions = source.metadata()?.permissions();
    publish_File_With_Mode(
        destination_Path,
        |destination| {
            io::copy(&mut source, destination)?;
            destination.set_permissions(permissions)
        },
        b_Replace_Existing,
    )
}
