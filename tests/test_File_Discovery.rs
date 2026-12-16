#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use std::path::Path;
use tempfile::TempDir;
use walkdir::WalkDir;

// Helper to run the binary with common flags.
fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

#[test]
fn discovery_finds_only_supported_extensions_and_recurses() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    // Seed files
    std::fs::write(root.join("index.html"), "<html>").unwrap();
    std::fs::write(root.join("style.css"), "body{}").unwrap();
    std::fs::write(root.join("script.js"), "console.log(1);").unwrap();
    std::fs::write(root.join("logo.png"), "png").unwrap();
    std::fs::write(root.join(".DS_Store"), "noise").unwrap();
    std::fs::create_dir_all(root.join("nested")).unwrap();
    std::fs::write(root.join("nested/inner.txt"), "inner").unwrap();
    std::fs::write(root.join("nested/page.md"), "# Page").unwrap();
    std::fs::write(root.join("codec.wasm"), b"\0asm\x01\0\0\0").unwrap();
    std::fs::write(root.join("nested/codec.WASM"), b"\0asm\x01\0\0\0").unwrap();

    run_bin(
        root,
        &[
            "--dir",
            root.to_str().unwrap(),
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--no-cache",
            "--threads",
            "2",
            "--no-color",
        ],
    )
    .success();

    // Include binary WASM and uppercase extensions; leave images and hidden files alone.
    let mut sidecar_Count = 0;
    for entry in WalkDir::new(root) {
        let entry = entry.unwrap();
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy();
            if name.ends_with(".br") || name.ends_with(".gz") || name.ends_with(".zst") {
                sidecar_Count += 1;
                assert!(
                    name.ends_with(".br"),
                    "unexpected sidecar extension: {}",
                    name
                );
            }
        }
    }
    // Five text assets (Markdown included) and two WASM assets must be discovered.
    assert_eq!(sidecar_Count, 7);
}

// Counts sidecars of any codec below root.
fn count_Sidecars(root: &Path) -> usize {
    WalkDir::new(root)
        .into_iter()
        .map(Result::unwrap)
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy();
            name.ends_with(".br") || name.ends_with(".gz") || name.ends_with(".zst")
        })
        .count()
}

// Rule: --include-extension is an allow-list, so already-compressed media and archives
// (which only grow and could break byte ranges) and any unlisted extension stop the run
// before a sidecar is written. Rating 8: the gap was real, ogg/opus shipped larger sidecars.
#[test]
fn opt_in_refuses_compressed_and_unlisted_extensions() {
    for extension in [
        "ogg", "opus", "webm", "m4a", "aac", "flac", "mkv", "mov", "jxl", "heic", "apk", "jar",
        "png", "br", "woff2", "bin",
    ] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        std::fs::write(root.join(format!("media.{extension}")), vec![7u8; 4000]).unwrap();
        std::fs::write(root.join("index.html"), "<html>").unwrap();

        run_bin(
            root,
            &[
                "--dir",
                root.to_str().unwrap(),
                "--include-extension",
                &extension.to_ascii_uppercase(),
                "--no-cache",
                "--no-color",
            ],
        )
        .failure()
        .stderr(predicates::str::contains(format!(
            "--include-extension '{extension}' is not a supported input"
        )));
        // Only the two seeded files remain: nothing was written.
        assert_eq!(
            std::fs::read_dir(root).unwrap().count(),
            2,
            "{extension} must write nothing"
        );
    }
}

// Rule: every allow-listed opt-in is accepted and compressed, so the callers' packs
// (so, jsonl, ttf) and site builds (webmanifest) keep working. Rating 7.
#[test]
fn opt_in_accepts_allow_listed_extensions() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let allowed = [
        "csv",
        "tsv",
        "map",
        "otf",
        "ttf",
        "so",
        "jsonl",
        "webmanifest",
        "py",
        "rs",
        "ts",
        "tsx",
        "jsx",
        "kt",
        "kts",
        "go",
        "toml",
        "yaml",
        "yml",
        "sh",
        "sql",
    ];
    for extension in allowed {
        std::fs::write(
            root.join(format!("data.{extension}")),
            "a,b,c\n".repeat(200),
        )
        .unwrap();
    }

    run_bin(
        root,
        &[
            "--dir",
            root.to_str().unwrap(),
            "--include-extension",
            &allowed.join(","),
            "--no-gzip",
            "--no-zstd",
            "--no-cache",
            "--no-color",
        ],
    )
    .success();
    assert_eq!(count_Sidecars(root), allowed.len());
}
