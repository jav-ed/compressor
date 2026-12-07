#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

// Invalid values must fail before directory discovery and show the allowed values (8/10).
#[test]
fn rejects_Invalid_Thread_Counts() {
    let overflow = format!("{}0", usize::MAX);
    let allowed = format!("expected 'auto' or an integer in 1..={}", usize::MAX);
    for value in ["0", "many", "-1", "-many", "", "1.5", &overflow] {
        cargo_bin_cmd!("compressor")
            .args(["--threads", value, "--dir", "unused", "--no-color"])
            .assert()
            .code(2)
            .stderr(contains("--threads"))
            .stderr(contains(format!("'{value}'")))
            .stderr(contains(&allowed));
    }
}

// Explicit counts are used as supplied, and case-insensitive auto still works (7/10).
#[test]
fn accepts_Manual_And_Auto_Threads() {
    let directory = tempfile::tempdir().unwrap();
    for (value, message) in [
        ("1", "[Threads] Manual thread count: 1"),
        ("2", "[Threads] Manual thread count: 2"),
        ("auto", "[Threads] Auto-mode selected"),
        ("AUTO", "[Threads] Auto-mode selected"),
    ] {
        cargo_bin_cmd!("compressor")
            .arg("--dir")
            .arg(directory.path())
            .args(["--no-cache", "--threads", value])
            .assert()
            .success()
            .stdout(contains(message));
    }
}
