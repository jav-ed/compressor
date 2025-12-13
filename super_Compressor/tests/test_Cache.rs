#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use std::os::unix::fs::MetadataExt;
use tempfile::TempDir;

fn run_bin(current_dir: &std::path::Path, args: &[&str]) -> Vec<u8> {
    let mut cmd = cargo_bin_cmd!("super_Compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert().success().get_output().stdout.clone()
}

fn load_index_hash(project_root: &std::path::Path, file_key: &str, codec: &str) -> String {
    let index_path = project_root.join("Cache/Super_Compressor/index.json");
    let raw = std::fs::read(index_path).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    value
        .get(file_key)
        .and_then(|v| v.get(codec))
        .and_then(|v| v.as_str())
        .unwrap()
        .to_string()
}

#[test]
fn cache_hit_restores_artifact_hardlink() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('hello');").unwrap();

    run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--threads",
            "2",
            "--no-color",
        ],
    );

    // Simulate build wiping dist/ and regenerating original (uncompressed) assets.
    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('hello');").unwrap();

    let stdout = run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--threads",
            "2",
            "--no-color",
        ],
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_HIT"),
        "expected CACHE_HIT in stdout, got:\n{out_str}"
    );

    let hash = load_index_hash(root, file_rel, "brotli");
    let artifact = root.join(format!("Cache/Super_Compressor/artifacts/brotli/{hash}.br"));
    let dist_sidecar = dist.join(format!("{file_rel}.br"));

    let artifact_meta = std::fs::metadata(&artifact).unwrap();
    let dist_meta = std::fs::metadata(&dist_sidecar).unwrap();
    assert_eq!(artifact_meta.ino(), dist_meta.ino(), "expected hardlink (same inode)");
    assert!(artifact_meta.nlink() >= 2, "expected link count >= 2");
}

#[test]
fn cache_invalidation_on_file_change() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('v1');").unwrap();

    run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--threads",
            "2",
            "--no-color",
        ],
    );

    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('v2');").unwrap();

    let stdout = run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--threads",
            "2",
            "--no-color",
        ],
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_MISS"),
        "expected CACHE_MISS in stdout, got:\n{out_str}"
    );
}

#[test]
fn cache_invalidation_on_level_change() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('same');").unwrap();

    run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--brotli-level",
            "11",
            "--threads",
            "2",
            "--no-color",
        ],
    );

    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('same');").unwrap();

    let stdout = run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--brotli-level",
            "10",
            "--threads",
            "2",
            "--no-color",
        ],
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_MISS"),
        "expected CACHE_MISS on level change, got:\n{out_str}"
    );
}

