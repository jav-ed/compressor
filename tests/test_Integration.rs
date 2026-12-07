#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use compressor::thread_Config::{resolve_Thread_Count, thread_Mode};
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;
use walkdir::WalkDir;

fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

#[test]
fn cli_errors_on_missing_dir_flag() {
    cargo_bin_cmd!("compressor")
        .arg("--brotli")
        .assert()
        .failure();
}

#[test]
fn cli_Refuses_A_Run_With_Every_Codec_Off() {
    let tmp = TempDir::new().unwrap();
    std::fs::create_dir(tmp.path().join("dist")).unwrap();
    std::fs::write(tmp.path().join("dist/a.txt"), "hello").unwrap();
    run_bin(
        tmp.path(),
        &[
            "--dir",
            "dist",
            "--no-brotli",
            "--no-gzip",
            "--no-zstd",
            "--no-color",
        ],
    )
    .code(2)
    .stderr(contains("turn every codec off"));
    assert!(
        !tmp.path().join("Cache").exists(),
        "a refused run must not create the cache"
    );
    assert_eq!(
        std::fs::read_dir(tmp.path().join("dist")).unwrap().count(),
        1
    );
}

#[test]
fn cli_errors_on_nonexistent_dir() {
    let tmp = TempDir::new().unwrap();
    run_bin(
        tmp.path(),
        &["--dir", "not_real_dir", "--brotli", "--no-color"],
    )
    .code(1)
    .stderr(contains(
        "ERROR: Target directory does not exist or is not a directory: not_real_dir",
    ));
}

// 9/10. A completed report must not exist if the cache index fails after compression.
#[test]
fn index_Failure_Leaves_No_Completed_Report() {
    let temp_Dir = TempDir::new().unwrap();
    let root = temp_Dir.path();
    let dist = root.join("dist");
    std::fs::create_dir(&dist).unwrap();
    std::fs::write(dist.join("file.txt"), "hello").unwrap();
    std::fs::create_dir_all(root.join("cache/index.json")).unwrap();

    run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--cache-dir",
            "cache",
            "--report",
            "report.json",
            "--no-brotli",
            "--no-zstd",
            "--threads",
            "1",
            "--no-color",
        ],
    )
    .code(1)
    .stderr(contains("Cache index write failed"));

    assert!(dist.join("file.txt.gz").is_file());
    assert!(!root.join("report.json").try_exists().unwrap());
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

    run_bin(
        root,
        &[
            "--dir",
            root.to_str().unwrap(),
            "--brotli",
            "--gzip",
            "--zstd",
            "--no-cache",
            "--threads",
            "8",
            "--no-color",
        ],
    )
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
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("file.txt"), "hello").unwrap();

    let output = run_bin(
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
    )
    .get_output()
    .stdout
    .clone();

    let as_str = String::from_utf8_lossy(&output);
    assert!(
        !as_str.contains("\u{1b}["),
        "ANSI escape sequences should be disabled with --no-color"
    );
}

#[test]
fn test_auto_threads_does_not_exceed_files() {
    let detected = resolve_Thread_Count(&thread_Mode::Auto, 2);
    let physical_minus_one = num_cpus::get_physical().saturating_sub(1).max(1);
    assert!(
        (1..=2).contains(&detected),
        "threads should be between 1 and file count"
    );
    assert_eq!(detected, physical_minus_one.min(2));
}

#[test]
fn test_auto_threads_uses_physical_cores_limit() {
    let detected = resolve_Thread_Count(&thread_Mode::Auto, 50);
    let physical = num_cpus::get_physical().max(1);
    let expected = physical.saturating_sub(1).clamp(1, 50);
    assert_eq!(
        detected, expected,
        "auto threads should be capped by physical cores - 1"
    );
}
