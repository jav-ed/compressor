#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use clap::{ArgAction, Parser};
use colored::control;
use std::path::PathBuf;

use crate::level_Config::{parse_Brotli_Level, parse_Gzip_Level, parse_Zstd_Level};
use crate::thread_Config::{parse_Thread_Mode, thread_Mode};

// CLI parsing + deterministic resolution rules.
//
// We keep this separate from `main.rs` so:
// - the entrypoint stays small and readable
// - the enablement rules are centralized (and consistent across future refactors)
//
// IMPORTANT:
// The CLI rules are part of the user-facing contract and must remain stable unless we explicitly
// decide otherwise.
#[derive(Parser, Debug)]
#[command(
    name = "compressor",
    version,
    about = "Write .br, .gz and .zst sidecars next to the web text files of a static build"
)]
struct cli_Args {
    /// The build folder to compress, such as dist
    #[arg(long = "dir")]
    target_Dir: String,

    /// Also compress files with this extension: csv, tsv, map, jsonl, webmanifest, ttf, otf, so, or code and config files (py, rs, ts, tsx, jsx, kt, kts, go, sh, sql, toml, yaml, yml); repeat the flag or separate with commas
    #[arg(long = "include-extension", value_name = "EXT", action = ArgAction::Append, value_delimiter = ',')]
    additional_Extensions: Vec<String>,

    /// Write a JSON list of every input and sidecar with size and SHA-256 to a new file
    #[arg(long = "report", value_name = "PATH")]
    report_Path: Option<PathBuf>,

    /// Write .br sidecars (on unless --no-brotli)
    #[arg(long = "brotli", action = ArgAction::SetTrue)]
    b_Enable_Brotli_Flag: bool,

    /// Write no .br sidecars
    #[arg(long = "no-brotli", action = ArgAction::SetTrue)]
    b_Disable_Brotli_Flag: bool,

    /// Write .gz sidecars (on unless --no-gzip)
    #[arg(long = "gzip", action = ArgAction::SetTrue)]
    b_Enable_Gzip_Flag: bool,

    /// Write no .gz sidecars
    #[arg(long = "no-gzip", action = ArgAction::SetTrue)]
    b_Disable_Gzip_Flag: bool,

    /// Write .zst sidecars (on unless --no-zstd)
    #[arg(long = "zstd", action = ArgAction::SetTrue)]
    b_Enable_Zstd_Flag: bool,

    /// Write no .zst sidecars
    #[arg(long = "no-zstd", action = ArgAction::SetTrue)]
    b_Disable_Zstd_Flag: bool,

    /// Compression workers per codec; auto uses the physical cores but one, at most one per file
    #[arg(long = "threads", value_name = "N|auto", default_value = "auto", allow_hyphen_values = true, value_parser = parse_Thread_Mode)]
    worker_Threads: thread_Mode,

    /// Plain output without colours, for CI logs
    #[arg(long = "no-color", default_value_t = false)]
    disable_Color: bool,

    /// Brotli level, 0 to 11
    #[arg(long = "brotli-level", default_value_t = 11, allow_negative_numbers = true, value_parser = parse_Brotli_Level)]
    brotli_Level: u32,

    /// gzip level (libdeflate), 1 to 12
    #[arg(long = "gzip-level", default_value_t = 12, allow_negative_numbers = true, value_parser = parse_Gzip_Level)]
    gzip_Level: u32,

    /// Zstandard level, 1 to 22
    #[arg(long = "zstd-level", default_value_t = 19, allow_negative_numbers = true, value_parser = parse_Zstd_Level)]
    zstd_Level: i32,

    /// Use the cache (on unless --no-cache)
    #[arg(long = "cache", action = ArgAction::SetTrue)]
    b_Enable_Cache_Flag: bool,

    /// No cache: no lookups and no writes
    #[arg(long = "no-cache", action = ArgAction::SetTrue)]
    b_Disable_Cache_Flag: bool,

    /// Cache folder, for a nested build output such as dist/client
    #[arg(long = "cache-dir", value_name = "PATH")]
    cache_Dir: Option<PathBuf>,

    /// Compress every selected file again and replace its cached copies (old builds keep theirs)
    #[arg(long = "force-recompress", default_value_t = false)]
    b_Force_Recompress: bool,

    /// Copy instead of hardlinking when the cache is on another filesystem (off by default)
    #[arg(long = "allow-copy-fallback", default_value_t = false)]
    b_Allow_Copy_Fallback: bool,
}

pub struct resolved_Cli_Config {
    pub target_Dir: String,
    pub additional_Extensions: Vec<String>,
    pub report_Path: Option<PathBuf>,
    pub b_Enable_Brotli: bool,
    pub b_Enable_Gzip: bool,
    pub b_Enable_Zstd: bool,
    pub worker_Threads: thread_Mode,
    pub brotli_Level: u32,
    pub gzip_Level: u32,
    pub zstd_Level: i32,
    pub b_Enable_Cache: bool,
    pub cache_Dir: Option<PathBuf>,
    pub b_Force_Recompress: bool,
    pub b_Allow_Copy_Fallback: bool,
}

pub fn parse_And_Resolve() -> resolved_Cli_Config {
    let cli_Args {
        target_Dir,
        additional_Extensions,
        report_Path,
        b_Disable_Brotli_Flag,
        b_Disable_Gzip_Flag,
        b_Disable_Zstd_Flag,
        worker_Threads,
        disable_Color,
        brotli_Level,
        gzip_Level,
        zstd_Level,
        b_Disable_Cache_Flag,
        cache_Dir,
        b_Force_Recompress,
        b_Allow_Copy_Fallback,
        ..
    } = cli_Args::parse();

    if disable_Color {
        control::set_override(false);
    }

    // Codec enablement rule:
    // - default ON
    // - `--no-<codec>` forces OFF
    // - `--<codec>` forces ON (unless disabled flag is present)
    let b_Enable_Brotli = !b_Disable_Brotli_Flag;
    let b_Enable_Gzip = !b_Disable_Gzip_Flag;
    let b_Enable_Zstd = !b_Disable_Zstd_Flag;

    // A run with every codec off would write nothing and still report success.
    if !b_Enable_Brotli && !b_Enable_Gzip && !b_Enable_Zstd {
        eprintln!(
            "ERROR: --no-brotli, --no-gzip and --no-zstd turn every codec off, so the run would write nothing. Leave at least one codec on."
        );
        std::process::exit(2);
    }

    // Cache enablement rule:
    // - default ON
    // - `--no-cache` forces OFF
    // - `--cache` forces ON (unless disabled flag is present)
    let b_Enable_Cache = !b_Disable_Cache_Flag;

    if !b_Enable_Cache && cache_Dir.is_some() {
        eprintln!(
            "ERROR: --cache-dir cannot be combined with --no-cache because the explicit cache would never be used."
        );
        std::process::exit(2);
    }

    resolved_Cli_Config {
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
    }
}
