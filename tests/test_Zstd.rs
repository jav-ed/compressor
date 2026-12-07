#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use similar_asserts::assert_eq;
use std::path::Path;
use tempfile::TempDir;

fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

#[test]
fn zstd_matches_golden() {
    let tmp = TempDir::new().unwrap();
    let dist = tmp.path().join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    let input = dist.join("input_file_1.txt");
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(manifest_dir.join("tests/golden/input_file_1.txt"), &input).unwrap();

    run_bin(
        tmp.path(),
        &[
            "--dir",
            "dist",
            "--zstd",
            "--no-brotli",
            "--no-gzip",
            "--threads",
            "2",
            "--no-color",
        ],
    )
    .success();

    let produced = std::fs::read(input.with_extension("txt.zst")).unwrap();
    let golden = std::fs::read(manifest_dir.join("tests/golden/input_file_1.txt.zst")).unwrap();
    assert_eq!(produced, golden);
}
