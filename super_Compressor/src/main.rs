#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::path::Path;

use clap::{ArgAction, Parser};

mod brotli_Compressor;
mod file_Discovery;
mod gzip_Compressor;
mod zstd_Compressor;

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

    /// Number of worker threads to use
    #[arg(long = "threads", default_value_t = 4)]
    worker_Threads: usize,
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
    } = cli_Args::parse();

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

    let dir_Path = Path::new(&target_Dir);
    if !dir_Path.exists() {
        eprintln!("ERROR: Target directory does not exist.");
        std::process::exit(1);
    }

    // Collect all candidate files once; reuse for each codec phase.
    let discovered_Files = file_Discovery::discover_Compressible_Files(dir_Path);
    println!("Total compressible files discovered: {}", discovered_Files.len());

    // Phase 1: Brotli (highest ratio) runs first.
    if b_Enable_Brotli {
        println!(
            "[Brotli] Starting parallel compression with {} worker threads",
            worker_Threads
        );

        let brotli_Config_Instance = brotli_Compressor::brotli_Config::default();
        let compression_Results = brotli_Compressor::compress_All_Files_With_Brotli(
            &discovered_Files,
            &brotli_Config_Instance,
            worker_Threads,
        );

        for (input_File, result) in compression_Results {
            match result {
                Ok(output_Path) => println!(
                    "[Brotli] OK   -> {} -> {}",
                    input_File.display(),
                    output_Path.display()
                ),
                Err(error_Message) => {
                    eprintln!("[Brotli] FAIL -> {} ({})", input_File.display(), error_Message);
                }
            }
        }

        println!("[Brotli] Parallel Brotli compression completed.");
    } else {
        println!("[Brotli] Disabled via CLI flag, skipping Brotli compression.");
    }

    // Phase 2: Gzip (compat) runs after Brotli.
    if b_Enable_Gzip {
        println!(
            "[Gzip] Starting parallel compression with {} worker threads",
            worker_Threads
        );

        let gzip_Config_Instance = gzip_Compressor::gzip_Config::default();
        let gzip_Results = gzip_Compressor::compress_All_Files_With_Gzip(
            &discovered_Files,
            &gzip_Config_Instance,
            worker_Threads,
        );

        for (input_File, result) in gzip_Results {
            match result {
                Ok(output_Path) => println!(
                    "[Gzip] OK   -> {} -> {}",
                    input_File.display(),
                    output_Path.display()
                ),
                Err(error_Message) => {
                    eprintln!("[Gzip] FAIL -> {} ({})", input_File.display(), error_Message);
                }
            }
        }

        println!("[Gzip] Parallel gzip compression completed.");
    } else {
        println!("[Gzip] Disabled via CLI flag, skipping gzip compression.");
    }

    // Phase 3: Zstd (fast) runs after gzip.
    if b_Enable_Zstd {
        println!(
            "[Zstd] Starting parallel compression with {} worker threads",
            worker_Threads
        );

        let zstd_Config_Instance = zstd_Compressor::zstd_Config::default();
        let zstd_Results = zstd_Compressor::compress_All_Files_With_Zstd(
            &discovered_Files,
            &zstd_Config_Instance,
            worker_Threads,
        );

        for (input_File, result) in zstd_Results {
            match result {
                Ok(output_Path) => println!(
                    "[Zstd] OK   -> {} -> {}",
                    input_File.display(),
                    output_Path.display()
                ),
                Err(error_Message) => {
                    eprintln!("[Zstd] FAIL -> {} ({})", input_File.display(), error_Message);
                }
            }
        }

        println!("[Zstd] Parallel Zstd compression completed.");
    } else {
        println!("[Zstd] Disabled via CLI flag, skipping Zstd compression.");
    }

    println!("Initialization successful — compression logic will be added later.");
}
