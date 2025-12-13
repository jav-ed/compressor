#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

// Linux errno for cross-device link.
//
// We treat EXDEV as a fatal invariant violation by default because Task 13 requires `dist/` and
// `Cache/Compressor/` to live on the same filesystem to enable hardlink restores.
//
// We use `raw_os_error == 18` because `std::io::ErrorKind::CrossDeviceLink` is not available on
// older toolchains.
const LINUX_EXDEV: i32 = 18;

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
    pub fn resolve_From_Target_Dir(target_Dir_Path: &Path) -> Result<Self, String> {
        // Task_13 alignment rule:
        // The cache location must be derived from `--dir`, not from CWD, so the "same filesystem"
        // hardlink invariant is explicit and not implicit.
        //
        // We treat the project root as the parent directory of `--dir`:
        //   <Project_Root>/dist/   (or any output dir)
        //   <Project_Root>/Cache/Compressor/
        //
        // This keeps the cache:
        // - project-local
        // - colocated with the build output
        // - strongly implying the same mount (required for hardlinks)
        let cwd = std::env::current_dir().map_err(|error| format!("Failed to get CWD: {error}"))?;
        let absolute_Target_Dir = if target_Dir_Path.is_absolute() {
            target_Dir_Path.to_path_buf()
        } else {
            cwd.join(target_Dir_Path)
        };

        // Canonicalize so relative paths and symlinks do not create multiple cache roots.
        // Failure here indicates a broken environment or invalid `--dir`.
        let canonical_Target_Dir = fs::canonicalize(&absolute_Target_Dir).map_err(|error| {
            format!(
                "Failed to canonicalize target dir {}: {error}",
                absolute_Target_Dir.display()
            )
        })?;

        let project_Root = canonical_Target_Dir
            .parent()
            .ok_or_else(|| format!("Target dir has no parent (cannot derive project root): {}", canonical_Target_Dir.display()))?;

        // Cache directory naming:
        // We intentionally keep this path project-local and explicit so pipeline users can reason
        // about filesystem invariants (hardlinks require same mount as `--dir`).
        let base = project_Root.join("Cache").join("Compressor");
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
                if error.raw_os_error() == Some(LINUX_EXDEV) {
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
            fs::copy(cache_Artifact_Path, dist_Output_Path).map_err(|copy_Error| {
                format!(
                    "Copy fallback failed: cache={} dist={} error={}",
                    cache_Artifact_Path.display(),
                    dist_Output_Path.display(),
                    copy_Error
                )
            })?;
            Ok(())
        }
    }
}

pub fn store_Artifact_From_Dist(
    dist_Output_Path: &Path,
    cache_Artifact_Path: &Path,
    b_Allow_Copy_Fallback: bool,
) -> Result<(), String> {
    // Cache store is best-effort with strong invariants:
    // - if artifact already exists, keep it (content addressed by hash)
    // - otherwise create parent dirs and hardlink from dist output into cache
    if cache_Artifact_Path.exists() {
        return Ok(());
    }

    if let Some(parent) = cache_Artifact_Path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "Failed to create cache artifacts directory {}: {error}",
                parent.display()
            )
        })?;
    }

    match fs::hard_link(dist_Output_Path, cache_Artifact_Path) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.kind() == io::ErrorKind::AlreadyExists {
                return Ok(());
            }

            if !b_Allow_Copy_Fallback {
                if error.raw_os_error() == Some(LINUX_EXDEV) {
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

            fs::copy(dist_Output_Path, cache_Artifact_Path).map_err(|copy_Error| {
                format!(
                    "Copy fallback failed: dist={} cache={} error={}",
                    dist_Output_Path.display(),
                    cache_Artifact_Path.display(),
                    copy_Error
                )
            })?;
            Ok(())
        }
    }
}
