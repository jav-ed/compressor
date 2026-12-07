#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use blake3::Hasher;

// Task 13 cache hashing.
//
// We cache compressed artifacts by a content+settings hash so we can restore the exact same output
// without recompressing after build tools wipe `dist/`.
//
// Hash inputs MUST include:
// - file content bytes
// - codec name
// - codec level + codec-specific parameters
// - cache schema version (so future changes invalidate automatically)
// - encoder revision when a codec's output changes independently
//
// This keeps cache reuse deterministic and safe: if anything relevant changes, the hash changes.
pub const CACHE_SCHEMA_VERSION: &str = "v1";
const BROTLI_ENCODER_REVISION: &str = "brotlic-0.8.4-c-1.2.1";

pub fn compute_Brotli_Cache_Hash(
    input_Bytes: &[u8],
    quality_Level: u32,
    lgwin_Value: u32,
    b_Text_Mode: bool,
) -> String {
    let mut hasher = Hasher::new();
    // Separator bytes prevent ambiguous concatenations when values vary in length.
    hasher.update(CACHE_SCHEMA_VERSION.as_bytes());
    hasher.update(&[0]);
    hasher.update(b"brotli");
    hasher.update(&[0]);
    // Drop old Brotli hits when encoder bytes change. Gzip and Zstandard keep their keys.
    hasher.update(BROTLI_ENCODER_REVISION.as_bytes());
    hasher.update(&[0]);
    hasher.update(&quality_Level.to_le_bytes());
    hasher.update(&lgwin_Value.to_le_bytes());
    hasher.update(&[u8::from(b_Text_Mode)]);
    hasher.update(input_Bytes);
    hasher.finalize().to_hex().to_string()
}

pub fn compute_Gzip_Cache_Hash(input_Bytes: &[u8], compression_Level: u32) -> String {
    let mut hasher = Hasher::new();
    hasher.update(CACHE_SCHEMA_VERSION.as_bytes());
    hasher.update(&[0]);
    hasher.update(b"gzip");
    hasher.update(&[0]);
    hasher.update(&compression_Level.to_le_bytes());
    hasher.update(input_Bytes);
    hasher.finalize().to_hex().to_string()
}

pub fn compute_Zstd_Cache_Hash(input_Bytes: &[u8], compression_Level: i32) -> String {
    let mut hasher = Hasher::new();
    hasher.update(CACHE_SCHEMA_VERSION.as_bytes());
    hasher.update(&[0]);
    hasher.update(b"zstd");
    hasher.update(&[0]);
    hasher.update(&compression_Level.to_le_bytes());
    hasher.update(input_Bytes);
    hasher.finalize().to_hex().to_string()
}
