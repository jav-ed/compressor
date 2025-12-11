#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use tempfile::TempDir;

fn run_bin(args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("super_Compressor");
    cmd.args(args);
    cmd.assert()
}

fn assert_skip_preserves_sidecar(codec_flag: &str, sidecar_ext: &str) {
    let tmp = TempDir::new().unwrap();
    let input = tmp.path().join("example.js");
    let sidecar = tmp.path().join(format!("example.js.{sidecar_ext}"));
    std::fs::write(&input, "console.log('hello');").unwrap();
    std::fs::write(&sidecar, "existing").unwrap();
    let before = std::fs::read(&sidecar).unwrap();

    run_bin(&[
        "--dir",
        tmp.path().to_str().unwrap(),
        codec_flag,
        "--threads",
        "2",
        "--no-color",
    ])
    .success();

    let after = std::fs::read(&sidecar).unwrap();
    assert_eq!(before, after, "sidecar should not be overwritten for skip");
}

#[test]
fn brotli_respects_skip() {
    assert_skip_preserves_sidecar("--brotli", "br");
}

#[test]
fn gzip_respects_skip() {
    assert_skip_preserves_sidecar("--gzip", "gz");
}

#[test]
fn zstd_respects_skip() {
    assert_skip_preserves_sidecar("--zstd", "zst");
}
