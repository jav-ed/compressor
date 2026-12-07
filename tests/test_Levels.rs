#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

// Level errors take precedence over input discovery and identify the flag, value and range (8/10).
#[test]
fn rejects_Out_Of_Range_Levels() {
    for (flag, values, range) in [
        (
            "--brotli-level",
            ["-1", "15", "18446744073709551616"],
            "0..=11",
        ),
        ("--gzip-level", ["0", "13", "4294967296"], "1..=12"),
        ("--zstd-level", ["-1", "23", "2147483648"], "1..=22"),
    ] {
        for value in values {
            cargo_bin_cmd!("compressor")
                .args([flag, value, "--dir", "unused", "--no-color"])
                .assert()
                .code(2)
                .stderr(contains(flag))
                .stderr(contains(format!("'{value}'")))
                .stderr(contains(range));
        }
    }
}

// Every codec accepts both endpoints, including Brotli level zero (7/10).
#[test]
fn accepts_Level_Boundaries() {
    let directory = tempfile::tempdir().unwrap();
    for (brotli, gzip, zstd) in [("0", "1", "1"), ("11", "12", "22")] {
        cargo_bin_cmd!("compressor")
            .arg("--dir")
            .arg(directory.path())
            .args([
                "--no-cache",
                "--brotli-level",
                brotli,
                "--gzip-level",
                gzip,
                "--zstd-level",
                zstd,
            ])
            .assert()
            .success();
    }
}
