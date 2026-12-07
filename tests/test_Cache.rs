#![allow(non_snake_case)]

use assert_cmd::cargo::cargo_bin_cmd;
use std::os::unix::fs::MetadataExt;
use tempfile::TempDir;

fn run_bin(current_dir: &std::path::Path, args: &[&str]) -> Vec<u8> {
    let mut cmd = cargo_bin_cmd!("compressor");
    cmd.current_dir(current_dir);
    cmd.args(args);
    cmd.assert().success().get_output().stdout.clone()
}

fn load_index_hash(project_root: &std::path::Path, file_key: &str, codec: &str) -> String {
    let index_path = project_root.join("Cache/Super_Compressor/index.json");
    let raw = std::fs::read(index_path).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    value
        .get(file_key)
        .and_then(|v| v.get(codec))
        .and_then(|v| v.as_str())
        .unwrap()
        .to_string()
}

#[test]
fn cache_hit_restores_artifact_hardlink() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('hello');").unwrap();

    run_bin(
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
    );

    // Simulate build wiping dist/ and regenerating original (uncompressed) assets.
    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('hello');").unwrap();

    let stdout = run_bin(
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
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_HIT"),
        "expected CACHE_HIT in stdout, got:\n{out_str}"
    );

    let hash = load_index_hash(root, file_rel, "brotli");
    let artifact = root.join(format!("Cache/Super_Compressor/artifacts/brotli/{hash}.br"));
    let dist_sidecar = dist.join(format!("{file_rel}.br"));

    let artifact_meta = std::fs::metadata(&artifact).unwrap();
    let dist_meta = std::fs::metadata(&dist_sidecar).unwrap();
    assert_eq!(
        artifact_meta.ino(),
        dist_meta.ino(),
        "expected hardlink (same inode)"
    );
    assert!(artifact_meta.nlink() >= 2, "expected link count >= 2");
}

// 9/10. A forced repair must replace the cache inode and supply fresh bytes on the next hit.
#[test]
fn force_Recompress_Replaces_Artifact_For_The_Next_Hit() {
    let temp_Dir = TempDir::new().unwrap();
    let root = temp_Dir.path();
    for build in ["original", "forced", "warm"] {
        std::fs::create_dir(root.join(build)).unwrap();
        std::fs::write(root.join(build).join("input.txt"), "hello cache").unwrap();
    }

    run_bin(root, &["--dir", "original", "--threads", "1", "--no-color"]);
    let codecs = [
        ("brotli", "Brotli", "br"),
        ("gzip", "Gzip", "gz"),
        ("zstd", "Zstd", "zst"),
    ];
    let artifacts = codecs.map(|(codec, label, extension)| {
        let hash = load_index_hash(root, "input.txt", codec);
        let artifact = root.join(format!(
            "Cache/Super_Compressor/artifacts/{codec}/{hash}.{extension}"
        ));
        let fresh_Bytes = std::fs::read(&artifact).unwrap();
        let original_Inode = std::fs::metadata(&artifact).unwrap().ino();
        std::fs::write(&artifact, b"damaged").unwrap();
        (label, extension, artifact, fresh_Bytes, original_Inode)
    });

    let forced = run_bin(
        root,
        &[
            "--dir",
            "forced",
            "--force-recompress",
            "--threads",
            "1",
            "--no-color",
        ],
    );
    let warm = run_bin(root, &["--dir", "warm", "--threads", "1", "--no-color"]);
    for (label, extension, artifact, fresh_Bytes, original_Inode) in artifacts {
        let file_Name = format!("input.txt.{extension}");
        let original = root.join("original").join(&file_Name);
        let repaired_Inode = std::fs::metadata(&artifact).unwrap().ino();
        assert!(String::from_utf8_lossy(&forced).contains(&format!("[{label}] CACHE_MISS")));
        assert!(String::from_utf8_lossy(&warm).contains(&format!("[{label}] CACHE_HIT")));
        assert_eq!(std::fs::metadata(&original).unwrap().ino(), original_Inode);
        assert_ne!(repaired_Inode, original_Inode);
        assert_eq!(std::fs::read(&original).unwrap(), b"damaged");
        assert_eq!(std::fs::read(&artifact).unwrap(), fresh_Bytes);
        for build in ["forced", "warm"] {
            let sidecar = root.join(build).join(&file_Name);
            assert_eq!(std::fs::read(&sidecar).unwrap(), fresh_Bytes);
            assert_eq!(std::fs::metadata(sidecar).unwrap().ino(), repaired_Inode);
        }
    }
}

#[test]
fn cache_invalidation_on_file_change() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('v1');").unwrap();

    run_bin(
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
    );

    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('v2');").unwrap();

    let stdout = run_bin(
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
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_MISS"),
        "expected CACHE_MISS in stdout, got:\n{out_str}"
    );
}

#[test]
fn cache_invalidation_on_level_change() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).unwrap();

    let file_rel = "app.js";
    let file_path = dist.join(file_rel);
    std::fs::write(&file_path, "console.log('same');").unwrap();

    run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--brotli-level",
            "11",
            "--threads",
            "2",
            "--no-color",
        ],
    );

    std::fs::remove_dir_all(&dist).unwrap();
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(&file_path, "console.log('same');").unwrap();

    let stdout = run_bin(
        root,
        &[
            "--dir",
            "dist",
            "--brotli",
            "--no-gzip",
            "--no-zstd",
            "--brotli-level",
            "10",
            "--threads",
            "2",
            "--no-color",
        ],
    );
    let out_str = String::from_utf8_lossy(&stdout);
    assert!(
        out_str.contains("[Brotli] CACHE_MISS"),
        "expected CACHE_MISS on level change, got:\n{out_str}"
    );
}

#[test]
fn wasm_cache_restores_all_codecs_and_separates_brotli_modes() {
    use std::io::{BufReader, Read};

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dist = root.join("dist");
    std::fs::create_dir(&dist).unwrap();
    let original = b"\0asm\x01\0\0\0";
    // Equal bytes under different extensions must use distinct Brotli mode keys.
    for file in ["codec.wasm", "same-bytes.txt"] {
        std::fs::write(dist.join(file), original).unwrap();
    }
    let args = [
        "--dir",
        "dist",
        "--brotli",
        "--gzip",
        "--zstd",
        "--no-color",
    ];
    run_bin(root, &args);
    assert_ne!(
        load_index_hash(root, "codec.wasm", "brotli"),
        load_index_hash(root, "same-bytes.txt", "brotli")
    );

    // Model a fresh build with identical inputs and no pre-existing sidecars.
    for file in ["codec.wasm", "same-bytes.txt"] {
        for extension in ["br", "gz", "zst"] {
            std::fs::remove_file(dist.join(format!("{file}.{extension}"))).unwrap();
        }
    }
    let stdout = run_bin(root, &args);
    let output = String::from_utf8_lossy(&stdout);
    for codec in ["Brotli", "Gzip", "Zstd"] {
        assert_eq!(output.matches(&format!("[{codec}] CACHE_HIT")).count(), 2);
    }
    assert!(!output.contains("CACHE_MISS"));
    for (codec, extension) in [("brotli", "br"), ("gzip", "gz"), ("zstd", "zst")] {
        let hash = load_index_hash(root, "codec.wasm", codec);
        let artifact = root.join(format!(
            "Cache/Super_Compressor/artifacts/{codec}/{hash}.{extension}"
        ));
        assert_eq!(
            std::fs::metadata(artifact).unwrap().ino(),
            std::fs::metadata(dist.join(format!("codec.wasm.{extension}")))
                .unwrap()
                .ino()
        );
    }
    let file = std::fs::File::open(dist.join("codec.wasm.br")).unwrap();
    let mut decoded = Vec::new();
    brotlic::decode::DecompressorReader::new(BufReader::new(file))
        .read_to_end(&mut decoded)
        .unwrap();
    assert_eq!(decoded, original);
}
