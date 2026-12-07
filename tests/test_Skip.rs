#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use tempfile::TempDir;
use std::path::Path;

fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

fn assert_existing_sidecar_fails(codec_flag: &str, sidecar_ext: &str) {
    let tmp = TempDir::new().unwrap();
    let dist = tmp.path().join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    let input = dist.join("example.js");
    let sidecar = dist.join(format!("example.js.{sidecar_ext}"));
    std::fs::write(&input, "console.log('hello');").unwrap();
    std::fs::write(&sidecar, "existing").unwrap();

    run_bin(tmp.path(), &[
        "--dir",
        "dist",
        codec_flag,
        "--threads",
        "2",
        "--no-color",
    ])
    .failure()
    .stderr(contains("Destination sidecar already exists (invariant violation)"));
    assert_eq!(std::fs::read(&sidecar).unwrap(), b"existing");
}

#[test]
fn brotli_existing_sidecar_fails() {
    assert_existing_sidecar_fails("--brotli", "br");
}

#[test]
fn gzip_existing_sidecar_fails() {
    assert_existing_sidecar_fails("--gzip", "gz");
}

#[test]
fn zstd_existing_sidecar_fails() {
    assert_existing_sidecar_fails("--zstd", "zst");
}
