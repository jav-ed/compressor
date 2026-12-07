#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use similar_asserts::assert_eq;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn run_bin(current_dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert()
}

// The HTML output distinguishes the encoder versions. The Wasm fixture uses generic mode.
#[test]
fn brotli_matches_golden() {
    let tmp = TempDir::new().unwrap();
    let dist = tmp.path().join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    let golden_Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let fixtures = [
        "input_file_1.txt",
        "encoder_Revision.html",
        "binary_Asset.wasm",
    ];
    for file in fixtures {
        std::fs::copy(golden_Dir.join(file), dist.join(file)).unwrap();
    }

    run_bin(
        tmp.path(),
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--no-cache",
            "--threads",
            "2",
            "--no-color",
        ],
    )
    .success();

    for file in fixtures {
        let sidecar = format!("{file}.br");
        let produced = std::fs::read(dist.join(&sidecar)).unwrap();
        let golden = std::fs::read(golden_Dir.join(&sidecar)).unwrap();
        assert_eq!(produced, golden, "{sidecar}");
    }
}

// 9/10. The encoder can flush successfully and then fail when writing the stream ending.
#[test]
fn brotli_Final_Write_Failure_Leaves_No_Sidecar() {
    let temp_Dir = TempDir::new().unwrap();
    let input_Path = temp_Dir.path().join("input_file_1.txt");
    let output_Path = input_Path.with_extension("txt.br");
    std::fs::write(&input_Path, include_bytes!("golden/input_file_1.txt")).unwrap();
    let byte_Limit =
        libc::rlim_t::try_from(include_bytes!("golden/input_file_1.txt.br").len() - 1).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_compressor"));
    command.arg("--dir").arg(temp_Dir.path()).args([
        "--no-cache",
        "--no-gzip",
        "--no-zstd",
        "--threads",
        "1",
        "--no-color",
    ]);

    // Apply the OS failure to the CLI child only. Ignore SIGXFSZ so the encoder sees the write error.
    unsafe {
        command.pre_exec(move || {
            if libc::signal(libc::SIGXFSZ, libc::SIG_IGN) == libc::SIG_ERR {
                return Err(io::Error::last_os_error());
            }
            let limit = libc::rlimit {
                rlim_cur: byte_Limit,
                rlim_max: byte_Limit,
            };
            if libc::setrlimit(libc::RLIMIT_FSIZE, &limit) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let result = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("Failed to finish Brotli encoder"),
        "{stderr}"
    );
    assert!(stderr.contains(output_Path.to_str().unwrap()), "{stderr}");
    assert_eq!(std::fs::read_dir(temp_Dir.path()).unwrap().count(), 1);
}
