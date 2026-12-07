use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use std::os::unix::fs::MetadataExt;
use tempfile::TempDir;

fn legacy_Cache_Hash(codec: &str, settings: &[u8], input: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"v1\0");
    hasher.update(codec.as_bytes());
    hasher.update(&[0]);
    hasher.update(settings);
    hasher.update(input);
    hasher.finalize().to_hex().to_string()
}

// Build cache entries from the pre-migration key layout independently of the current code.
#[test]
fn legacy_Cache_Misses_Only_For_Brotli() {
    let temp_Dir = TempDir::new().unwrap();
    let root = temp_Dir.path();
    let dist = root.join("dist");
    let cache = root.join("Cache/Super_Compressor");
    let file = "input_file_1.txt";
    let input = include_bytes!("golden/input_file_1.txt");
    fs::create_dir(&dist).unwrap();
    fs::write(dist.join(file), input).unwrap();

    // Little-endian levels and, for Brotli, the window and text mode bit.
    let entries: [(_, _, _, &[u8], &[u8]); 3] = [
        (
            "brotli",
            "Brotli",
            "br",
            &[11, 0, 0, 0, 22, 0, 0, 0, 1],
            include_bytes!("golden/input_file_1.txt.br"),
        ),
        (
            "gzip",
            "Gzip",
            "gz",
            &12_u32.to_le_bytes(),
            include_bytes!("golden/input_file_1.txt.gz"),
        ),
        (
            "zstd",
            "Zstd",
            "zst",
            &19_i32.to_le_bytes(),
            include_bytes!("golden/input_file_1.txt.zst"),
        ),
    ];
    let mut index_Entries = serde_json::Map::new();
    for (codec, _, extension, settings, bytes) in entries {
        let hash = legacy_Cache_Hash(codec, settings, input);
        let codec_Dir = cache.join("artifacts").join(codec);
        fs::create_dir_all(&codec_Dir).unwrap();
        fs::write(codec_Dir.join(format!("{hash}.{extension}")), bytes).unwrap();
        index_Entries.insert(codec.to_owned(), hash.into());
    }
    let index_Path = cache.join("index.json");
    fs::write(
        &index_Path,
        serde_json::to_vec(&serde_json::json!({ file: index_Entries })).unwrap(),
    )
    .unwrap();

    let output = cargo_bin_cmd!("compressor")
        .current_dir(root)
        .args(["--dir", "dist", "--threads", "1", "--no-color"])
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&output.get_output().stdout);
    let index: serde_json::Value = serde_json::from_slice(&fs::read(index_Path).unwrap()).unwrap();

    for (codec, label, extension, settings, bytes) in entries {
        let old_Hash = legacy_Cache_Hash(codec, settings, input);
        let new_Hash = index[file][codec].as_str().unwrap();
        let artifact_Dir = cache.join("artifacts").join(codec);
        let old_Artifact = artifact_Dir.join(format!("{old_Hash}.{extension}"));
        let sidecar = dist.join(format!("{file}.{extension}"));
        let old_Inode = fs::metadata(old_Artifact).unwrap().ino();
        let current_Inode = fs::metadata(&sidecar).unwrap().ino();
        if codec == "brotli" {
            assert!(
                stdout.contains(&format!("[{label}] CACHE_MISS {file}")),
                "{stdout}"
            );
            assert_ne!(old_Hash, new_Hash);
            assert_ne!(old_Inode, current_Inode);
            let new_Artifact = artifact_Dir.join(format!("{new_Hash}.{extension}"));
            assert_eq!(fs::metadata(new_Artifact).unwrap().ino(), current_Inode);
        } else {
            assert!(
                stdout.contains(&format!("[{label}] CACHE_HIT  {file}")),
                "{stdout}"
            );
            assert_eq!(old_Hash, new_Hash);
            assert_eq!(old_Inode, current_Inode);
        }
        assert_eq!(fs::read(sidecar).unwrap(), bytes);
    }
}
