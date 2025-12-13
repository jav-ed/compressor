#![allow(non_snake_case)]

use super_Compressor::level_Config::{normalize_Brotli_Level, normalize_Gzip_Level, normalize_Zstd_Level};

#[test]
fn brotli_level_clamped() {
    assert_eq!(normalize_Brotli_Level(11), 11);
    assert_eq!(normalize_Brotli_Level(0), 0);
    assert_eq!(normalize_Brotli_Level(99), 11);
}

#[test]
fn gzip_level_clamped() {
    assert_eq!(normalize_Gzip_Level(12), 12);
    assert_eq!(normalize_Gzip_Level(1), 1);
    assert_eq!(normalize_Gzip_Level(0), 12);
    assert_eq!(normalize_Gzip_Level(99), 12);
}

#[test]
fn zstd_level_clamped() {
    assert_eq!(normalize_Zstd_Level(19), 19);
    assert_eq!(normalize_Zstd_Level(1), 1);
    assert_eq!(normalize_Zstd_Level(0), 19);
    assert_eq!(normalize_Zstd_Level(99), 19);
}
