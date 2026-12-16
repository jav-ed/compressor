#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::input_Formats;

// Single responsibility: collect the input files for later compression phases.
// Which extensions are inputs is owned by input_Formats.
pub fn discover_Compressible_Files(
    target_Dir: &Path,
    additional: &[String],
) -> Result<Vec<PathBuf>, String> {
    let mut extensions = BTreeSet::new();
    for extension in additional {
        extensions.insert(input_Formats::validate_Opt_In_Extension(extension)?);
    }
    let mut discovered_Files = Vec::new();
    for result in WalkDir::new(target_Dir) {
        let entry = result.map_err(|error| {
            format!(
                "Input discovery failed below {}: {error}",
                target_Dir.display()
            )
        })?;
        if !entry.file_type().is_file() || is_Hidden_File(entry.file_name()) {
            continue;
        }
        let extension = entry.path().extension();
        let included = extension
            .and_then(OsStr::to_str)
            .is_some_and(|value| extensions.contains(&value.to_ascii_lowercase()));
        if input_Formats::is_Default_Extension(extension) || included {
            discovered_Files.push(entry.into_path());
        }
    }

    discovered_Files.sort();

    println!("----------------------------------------");
    println!("File Discovery Completed");
    println!("Target Directory : {}", target_Dir.display());
    println!("Total Files Found: {}", discovered_Files.len());
    if !discovered_Files.is_empty() {
        println!();
        println!("Examples:");
        for path in discovered_Files.iter().take(10) {
            println!(" - {}", path.display());
        }
    }
    println!("----------------------------------------");

    Ok(discovered_Files)
}

fn is_Hidden_File(file_Name: &OsStr) -> bool {
    file_Name
        .to_str()
        .map(|name_Str| name_Str.starts_with('.'))
        .unwrap_or(false)
}
