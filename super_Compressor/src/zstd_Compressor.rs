#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::ffi::CStr;
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use crate::log_Styles;
use crate::metrics::compression_Result;
use zstd_sys::{
    ZSTD_CCtx, ZSTD_compress, ZSTD_compressBound, ZSTD_createCCtx, ZSTD_freeCCtx, ZSTD_getErrorName,
    ZSTD_isError,
};

// Configuration for Zstd compression using libzstd. Defaults aim for strong compression without being extreme.
pub struct zstd_Config {
    pub compression_Level: i32, // Valid range: 1 - 22
}

impl Default for zstd_Config {
    fn default() -> Self {
        Self { compression_Level: 19 }
    }
}

// Defensive guard to avoid double-compressing zstd files and already-compressed binaries.
pub fn should_Compress_With_Zstd(input_Path: &Path) -> bool {
    let extension_Str = input_Path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

    if extension_Str.eq_ignore_ascii_case("zst") {
        return false;
    }

    match extension_Str {
        "jpg" | "jpeg" | "png" | "webp" | "avif" | "gif" | "mp4" | "mp3" | "pdf" | "zip" | "gz"
        | "br" | "zst" => false,
        _ => true,
    }
}

// Compress a single file into a .zst sidecar using libzstd for speed and ratio.
pub fn compress_File_With_Zstd(input_Path: &Path, config: &zstd_Config) -> Result<compression_Result, String> {
    let file_Name = input_Path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid UTF-8 in file name: {}", input_Path.display()))?;

    let parent_Dir = input_Path.parent().unwrap_or_else(|| Path::new("."));
    let output_Path = parent_Dir.join(format!("{file_Name}.zst"));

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

    let zstd_Context: *mut ZSTD_CCtx = unsafe { ZSTD_createCCtx() };
    if zstd_Context.is_null() {
        return Err("Failed to create Zstd context".to_string());
    }

    // Inner scope ensures the context is always freed after compression attempt.
    let compression_Result = (|| {
        let max_Output_Size = unsafe { ZSTD_compressBound(input_Data.len()) };
        let mut output_Buffer = vec![0u8; max_Output_Size];

        let compressed_Size = unsafe {
            ZSTD_compress(
                output_Buffer.as_mut_ptr() as *mut c_void,
                max_Output_Size,
                input_Data.as_ptr() as *const c_void,
                input_Data.len(),
                config.compression_Level,
            )
        };

        let is_Error = unsafe { ZSTD_isError(compressed_Size) != 0 };
        if is_Error {
            let error_Name = unsafe {
                let ptr = ZSTD_getErrorName(compressed_Size);
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            };
            return Err(format!(
                "Zstd compression error for {}: {}",
                input_Path.display(),
                error_Name
            ));
        }

        output_Buffer.truncate(compressed_Size as usize);

        let mut output_File = File::create(&output_Path)
            .map_err(|error| format!("Failed to create output file {}: {error}", output_Path.display()))?;
        output_File
            .write_all(&output_Buffer)
            .map_err(|error| format!("Failed to write output file {}: {error}", output_Path.display()))?;

        Ok(compression_Result {
            output_Path,
            input_Bytes: input_Data.len() as u64,
            output_Bytes: compressed_Size as u64,
            b_Skipped: false,
        })
    })();

    unsafe {
        ZSTD_freeCCtx(zstd_Context);
    }

    compression_Result
}

pub fn compress_All_Files_With_Zstd(
    input_Files: &[PathBuf],
    config: &zstd_Config,
    worker_Threads: usize,
) -> Vec<(PathBuf, Result<compression_Result, String>)> {
    // Build a custom thread pool so callers can tune CPU usage.
    let pool_Result = rayon::ThreadPoolBuilder::new().num_threads(worker_Threads).build();

    let threadpool_Results = match pool_Result {
        Ok(thread_Pool) => thread_Pool.install(|| {
            input_Files
                .par_iter()
                .map(|file_Path| {
                    if !should_Compress_With_Zstd(file_Path) {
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

                    let compression_Result = compress_File_With_Zstd(file_Path, config);
                    (file_Path.clone(), compression_Result)
                })
                .collect::<Vec<_>>()
        }),
        Err(build_Error) => {
            eprintln!(
                "{}",
                log_Styles::format_File_Result(
                    "Zstd",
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
