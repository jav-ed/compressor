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

impl cache_Summary {
    pub fn total_Hits(&self) -> usize {
        self.brotli_Hits + self.gzip_Hits + self.zstd_Hits
    }

    pub fn total_Misses(&self) -> usize {
        self.brotli_Misses + self.gzip_Misses + self.zstd_Misses
    }

    pub fn result_Label(&self) -> &'static str {
        match (self.total_Hits(), self.total_Misses()) {
            (_, 0) => "FULL CACHE REUSE: no asset was recompressed",
            (0, _) => "COLD CACHE: every sidecar was compressed and stored",
            _ => "PARTIAL CACHE REUSE: only cache misses were compressed",
        }
    }
}
