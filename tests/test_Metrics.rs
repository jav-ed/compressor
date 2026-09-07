#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use std::path::Path;
use tempfile::TempDir;

fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

#[test]
fn summary_contains_counts_and_ratios() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("a.txt"), "alpha").unwrap();
    std::fs::write(dist.join("b.js"), "beta").unwrap();

    let output = run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--gzip",
            "--zstd",
            "--threads",
            "2",
            "--no-color",
        ],
    )
    .success()
    .get_output()
    .stdout
    .clone();

    let out_str = String::from_utf8_lossy(&output);
    // Check summary labels exist
    let summary_present = out_str.contains("Compression Summary");
    let counts_present = out_str.contains("Sidecars produced (compressed or restored):");
    let ratios_present = out_str.contains("ratio");
    assert!(
        summary_present && counts_present && ratios_present,
        "summary missing fields"
    );
}
