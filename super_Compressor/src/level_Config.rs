#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

// Normalize Brotli level: range 0–11, default 11 on invalid.
pub fn normalize_Brotli_Level(level: u32) -> u32 {
    if level > 11 {
        eprintln!("Invalid --brotli-level {}; using 11", level);
        11
    } else {
        level
    }
}

// Normalize gzip (libdeflate) level: range 1–12, default 12 on invalid.
pub fn normalize_Gzip_Level(level: u32) -> u32 {
    if level == 0 || level > 12 {
        eprintln!("Invalid --gzip-level {}; using 12", level);
        12
    } else {
        level
    }
}

// Normalize zstd level: range 1–22, default 19 on invalid.
pub fn normalize_Zstd_Level(level: i32) -> i32 {
    if level < 1 || level > 22 {
        eprintln!("Invalid --zstd-level {}; using 19", level);
        19
    } else {
        level
    }
}
