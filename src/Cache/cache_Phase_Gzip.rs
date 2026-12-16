#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;

use crate::cache_Hash;
use crate::cache_Index;
use crate::cache_Manager;
use crate::cache_Phase_Input::cache_Phase_Input;
use crate::cache_Summary::cache_Summary;
use crate::gzip_Compressor;
use crate::log_Styles;

pub fn run_Gzip_Phase(
    phase_Input: &cache_Phase_Input<'_>,
    gzip_Level: u32,
    cache_Index_Instance: &mut cache_Index::cache_Index,
    cache_Summary_Instance: &mut cache_Summary,
) {
    let cache_Phase_Input {
        dir_Path,
        discovered_Files,
        resolved_Threads,
        io_Threads,
        b_Enable_Cache,
        b_Force_Recompress,
        b_Allow_Copy_Fallback,
        cache_Paths_Instance,
        metrics_Instance,
    } = *phase_Input;

    println!(
        "[Gzip] Starting parallel compression with {} worker threads (Level: {})",
        resolved_Threads, gzip_Level
    );

    let phase_Start = Instant::now();
    let gzip_Config_Instance = gzip_Compressor::gzip_Config {
        compression_Level: gzip_Level,
    };

    let mut gzip_Hit_Items: Vec<(PathBuf, PathBuf, u64, u64)> = Vec::new();
    let mut gzip_Miss_Files: Vec<PathBuf> = Vec::new();
    let mut gzip_Miss_Info_By_Path: HashMap<PathBuf, (String, String)> = HashMap::new();

    for input_File in discovered_Files {
        let relative_Key = input_File
            .strip_prefix(dir_Path)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| input_File.to_string_lossy().to_string());
        let input_Bytes = fs::metadata(input_File).map(|meta| meta.len()).unwrap_or(0);
        let input_Data = fs::read(input_File).unwrap_or_else(|error| {
            eprintln!(
                "ERROR: Failed to read input file {}: {error}",
                input_File.display()
            );
            std::process::exit(1);
        });

        let hash = cache_Hash::compute_Gzip_Cache_Hash(
            &input_Data,
            gzip_Config_Instance.compression_Level,
        );

        if b_Enable_Cache && !b_Force_Recompress {
            let expected = cache_Index_Instance.get(&relative_Key, "gzip");
            if expected == Some(hash.as_str()) {
                let cache_Paths = cache_Paths_Instance.unwrap();
                let artifact_Path =
                    cache_Paths.artifact_Path(cache_Manager::codec_Kind::Gzip, &hash);
                if artifact_Path.exists() {
                    let output_Path = cache_Manager::sidecar_Output_Path(
                        input_File,
                        cache_Manager::codec_Kind::Gzip,
                    )
                    .unwrap_or_else(|error| {
                        eprintln!("ERROR: {error}");
                        std::process::exit(1);
                    });
                    let out_Bytes = fs::metadata(&artifact_Path)
                        .map(|meta| meta.len())
                        .unwrap_or(0);
                    gzip_Hit_Items.push((artifact_Path, output_Path, input_Bytes, out_Bytes));
                    cache_Summary_Instance.gzip_Hits += 1;
                    println!("[Gzip] CACHE_HIT  {}", relative_Key);
                    continue;
                }

                eprintln!(
                    "[CACHE MISS] Artifact missing for Gzip {} (hash {}): compressing it again",
                    relative_Key, hash
                );
            }
        }

        cache_Summary_Instance.gzip_Misses += 1;
        println!("[Gzip] CACHE_MISS {}", relative_Key);
        gzip_Miss_Files.push(input_File.clone());
        gzip_Miss_Info_By_Path.insert(input_File.clone(), (relative_Key.clone(), hash.clone()));
        if b_Enable_Cache {
            cache_Index_Instance.set(relative_Key, "gzip", hash);
        }
    }

    if !gzip_Hit_Items.is_empty() {
        let restore_Pool = rayon::ThreadPoolBuilder::new()
            .num_threads(io_Threads)
            .build()
            .unwrap_or_else(|error| {
                eprintln!("ERROR: IO thread pool build failed: {error}");
                std::process::exit(1);
            });

        let restore_Results = restore_Pool.install(|| {
            gzip_Hit_Items
                .par_iter()
                .map(|(artifact_Path, output_Path, _, _)| {
                    cache_Manager::restore_Sidecar_From_Cache(
                        artifact_Path,
                        output_Path,
                        b_Allow_Copy_Fallback,
                    )
                })
                .collect::<Vec<_>>()
        });

        for result in restore_Results {
            if let Err(error_Message) = result {
                eprintln!("ERROR: {error_Message}");
                std::process::exit(1);
            }
        }

        for (_, _, input_Bytes, output_Bytes) in gzip_Hit_Items {
            metrics_Instance.record_gzip(input_Bytes, output_Bytes, None);
        }
    }

    if !gzip_Miss_Files.is_empty() {
        let gzip_Results = gzip_Compressor::compress_All_Files_With_Gzip(
            &gzip_Miss_Files,
            &gzip_Config_Instance,
            resolved_Threads,
        );

        for (input_File, result) in gzip_Results {
            match result {
                Ok(compression_Result) => {
                    metrics_Instance.record_gzip(
                        compression_Result.input_Bytes,
                        compression_Result.output_Bytes,
                        None,
                    );

                    if b_Enable_Cache {
                        let (_, hash) = gzip_Miss_Info_By_Path
                            .get(&input_File)
                            .ok_or_else(|| "Missing cache hash for Gzip miss item".to_string())
                            .unwrap_or_else(|error| {
                                eprintln!("ERROR: {error}");
                                std::process::exit(1);
                            })
                            .clone();
                        let cache_Paths = cache_Paths_Instance.unwrap();
                        let artifact_Path =
                            cache_Paths.artifact_Path(cache_Manager::codec_Kind::Gzip, &hash);
                        if let Err(error) = cache_Manager::store_Artifact_From_Dist(
                            &compression_Result.output_Path,
                            &artifact_Path,
                            b_Allow_Copy_Fallback,
                            b_Force_Recompress,
                        ) {
                            eprintln!("ERROR: {error}");
                            std::process::exit(1);
                        }
                    }
                }
                Err(error_Message) => {
                    eprintln!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Gzip",
                            "FAIL",
                            &input_File,
                            None,
                            Some(error_Message.as_str())
                        )
                    );
                    // Any compression failure is fatal for the build pipeline, especially
                    // invariant violations like "destination already exists".
                    std::process::exit(1);
                }
            }
        }
    }

    metrics_Instance.record_gzip(0, 0, Some(phase_Start.elapsed().as_millis() as u64));
    println!("[Gzip] Parallel gzip compression completed.");
}
