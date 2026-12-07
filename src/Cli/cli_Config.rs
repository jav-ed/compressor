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
    about = "High performance static asset compressor"
)]
struct cli_Args {
    /// Directory to compress (e.g. dist folder)
    #[arg(long = "dir")]
    target_Dir: String,

    /// Add an uncompressed input extension to the web defaults (repeat or comma-separate)
    #[arg(long = "include-extension", value_name = "EXT", action = ArgAction::Append, value_delimiter = ',')]
    additional_Extensions: Vec<String>,

    /// Write a new JSON artifact inventory with input/output sizes and SHA-256
    #[arg(long = "report", value_name = "PATH")]
    report_Path: Option<PathBuf>,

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
    #[arg(long = "threads", value_name = "N|auto", default_value = "auto", allow_hyphen_values = true, value_parser = parse_Thread_Mode)]
    worker_Threads: thread_Mode,

    /// Disable ANSI colors in output (useful for CI)
    #[arg(long = "no-color", default_value_t = false)]
    disable_Color: bool,

    /// Brotli compression level (0-11), default 11
    #[arg(long = "brotli-level", default_value_t = 11, allow_negative_numbers = true, value_parser = parse_Brotli_Level)]
    brotli_Level: u32,

    /// Gzip (libdeflate) compression level (1-12), default 12
    #[arg(long = "gzip-level", default_value_t = 12, allow_negative_numbers = true, value_parser = parse_Gzip_Level)]
    gzip_Level: u32,

    /// Zstd compression level (1-22), default 19
    #[arg(long = "zstd-level", default_value_t = 19, allow_negative_numbers = true, value_parser = parse_Zstd_Level)]
    zstd_Level: i32,

    /// Positive flag to enable cache (default ON)
    #[arg(long = "cache", action = ArgAction::SetTrue)]
    b_Enable_Cache_Flag: bool,

    /// Negative flag to disable cache completely
    #[arg(long = "no-cache", action = ArgAction::SetTrue)]
    b_Disable_Cache_Flag: bool,

    /// Explicit persistent cache directory for nested build outputs
    #[arg(long = "cache-dir", value_name = "PATH")]
    cache_Dir: Option<PathBuf>,

    /// Compress every selected file again and replace its cached copies (old builds keep theirs)
    #[arg(long = "force-recompress", default_value_t = false)]
    b_Force_Recompress: bool,

    /// Allow falling back to file copy when hardlink fails (never default)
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
