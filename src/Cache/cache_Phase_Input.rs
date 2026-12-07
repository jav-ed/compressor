use std::path::{Path, PathBuf};

use crate::{cache_Manager::cache_Paths, metrics::compression_Metrics};

// Every codec phase uses the same discovered files and run-wide settings.
pub struct cache_Phase_Input<'a> {
    pub dir_Path: &'a Path,
    pub discovered_Files: &'a [PathBuf],
    pub resolved_Threads: usize,
    pub io_Threads: usize,
    pub b_Enable_Cache: bool,
    pub b_Force_Recompress: bool,
    pub b_Allow_Copy_Fallback: bool,
    pub cache_Paths_Instance: Option<&'a cache_Paths>,
    pub metrics_Instance: &'a compression_Metrics,
}
