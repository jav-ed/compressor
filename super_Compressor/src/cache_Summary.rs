#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

// Task_13 cache summary counters.
//
// We keep these in a dedicated type so:
// - `main.rs` stays small and readable
// - codec phases can update counts without inventing ad-hoc variables
#[derive(Default)]
pub struct cache_Summary {
    pub brotli_Hits: usize,
    pub brotli_Misses: usize,
    pub gzip_Hits: usize,
    pub gzip_Misses: usize,
    pub zstd_Hits: usize,
    pub zstd_Misses: usize,
}

