#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

// compressor main entrypoint.
//
// Task 13 (Artifact Cache):
// - Build tools wipe `dist/`, so compressed sidecars must be restored/rebuilt every build.
// - This tool maintains a project-local cache at `Cache/Super_Compressor/` (gitignored).
// - For cache hits, it restores `*.br/*.gz/*.zst` into `dist/` via hardlinks (fast, Linux-only).
// - For cache misses, it compresses and then stores the produced sidecar into the cache.
//
// Failure policy (locked decisions):
// - Corrupt/unreadable index.json => warn loudly, treat cache as empty (cold build).
// - Missing artifact for an index entry => warn/info, treat as cache miss, recompress + heal.
// - Hardlink failures (EXDEV, permissions, etc.) => fatal by default (unless --allow-copy-fallback).
// - Destination sidecar already exists => fatal (invariant violation).
use std::fs;
use std::path::Path;

// Module wiring note:
// We keep a strict folder naming convention (folders start with a big letter), while keeping
// module identifiers in `camel_Case_With_Underline`.
// Rust's default module discovery expects lowercase folder names, so we wire modules explicitly.
#[path = "Codecs/brotli_Compressor.rs"]
mod brotli_Compressor;
#[path = "Cache/cache_Hash.rs"]
mod cache_Hash;
#[path = "Cache/cache_Index.rs"]
mod cache_Index;
#[path = "Cache/cache_Manager.rs"]
mod cache_Manager;
#[path = "Cache/cache_Phase_Brotli.rs"]
mod cache_Phase_Brotli;
#[path = "Cache/cache_Phase_Gzip.rs"]
mod cache_Phase_Gzip;
#[path = "Cache/cache_Phase_Zstd.rs"]
mod cache_Phase_Zstd;
#[path = "Cache/cache_Summary.rs"]
mod cache_Summary;
#[path = "Cli/cli_Config.rs"]
mod cli_Config;
#[path = "File_System/file_Discovery.rs"]
mod file_Discovery;
#[path = "Codecs/gzip_Compressor.rs"]
mod gzip_Compressor;
#[path = "Cli/level_Config.rs"]
mod level_Config;
#[path = "Observability/log_Styles.rs"]
mod log_Styles;
#[path = "Observability/metrics.rs"]
mod metrics;
#[path = "Observability/artifact_Report.rs"]
mod artifact_Report;
#[path = "Cli/thread_Config.rs"]
pub mod thread_Config;
#[path = "Codecs/zstd_Compressor.rs"]
mod zstd_Compressor;

fn main() {
    if !cfg!(target_os = "linux") {
        eprintln!("ERROR: compressor is Linux-only (invariant).");
        std::process::exit(1);
    }

    let cli_Config::resolved_Cli_Config {
        target_Dir,
        additional_Extensions,
        report_Path,
        b_Enable_Brotli,
        b_Enable_Gzip,
        b_Enable_Zstd,
        worker_Threads,
        brotli_Level,
        gzip_Level,
        zstd_Level,
        b_Enable_Cache,
        cache_Dir,
        b_Force_Recompress,
        b_Allow_Copy_Fallback,
    } = cli_Config::parse_And_Resolve();

    println!("----------------------------------------");
    println!("compressor started");
    println!("Target Directory : {}", &target_Dir);
    println!("Enable Brotli    : {}", b_Enable_Brotli);
    println!("Enable Gzip      : {}", b_Enable_Gzip);
    println!("Enable Zstd      : {}", b_Enable_Zstd);
    println!("Enable Cache     : {}", b_Enable_Cache);
    println!(
        "Cache Directory  : {}",
        cache_Dir
            .as_deref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "derived from --dir".to_string())
    );
    println!("Force Recompress : {}", b_Force_Recompress);
    println!("Copy Fallback    : {}", b_Allow_Copy_Fallback);
    println!("Worker Threads   : {}", worker_Threads);
    println!("----------------------------------------");

    // Shared metrics to summarize work across all codecs.
    let metrics_Instance = metrics::compression_Metrics::new();

    let dir_Path = Path::new(&target_Dir);
    if !dir_Path.is_dir() {
        eprintln!("ERROR: Target directory does not exist or is not a directory.");
        std::process::exit(1);
    }

    // Collect all candidate files once; reuse for each codec phase.
    let discovered_Files = file_Discovery::discover_Compressible_Files(dir_Path, &additional_Extensions).unwrap_or_else(|error| {
        eprintln!("ERROR: {error}"); std::process::exit(1);
    });
    let report = report_Path.map(|path| artifact_Report::artifact_Report::capture(dir_Path, &discovered_Files, path).unwrap_or_else(|error| {
        eprintln!("ERROR: {error}"); std::process::exit(1);
    }));
    println!(
        "Total compressible files discovered: {}",
        discovered_Files.len()
    );
    let total_Input_Bytes: u64 = discovered_Files
        .iter()
        .filter_map(|path| fs::metadata(path).ok().map(|meta| meta.len()))
        .sum();
    metrics_Instance.set_total_input_bytes(total_Input_Bytes);

    let resolved_Threads =
        thread_Config::resolve_Thread_Count(&worker_Threads, discovered_Files.len());
    if worker_Threads.eq_ignore_ascii_case("auto") {
        println!("[Threads] Auto-mode selected");
        println!(
            "[Threads] Physical cores: {}",
            num_cpus::get_physical().max(1)
        );
        println!("[Threads] File count: {}", discovered_Files.len());
        println!("[Threads] Using {} worker threads", resolved_Threads);
    } else if resolved_Threads == 1 && worker_Threads.parse::<usize>().is_err() {
        println!(
            "[Threads] Invalid thread count '{}', falling back to 1.",
            worker_Threads
        );
    } else {
        println!("[Threads] Manual thread count: {}", resolved_Threads);
    }

    let normalized_Brotli_Level = level_Config::normalize_Brotli_Level(brotli_Level);
    let normalized_Gzip_Level = level_Config::normalize_Gzip_Level(gzip_Level);
    let normalized_Zstd_Level = level_Config::normalize_Zstd_Level(zstd_Level);

    // Nested client outputs pass an explicit persistent cache outside `dist`; ordinary static
    // builds retain the repository-local path derived from `--dir`.
    let cache_Paths_Instance = if b_Enable_Cache {
        Some(
            cache_Manager::cache_Paths::resolve(dir_Path, cache_Dir.as_deref()).unwrap_or_else(
                |error| {
                    eprintln!("ERROR: Cache path resolution failed: {error}");
                    std::process::exit(1);
                },
            ),
        )
    } else {
        None
    };
    let mut cache_Index_Instance = match cache_Paths_Instance.as_ref() {
        Some(cache_Paths) => cache_Index::cache_Index::load_Or_Empty(&cache_Paths.index_Path),
        None => cache_Index::cache_Index::default(),
    };

    // Hardlink restores/stores are IO-bound; keep concurrency bounded to avoid disk thrash.
    let io_Threads = resolved_Threads.min(4).max(1);
    let mut cache_Summary_Instance = cache_Summary::cache_Summary::default();

    if b_Enable_Brotli {
        cache_Phase_Brotli::run_Brotli_Phase(
            dir_Path,
            &discovered_Files,
            resolved_Threads,
            io_Threads,
            normalized_Brotli_Level,
            b_Enable_Cache,
            b_Force_Recompress,
            b_Allow_Copy_Fallback,
            &mut cache_Index_Instance,
            cache_Paths_Instance.as_ref(),
            &metrics_Instance,
            &mut cache_Summary_Instance,
        );
    } else {
        println!("[Brotli] Disabled via CLI flag, skipping Brotli compression.");
    }

    if b_Enable_Gzip {
        cache_Phase_Gzip::run_Gzip_Phase(
            dir_Path,
            &discovered_Files,
            resolved_Threads,
            io_Threads,
            normalized_Gzip_Level,
            b_Enable_Cache,
            b_Force_Recompress,
            b_Allow_Copy_Fallback,
            &mut cache_Index_Instance,
            cache_Paths_Instance.as_ref(),
            &metrics_Instance,
            &mut cache_Summary_Instance,
        );
    } else {
        println!("[Gzip] Disabled via CLI flag, skipping gzip compression.");
    }

    if b_Enable_Zstd {
        cache_Phase_Zstd::run_Zstd_Phase(
            dir_Path,
            &discovered_Files,
            resolved_Threads,
            io_Threads,
            normalized_Zstd_Level,
            b_Enable_Cache,
            b_Force_Recompress,
            b_Allow_Copy_Fallback,
            &mut cache_Index_Instance,
            cache_Paths_Instance.as_ref(),
            &metrics_Instance,
            &mut cache_Summary_Instance,
        );
    } else {
        println!("[Zstd] Disabled via CLI flag, skipping Zstd compression.");
    }

    if let Some(report) = report {
        let mut codecs = Vec::new();
        if b_Enable_Brotli { codecs.push(("brotli", "br")); }
        if b_Enable_Gzip { codecs.push(("gzip", "gz")); }
        if b_Enable_Zstd { codecs.push(("zstd", "zst")); }
        let settings = serde_json::json!({"brotli_level": normalized_Brotli_Level, "brotli_lgwin": 22,
            "gzip_level": normalized_Gzip_Level, "zstd_level": normalized_Zstd_Level});
        report.finish(dir_Path, &codecs, settings).unwrap_or_else(|error| {
            eprintln!("ERROR: {error}"); std::process::exit(1);
        });
    }

    // Mark end of run and emit a concise summary.
    metrics_Instance.finish_now();
    println!("{}", metrics_Instance.summary());
    println!(
        "Levels:\n  Brotli: {}\n  Gzip:   {}\n  Zstd:   {}",
        normalized_Brotli_Level, normalized_Gzip_Level, normalized_Zstd_Level
    );

    if b_Enable_Cache {
        println!();
        println!("Cache summary:");
        println!(
            "  Brotli: {} restored, {} compressed now",
            cache_Summary_Instance.brotli_Hits, cache_Summary_Instance.brotli_Misses
        );
        println!(
            "  Gzip:   {} restored, {} compressed now",
            cache_Summary_Instance.gzip_Hits, cache_Summary_Instance.gzip_Misses
        );
        println!(
            "  Zstd:   {} restored, {} compressed now",
            cache_Summary_Instance.zstd_Hits, cache_Summary_Instance.zstd_Misses
        );
        println!(
            "  Total:  {} restored, {} compressed now",
            cache_Summary_Instance.total_Hits(),
            cache_Summary_Instance.total_Misses()
        );
        println!("Result: {}", cache_Summary_Instance.result_Label());

        let cache_Paths = cache_Paths_Instance.as_ref().unwrap();
        if let Err(error) = cache_Index_Instance.store_Atomic(&cache_Paths.index_Path) {
            eprintln!("ERROR: Cache index write failed: {error}");
            std::process::exit(1);
        }
    }
}
