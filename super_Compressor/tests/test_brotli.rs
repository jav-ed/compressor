#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use similar_asserts::assert_eq;
use tempfile::TempDir;

fn run_bin(args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("super_Compressor");
    cmd.args(args);
    cmd.assert()
}

#[test]
fn brotli_matches_golden() {
    let tmp = TempDir::new().unwrap();
    let input = tmp.path().join("input_file_1.txt");
    std::fs::copy(
        "tests/golden/input_file_1.txt",
        &input,
    )
    .unwrap();

    run_bin(&[
        "--dir",
        tmp.path().to_str().unwrap(),
        "--brotli",
        "--no-gzip",
        "--no-zstd",
        "--threads",
        "2",
        "--no-color",
    ])
    .success();

    let produced = std::fs::read(input.with_extension("txt.br")).unwrap();
    let golden = std::fs::read("tests/golden/input_file_1.txt.br").unwrap();
    assert_eq!(produced, golden);
}
