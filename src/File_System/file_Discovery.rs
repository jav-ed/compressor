#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

// Single responsibility: collect HTTP-compressible files for later compression phases.
// md: docs sites serve Markdown copies of their pages to agents (/docs.md, /docs/<page>.md).
const compressible_Extensions: [&str; 11] = [
    "html", "css", "js", "mjs", "cjs", "json", "svg", "xml", "txt", "md", "wasm",
];

pub fn discover_Compressible_Files(
    target_Dir: &Path,
    additional: &[String],
) -> Result<Vec<PathBuf>, String> {
    let mut extensions = BTreeSet::new();
    for extension in additional {
        if extension.is_empty()
            || !extension
                .bytes()
                .all(|value| value.is_ascii_alphanumeric() || value == b'_' || value == b'-')
        {
            return Err(format!("Invalid --include-extension '{extension}': use a bare ASCII extension without a dot or path"));
        }
        let extension = extension.to_ascii_lowercase();
        if [
            "br", "gz", "gzip", "zst", "xz", "bz2", "zip", "7z", "jpg", "jpeg", "png", "webp",
            "avif", "gif", "mp4", "mp3", "pdf", "woff", "woff2",
        ]
        .contains(&extension.as_str())
        {
            return Err(format!("--include-extension '{extension}' selects an already-compressed format; refusing recursive compression"));
        }
        extensions.insert(extension);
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
        if is_Compressible_Extension(extension) || included {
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

// Extra binary inputs must not inherit the website text mode; JSONL remains explicitly text.
pub fn is_Text_File(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("jsonl")
                || (is_Compressible_Extension(path.extension())
                    && !extension.eq_ignore_ascii_case("wasm"))
        })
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
