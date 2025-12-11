#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use tempfile::TempDir;
use walkdir::WalkDir;

fn run_bin(args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("super_Compressor");
    cmd.args(args);
    cmd.assert()
}

#[test]
fn cli_errors_on_missing_dir_flag() {
    cargo_bin_cmd!("super_Compressor")
        .arg("--brotli")
        .assert()
        .failure();
}

#[test]
fn cli_errors_on_nonexistent_dir() {
    run_bin(&["--dir", "not_real_dir", "--brotli", "--no-color"]).failure();
}

#[test]
fn cli_runs_all_codecs_parallel_and_produces_sidecars() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root).unwrap();
    for i in 0..100 {
        let file_path = root.join(format!("file_{i}.txt"));
        std::fs::write(file_path, format!("content_{i}")).unwrap();
    }

    run_bin(&[
        "--dir",
        root.to_str().unwrap(),
        "--brotli",
        "--gzip",
        "--zstd",
        "--threads",
        "8",
        "--no-color",
    ])
    .success();

    let mut br = 0;
    let mut gz = 0;
    let mut zst = 0;
    for entry in WalkDir::new(root) {
        let entry = entry.unwrap();
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy();
            if name.ends_with(".br") {
                br += 1;
            } else if name.ends_with(".gz") {
                gz += 1;
            } else if name.ends_with(".zst") {
                zst += 1;
            }
        }
    }

    assert_eq!(br, 100);
    assert_eq!(gz, 100);
    assert_eq!(zst, 100);
}

#[test]
fn no_color_flag_removes_ansi_sequences() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::write(root.join("file.txt"), "hello").unwrap();

    let output = run_bin(&[
        "--dir",
        root.to_str().unwrap(),
        "--brotli",
        "--no-gzip",
        "--no-zstd",
        "--threads",
        "2",
        "--no-color",
    ])
    .get_output()
    .stdout
    .clone();

    let as_str = String::from_utf8_lossy(&output);
    assert!(
        !as_str.contains("\u{1b}["),
        "ANSI escape sequences should be disabled with --no-color"
    );
}
