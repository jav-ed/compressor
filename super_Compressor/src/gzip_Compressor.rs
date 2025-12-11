#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::ffi::c_void;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use libdeflate_sys::{
    libdeflate_alloc_compressor, libdeflate_free_compressor, libdeflate_gzip_compress,
    libdeflate_gzip_compress_bound,
};
use rayon::prelude::*;
use crate::log_Styles;
use crate::metrics::compression_Result;

// Configuration for gzip compression using libdeflate. Defaults favor maximum compression.
pub struct gzip_Config {
    pub compression_Level: u32, // Valid range: 1 - 12 for libdeflate
}

impl Default for gzip_Config {
    fn default() -> Self {
        Self { compression_Level: 12 }
    }
}

// Defensive guard to avoid double-compressing gzip files and already-compressed binaries.
pub fn should_Compress_With_Gzip(input_Path: &Path) -> bool {
    let extension_Str = input_Path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

    if extension_Str.eq_ignore_ascii_case("gz") {
        return false;
    }

    match extension_Str {
        "jpg" | "jpeg" | "png" | "webp" | "avif" | "gif" | "mp4" | "mp3" | "pdf" => false,
        _ => true,
    }
}

// Compress a single file into a .gz sidecar using libdeflate's high-performance compressor.
pub fn compress_File_With_Gzip(input_Path: &Path, config: &gzip_Config) -> Result<compression_Result, String> {
    let file_Name = input_Path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid UTF-8 in file name: {}", input_Path.display()))?;

    let parent_Dir = input_Path.parent().unwrap_or_else(|| Path::new("."));
    let output_Path = parent_Dir.join(format!("{file_Name}.gz"));

    if output_Path.exists() {
        return Ok(compression_Result {
            output_Path,
            input_Bytes: 0,
            output_Bytes: 0,
            b_Skipped: true,
        });
    }

    let input_Data = fs::read(input_Path)
        .map_err(|error| format!("Failed to read input file {}: {error}", input_Path.display()))?;

    let compression_Level_Int = config.compression_Level as i32;
    let compressor = unsafe { libdeflate_alloc_compressor(compression_Level_Int) };

    if compressor.is_null() {
        return Err(format!(
            "Failed to allocate libdeflate compressor for level {}",
            config.compression_Level
        ));
    }

    // Inner scope ensures we always free the compressor after attempting compression.
    let compression_Result = (|| {
        let max_Output_Size = unsafe { libdeflate_gzip_compress_bound(compressor, input_Data.len()) };
        let mut output_Buffer = vec![0u8; max_Output_Size];

        let actual_Size = unsafe {
            libdeflate_gzip_compress(
                compressor,
                input_Data.as_ptr() as *const c_void,
                input_Data.len(),
                output_Buffer.as_mut_ptr() as *mut c_void,
                output_Buffer.len(),
            )
        };

        if actual_Size == 0 {
            return Err(format!(
                "libdeflate_gzip_compress failed for {}",
                input_Path.display()
            ));
        }

        output_Buffer.truncate(actual_Size);

        let mut output_File = File::create(&output_Path)
            .map_err(|error| format!("Failed to create output file {}: {error}", output_Path.display()))?;
        output_File
            .write_all(&output_Buffer)
            .map_err(|error| format!("Failed to write output file {}: {error}", output_Path.display()))?;

        Ok(compression_Result {
            output_Path,
            input_Bytes: input_Data.len() as u64,
            output_Bytes: actual_Size as u64,
            b_Skipped: false,
        })
    })();

    unsafe {
        libdeflate_free_compressor(compressor);
    }

    compression_Result
}

pub fn compress_All_Files_With_Gzip(
    input_Files: &[PathBuf],
    config: &gzip_Config,
    worker_Threads: usize,
) -> Vec<(PathBuf, Result<compression_Result, String>)> {
    // Build a custom thread pool so callers can cap CPU usage in shared environments.
    let pool_Result = rayon::ThreadPoolBuilder::new().num_threads(worker_Threads).build();

    let threadpool_Results = match pool_Result {
        Ok(thread_Pool) => thread_Pool.install(|| {
            input_Files
                .par_iter()
                .map(|file_Path| {
                    if !should_Compress_With_Gzip(file_Path) {
                        return (
                            file_Path.clone(),
                            Ok(compression_Result {
                                output_Path: file_Path.clone(),
                                input_Bytes: 0,
                                output_Bytes: 0,
                                b_Skipped: true,
                            }),
                        );
                    }

                    let compression_Result = compress_File_With_Gzip(file_Path, config);
                    (file_Path.clone(), compression_Result)
                })
                .collect::<Vec<_>>()
        }),
        Err(build_Error) => {
            eprintln!(
                "{}",
                log_Styles::format_File_Result(
                    "Gzip",
                    "FAIL",
                    Path::new("thread_pool_build"),
                    None,
                    Some(&format!("Thread pool build failed: {build_Error}")),
                )
            );
            input_Files
                .iter()
                .map(|file_Path| {
                    (
                        file_Path.clone(),
                        Err(format!("Thread pool build failed: {build_Error}")),
                    )
                })
                .collect::<Vec<_>>()
        }
    };

    threadpool_Results
}
