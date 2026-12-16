#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::ffi::OsStr;
use std::path::Path;

// The one place that says which files are inputs. Selection is an allow-list on purpose:
// a list of refused formats can never be complete, and an already-compressed file that
// slips through only grows under Brotli, gzip and Zstandard.

// md: docs sites serve Markdown copies of their pages to agents (/docs.md, /docs/<page>.md).
const default_Extensions: [&str; 11] = [
    "html", "css", "js", "mjs", "cjs", "json", "svg", "xml", "txt", "md", "wasm",
];

// Extensions a caller may add with --include-extension, each measured to shrink under all
// three codecs. `true` marks text, which Brotli encodes in text mode. Add an entry only
// after measuring that real files of the format get smaller.
// Code and config files (owner, 2026-12-16): real files came to 15-41% of their size under
// Brotli, 18-47% under gzip and Zstandard (Research/opt_In_Formats.md). Opt-in, so a site
// build's output stays the same.
const opt_In_Formats: [(&str, bool); 21] = [
    ("csv", true),
    ("go", true),
    ("jsonl", true),
    ("jsx", true),
    ("kt", true),
    ("kts", true),
    ("map", true),
    ("otf", false),
    ("py", true),
    ("rs", true),
    ("sh", true),
    ("so", false),
    ("sql", true),
    ("toml", true),
    ("ts", true),
    ("tsv", true),
    ("tsx", true),
    ("ttf", false),
    ("webmanifest", true),
    ("yaml", true),
    ("yml", true),
];

// Validate one --include-extension value and return it lowercased, or a hard error that
// names what is accepted.
pub fn validate_Opt_In_Extension(raw: &str) -> Result<String, String> {
    if raw.is_empty()
        || !raw
            .bytes()
            .all(|value| value.is_ascii_alphanumeric() || value == b'_' || value == b'-')
    {
        return Err(format!(
            "Invalid --include-extension '{raw}': use a bare ASCII extension without a dot or path"
        ));
    }

    let extension = raw.to_ascii_lowercase();
    if default_Extensions.contains(&extension.as_str())
        || opt_In_Formats.iter().any(|(name, _)| *name == extension)
    {
        return Ok(extension);
    }

    Err(format!(
        "--include-extension '{extension}' is not a supported input. {} Already-compressed formats (images, audio, video, archives, woff, pdf) are not inputs: Brotli, gzip and Zstandard only make them larger. A new extension is added in src/File_System/input_Formats.rs after measuring that its files shrink.",
        supported_List()
    ))
}

pub fn is_Default_Extension(extension: Option<&OsStr>) -> bool {
    extension.and_then(OsStr::to_str).is_some_and(|value| {
        default_Extensions
            .iter()
            .any(|allowed| value.eq_ignore_ascii_case(allowed))
    })
}

// Text mode for every default but wasm and for the opt-in formats marked text; binary
// inputs must not inherit the website text mode.
pub fn is_Text_File(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(OsStr::to_str) else {
        return false;
    };
    if extension.eq_ignore_ascii_case("wasm") {
        return false;
    }
    is_Default_Extension(path.extension())
        || opt_In_Formats
            .iter()
            .any(|(name, is_Text)| *is_Text && extension.eq_ignore_ascii_case(name))
}

fn supported_List() -> String {
    let opt_In: Vec<&str> = opt_In_Formats.iter().map(|(name, _)| *name).collect();
    format!(
        "Supported with --include-extension: {}. Always on: {}.",
        opt_In.join(", "),
        default_Extensions.join(", ")
    )
}
