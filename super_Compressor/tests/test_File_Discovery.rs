#![allow(non_snake_case)]

use tempfile::TempDir;
use walkdir::WalkDir;
use assert_cmd::cargo::cargo_bin_cmd;
use std::path::Path;

// Helper to run the binary with common flags.
fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("super_Compressor");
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

    run_bin(root, &[
        "--dir",
        root.to_str().unwrap(),
        "--brotli",
        "--no-gzip",
        "--no-zstd",
        "--no-cache",
        "--threads",
        "2",
        "--no-color",
    ])
    .success();

    // Expect only compressible sidecars (html, css, js, txt) including nested txt.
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
    // Should produce 4 .br files (index.html, style.css, script.js, nested/inner.txt)
    assert_eq!(sidecar_Count, 4);
}

