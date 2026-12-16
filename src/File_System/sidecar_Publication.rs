use rustix::fs::{renameat_with, RenameFlags, CWD};
use std::fs::{self, File, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use tempfile::{Builder, NamedTempFile};

pub(crate) fn publish_File<T>(
    output_Path: &Path,
    write_Contents: impl FnOnce(&mut File) -> io::Result<T>,
) -> io::Result<T> {
    publish_File_With_Mode(output_Path, write_Contents, false)
}

pub(crate) fn publish_File_With_Mode<T>(
    output_Path: &Path,
    write_Contents: impl FnOnce(&mut File) -> io::Result<T>,
    b_Replace_Existing: bool,
) -> io::Result<T> {
    let parent_Dir = output_Path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    // Keep File::create's permissions (subject to umask) for web servers that read the output.
    let mut temporary = Builder::new()
        .prefix(".compressor-")
        .permissions(Permissions::from_mode(0o666))
        .tempfile_in(parent_Dir)
        .map_err(|error| io::Error::other(format!("Failed to create temporary output: {error}")))?;

    let write_Result = (|| {
        let result = write_Contents(temporary.as_file_mut())?;
        temporary.as_file().sync_all().map_err(|error| {
            io::Error::other(format!("Failed to sync temporary output: {error}"))
        })?;
        Ok(result)
    })();

    publish_Staged_File(temporary, output_Path, write_Result, b_Replace_Existing)
}

pub(crate) fn replace_Staged_File<F>(
    temporary: NamedTempFile<F>,
    output_Path: &Path,
) -> io::Result<()> {
    publish_Staged_File(temporary, output_Path, Ok(()), true)
}

fn publish_Staged_File<T, F>(
    mut temporary: NamedTempFile<F>,
    output_Path: &Path,
    write_Result: io::Result<T>,
    b_Replace_Existing: bool,
) -> io::Result<T> {
    let publication = write_Result.and_then(|result| {
        if b_Replace_Existing {
            fs::rename(temporary.path(), output_Path)?;
            return Ok(result);
        }
        // The copy fallback can use this even on a filesystem that cannot make hardlinks.
        renameat_with(
            CWD,
            temporary.path(),
            CWD,
            output_Path,
            RenameFlags::NOREPLACE,
        )
        .map_err(|error| {
            let error = io::Error::from(error);
            if error.kind() == io::ErrorKind::AlreadyExists {
                return error;
            }
            io::Error::other(format!("No-replace rename failed: {error}"))
        })?;
        Ok(result)
    });

    match publication {
        Ok(result) => {
            // Rename consumed the temporary name. It now belongs to any future creator.
            temporary.disable_cleanup(true);
            Ok(result)
        }
        Err(error) => {
            temporary.close().map_err(|cleanup_Error| {
                io::Error::other(format!(
                    "{error}. Failed to remove temporary output: {cleanup_Error}"
                ))
            })?;
            Err(error)
        }
    }
}

pub(crate) fn check_Sidecar_Destination(output_Path: &Path) -> Result<(), String> {
    // Fail quickly for an existing sidecar. The rename also checks for a concurrent writer.
    match fs::symlink_metadata(output_Path) {
        Ok(_) => Err(sidecar_Output_Error(
            output_Path,
            io::ErrorKind::AlreadyExists.into(),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "Failed to inspect sidecar destination {}: {error}",
            output_Path.display()
        )),
    }
}

// One wording for an occupied sidecar, whether it was found while compressing or while restoring a
// cache hit: the cause and the fix are the same.
pub(crate) fn sidecar_Exists_Message(output_Path: &Path) -> String {
    format!(
        "Sidecar already exists: {}. compressor does not replace a file it would write. Build into a fresh folder and let only one pipeline step compress it.",
        output_Path.display()
    )
}

pub(crate) fn sidecar_Output_Error(output_Path: &Path, error: io::Error) -> String {
    if error.kind() == io::ErrorKind::AlreadyExists {
        return sidecar_Exists_Message(output_Path);
    }
    format!(
        "Failed to publish output file {}: {error}",
        output_Path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    // Covers a destination appearing after the codec's preflight.
    #[test]
    fn keeps_The_Destination_Created_Before_Rename() {
        let temp_Dir = tempfile::tempdir().unwrap();
        let output_Path = temp_Dir.path().join("input.txt.br");
        let error = publish_File(&output_Path, |file| {
            file.write_all(b"new sidecar")?;
            fs::write(&output_Path, b"existing sidecar")
        })
        .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&output_Path).unwrap(), b"existing sidecar");
        assert_eq!(fs::read_dir(temp_Dir.path()).unwrap().count(), 1);
    }
}
