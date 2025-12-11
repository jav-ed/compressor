#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::path::Path;
use std::fs;
use std::time::Instant;

use colored::control;
use clap::{ArgAction, Parser};

mod brotli_Compressor;
mod file_Discovery;
mod gzip_Compressor;
mod log_Styles;
mod metrics;
pub mod thread_Config;
mod zstd_Compressor;
mod level_Config;

// CLI scaffold: parse toggles, report configuration, and ensure the target directory exists.
// Compression logic is intentionally omitted in Task 1 to keep behavior predictable.
#[derive(Parser, Debug)]
#[command(
    name = "super_Compressor",
    version,
    about = "High performance static asset compressor"
)]
struct cli_Args {
    /// Directory to compress (e.g. dist folder)
    #[arg(long = "dir")]
    target_Dir: String,

    /// Positive flag to enable Brotli compression
    #[arg(long = "brotli", action = ArgAction::SetTrue)]
    b_Enable_Brotli_Flag: bool,

    /// Negative flag to disable Brotli compression
    #[arg(long = "no-brotli", action = ArgAction::SetTrue)]
    b_Disable_Brotli_Flag: bool,

    /// Positive flag to enable gzip compression
    #[arg(long = "gzip", action = ArgAction::SetTrue)]
    b_Enable_Gzip_Flag: bool,

    /// Negative flag to disable gzip compression
    #[arg(long = "no-gzip", action = ArgAction::SetTrue)]
    b_Disable_Gzip_Flag: bool,

    /// Positive flag to enable zstd compression
    #[arg(long = "zstd", action = ArgAction::SetTrue)]
    b_Enable_Zstd_Flag: bool,

    /// Negative flag to disable zstd compression
    #[arg(long = "no-zstd", action = ArgAction::SetTrue)]
    b_Disable_Zstd_Flag: bool,

    /// Number of worker threads to use or `auto` to detect physical cores (capped by file count)
    #[arg(long = "threads", default_value = "auto")]
    worker_Threads: String,

    /// Disable ANSI colors in output (useful for CI)
    #[arg(long = "no-color", default_value_t = false)]
    disable_Color: bool,

    /// Brotli compression level (0-11), default 11
    #[arg(long = "brotli-level", default_value_t = 11)]
    brotli_Level: u32,

    /// Gzip (libdeflate) compression level (1-12), default 12
    #[arg(long = "gzip-level", default_value_t = 12)]
    gzip_Level: u32,

    /// Zstd compression level (1-22), default 19
    #[arg(long = "zstd-level", default_value_t = 19)]
    zstd_Level: i32,
}

fn main() {
    let cli_Args {
        target_Dir,
        b_Enable_Brotli_Flag,
        b_Disable_Brotli_Flag,
        b_Enable_Gzip_Flag,
        b_Disable_Gzip_Flag,
        b_Enable_Zstd_Flag,
        b_Disable_Zstd_Flag,
        worker_Threads,
        disable_Color,
        brotli_Level,
        gzip_Level,
        zstd_Level,
    } = cli_Args::parse();

    if disable_Color {
        control::set_override(false);
    }

    // Flags default to true unless explicitly disabled, mirroring the intended CLI UX (--brotli / --no-brotli, etc.).
    let b_Enable_Brotli = if b_Disable_Brotli_Flag {
        false
    } else if b_Enable_Brotli_Flag {
        true
    } else {
        true
    };

    let b_Enable_Gzip = if b_Disable_Gzip_Flag {
        false
    } else if b_Enable_Gzip_Flag {
        true
    } else {
        true
    };

    let b_Enable_Zstd = if b_Disable_Zstd_Flag {
        false
    } else if b_Enable_Zstd_Flag {
        true
    } else {
        true
    };

    println!("----------------------------------------");
    println!("super_Compressor started");
    println!("Target Directory : {}", &target_Dir);
    println!("Enable Brotli    : {}", b_Enable_Brotli);
    println!("Enable Gzip      : {}", b_Enable_Gzip);
    println!("Enable Zstd      : {}", b_Enable_Zstd);
    println!("Worker Threads   : {}", worker_Threads);
    println!("----------------------------------------");

    // Shared metrics to summarize work across all codecs.
    let metrics_Instance = metrics::compression_Metrics::new();

    let dir_Path = Path::new(&target_Dir);
    if !dir_Path.exists() {
        eprintln!("ERROR: Target directory does not exist.");
        std::process::exit(1);
    }

    // Collect all candidate files once; reuse for each codec phase.
    let discovered_Files = file_Discovery::discover_Compressible_Files(dir_Path);
    println!("Total compressible files discovered: {}", discovered_Files.len());
    let total_Input_Bytes: u64 = discovered_Files
        .iter()
        .filter_map(|path| fs::metadata(path).ok().map(|meta| meta.len()))
        .sum();
    metrics_Instance.set_total_input_bytes(total_Input_Bytes);

    let resolved_Threads = thread_Config::resolve_Thread_Count(&worker_Threads, discovered_Files.len());
    if worker_Threads.eq_ignore_ascii_case("auto") {
        println!("[Threads] Auto-mode selected");
        println!("[Threads] Physical cores: {}", num_cpus::get_physical().max(1));
        println!("[Threads] File count: {}", discovered_Files.len());
        println!("[Threads] Using {} worker threads", resolved_Threads);
    } else if resolved_Threads == 1 && worker_Threads.parse::<usize>().is_err() {
        println!("[Threads] Invalid thread count '{}', falling back to 1.", worker_Threads);
    } else {
        println!("[Threads] Manual thread count: {}", resolved_Threads);
    }

    let normalized_Brotli_Level = level_Config::normalize_Brotli_Level(brotli_Level);
    let normalized_Gzip_Level = level_Config::normalize_Gzip_Level(gzip_Level);
    let normalized_Zstd_Level = level_Config::normalize_Zstd_Level(zstd_Level);

    // Phase 1: Brotli (highest ratio) runs first.
    if b_Enable_Brotli {
        println!(
            "[Brotli] Starting parallel compression with {} worker threads (Level: {})",
            resolved_Threads, normalized_Brotli_Level
        );

        let phase_Start = Instant::now();
        let mut brotli_Config_Instance = brotli_Compressor::brotli_Config::default();
        brotli_Config_Instance.quality_Level = normalized_Brotli_Level;
        let compression_Results = brotli_Compressor::compress_All_Files_With_Brotli(
            &discovered_Files,
            &brotli_Config_Instance,
            resolved_Threads,
        );

        for (input_File, result) in compression_Results {
            match result {
                Ok(compression_Result) => {
                    if !compression_Result.b_Skipped {
                        metrics_Instance.record_brotli(
                            compression_Result.input_Bytes,
                            compression_Result.output_Bytes,
                            None,
                        );
                    }
                    let status_Label = if compression_Result.b_Skipped { "SKIP" } else { "OK" };
                    println!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Brotli",
                            status_Label,
                            &input_File,
                            Some(&compression_Result.output_Path),
                            None
                        )
                    );
                }
                Err(error_Message) => {
                    eprintln!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Brotli",
                            "FAIL",
                            &input_File,
                            None,
                            Some(error_Message.as_str())
                        )
                    );
                }
            }
        }

        metrics_Instance
            .record_brotli(0, 0, Some(phase_Start.elapsed().as_millis() as u64));
        println!("[Brotli] Parallel Brotli compression completed.");
    } else {
        println!("[Brotli] Disabled via CLI flag, skipping Brotli compression.");
    }

    // Phase 2: Gzip (compat) runs after Brotli.
    if b_Enable_Gzip {
        println!(
            "[Gzip] Starting parallel compression with {} worker threads (Level: {})",
            resolved_Threads, normalized_Gzip_Level
        );

        let phase_Start = Instant::now();
        let mut gzip_Config_Instance = gzip_Compressor::gzip_Config::default();
        gzip_Config_Instance.compression_Level = normalized_Gzip_Level;
        let gzip_Results = gzip_Compressor::compress_All_Files_With_Gzip(
            &discovered_Files,
            &gzip_Config_Instance,
            resolved_Threads,
        );

        for (input_File, result) in gzip_Results {
            match result {
                Ok(compression_Result) => {
                    if !compression_Result.b_Skipped {
                        metrics_Instance.record_gzip(
                            compression_Result.input_Bytes,
                            compression_Result.output_Bytes,
                            None,
                        );
                    }
                    let status_Label = if compression_Result.b_Skipped { "SKIP" } else { "OK" };
                    println!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Gzip",
                            status_Label,
                            &input_File,
                            Some(&compression_Result.output_Path),
                            None
                        )
                    );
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
                }
            }
        }

        metrics_Instance
            .record_gzip(0, 0, Some(phase_Start.elapsed().as_millis() as u64));
        println!("[Gzip] Parallel gzip compression completed.");
    } else {
        println!("[Gzip] Disabled via CLI flag, skipping gzip compression.");
    }

    // Phase 3: Zstd (fast) runs after gzip.
    if b_Enable_Zstd {
        println!(
            "[Zstd] Starting parallel compression with {} worker threads (Level: {})",
            resolved_Threads, normalized_Zstd_Level
        );

        let phase_Start = Instant::now();
        let mut zstd_Config_Instance = zstd_Compressor::zstd_Config::default();
        zstd_Config_Instance.compression_Level = normalized_Zstd_Level;
        let zstd_Results = zstd_Compressor::compress_All_Files_With_Zstd(
            &discovered_Files,
            &zstd_Config_Instance,
            resolved_Threads,
        );

        for (input_File, result) in zstd_Results {
            match result {
                Ok(compression_Result) => {
                    if !compression_Result.b_Skipped {
                        metrics_Instance.record_zstd(
                            compression_Result.input_Bytes,
                            compression_Result.output_Bytes,
                            None,
                        );
                    }
                    let status_Label = if compression_Result.b_Skipped { "SKIP" } else { "OK" };
                    println!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Zstd",
                            status_Label,
                            &input_File,
                            Some(&compression_Result.output_Path),
                            None
                        )
                    );
                }
                Err(error_Message) => {
                    eprintln!(
                        "{}",
                        log_Styles::format_File_Result(
                            "Zstd",
                            "FAIL",
                            &input_File,
                            None,
                            Some(error_Message.as_str())
                        )
                    );
                }
            }
        }

        metrics_Instance
            .record_zstd(0, 0, Some(phase_Start.elapsed().as_millis() as u64));
        println!("[Zstd] Parallel Zstd compression completed.");
    } else {
        println!("[Zstd] Disabled via CLI flag, skipping Zstd compression.");
    }

    // Mark end of run and emit a concise summary.
    metrics_Instance.finish_now();
    println!("{}", metrics_Instance.summary());
    println!(
        "Levels:\n  Brotli: {}\n  Gzip:   {}\n  Zstd:   {}",
        normalized_Brotli_Level, normalized_Gzip_Level, normalized_Zstd_Level
    );
}
