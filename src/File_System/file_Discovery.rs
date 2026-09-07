#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

// Single responsibility: collect HTTP-compressible files for later compression phases.
const compressible_Extensions: [&str; 10] = [
    "html", "css", "js", "mjs", "cjs", "json", "svg", "xml", "txt", "wasm",
];

pub fn discover_Compressible_Files(target_Dir: &Path) -> Vec<PathBuf> {
    let mut discovered_Files: Vec<PathBuf> = WalkDir::new(target_Dir)
        .into_iter()
        .filter_map(|entry_Result| entry_Result.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| !is_Hidden_File(entry.file_name()))
        .filter(|entry| is_Compressible_Extension(entry.path().extension()))
        .map(|entry| entry.into_path())
        .collect();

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

    discovered_Files
}

fn is_Compressible_Extension(ext: Option<&OsStr>) -> bool {
    ext.and_then(|val| val.to_str())
        .map(|ext_Str| {
            compressible_Extensions
                .iter()
                .any(|allowed_Ext| ext_Str.eq_ignore_ascii_case(allowed_Ext))
        })
        .unwrap_or(false)
}

fn is_Hidden_File(file_Name: &OsStr) -> bool {
    file_Name
        .to_str()
        .map(|name_Str| name_Str.starts_with('.'))
        .unwrap_or(false)
}
