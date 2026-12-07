#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::log_Styles;
use crate::metrics::compression_Result;
use crate::sidecar_Publication::{check_Sidecar_Destination, publish_File, sidecar_Output_Error};
use brotli2::write::BrotliEncoder;
use brotli2::{CompressMode, CompressParams};
use rayon::prelude::*;

// Configuration for Brotli compression. Defaults favor maximum compression for offline pre-compress.
pub struct brotli_Config {
    pub quality_Level: u32,
    pub lgwin_Value: u32,
    pub b_Enable_Text_Mode: bool,
}

impl Default for brotli_Config {
    fn default() -> Self {
        Self {
            quality_Level: 11,
            lgwin_Value: 22,
            b_Enable_Text_Mode: true,
        }
    }
}

// Use the same text/binary decision for encoding and cache hashing, including opt-in native files.
pub fn uses_Text_Mode(input_Path: &Path, config: &brotli_Config) -> bool {
    config.b_Enable_Text_Mode && crate::file_Discovery::is_Text_File(input_Path)
}

// Defensive guard to avoid double-compressing .br files and already-compressed binaries.
pub fn should_Compress_With_Brotli(input_Path: &Path) -> bool {
    let extension_Str = input_Path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");

    if extension_Str.eq_ignore_ascii_case("br") {
        return false;
    }

    !matches!(
        extension_Str,
        "jpg" | "jpeg" | "png" | "webp" | "avif" | "gif" | "mp4" | "mp3" | "pdf"
    )
}

// Compress a single file into a .br sidecar using libbrotli (via brotli2 bindings).
pub fn compress_File_With_Brotli(
    input_Path: &Path,
    config: &brotli_Config,
) -> Result<compression_Result, String> {
    let file_Name = input_Path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid UTF-8 in file name: {}", input_Path.display()))?;

    let parent_Dir = input_Path.parent().unwrap_or_else(|| Path::new("."));
    let output_Path = parent_Dir.join(format!("{file_Name}.br"));

    check_Sidecar_Destination(&output_Path)?;

    let mut input_File = File::open(input_Path).map_err(|error| {
        format!(
            "Failed to open input file {}: {error}",
            input_Path.display()
        )
    })?;
    let mut params = CompressParams::new();
    params.quality(config.quality_Level);
    params.lgwin(config.lgwin_Value);
    params.mode(if uses_Text_Mode(input_Path, config) {
        CompressMode::Text
    } else {
        CompressMode::Generic
    });

    let (input_Size, output_Size) = publish_File(&output_Path, |output_File| {
        let mut encoder = BrotliEncoder::from_params(output_File, &params);
        let input_Size = io::copy(&mut input_File, &mut encoder)
            .map_err(|error| io::Error::other(format!("Failed to write Brotli stream: {error}")))?;

        // The explicit flush before finishing is part of the existing Brotli byte stream.
        encoder.flush().map_err(|error| {
            io::Error::other(format!("Failed to flush Brotli encoder: {error}"))
        })?;
        let output_File = encoder.finish().map_err(|error| {
            io::Error::other(format!("Failed to finish Brotli encoder: {error}"))
        })?;
        let output_Size = output_File
            .metadata()
            .map_err(|error| {
                io::Error::other(format!("Failed to read Brotli output size: {error}"))
            })?
            .len();
        Ok((input_Size, output_Size))
    })
    .map_err(|error| sidecar_Output_Error(&output_Path, error))?;

    Ok(compression_Result {
        output_Path,
        input_Bytes: input_Size,
        output_Bytes: output_Size,
    })
}

pub fn compress_All_Files_With_Brotli(
    input_Files: &[PathBuf],
    config: &brotli_Config,
    worker_Threads: usize,
) -> Vec<(PathBuf, Result<compression_Result, String>)> {
    // Build a custom thread pool so callers can bound CPU usage.
    let pool_Result = rayon::ThreadPoolBuilder::new()
        .num_threads(worker_Threads)
        .build();

    let threadpool_Results = match pool_Result {
        Ok(thread_Pool) => thread_Pool.install(|| {
            input_Files
                .par_iter()
                .map(|file_Path| {
                    if !should_Compress_With_Brotli(file_Path) {
                        return (
                            file_Path.clone(),
                            Ok(compression_Result {
                                output_Path: file_Path.clone(),
                                input_Bytes: 0,
                                output_Bytes: 0,
                            }),
                        );
                    }

                    let compression_Result = compress_File_With_Brotli(file_Path, config);
                    (file_Path.clone(), compression_Result)
                })
                .collect::<Vec<_>>()
        }),
        Err(build_Error) => {
            eprintln!(
                "{}",
                log_Styles::format_File_Result(
                    "Brotli",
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
