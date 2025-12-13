#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

// Library exports:
// Tests import these as `compressor::thread_Config` / `compressor::level_Config`.
// We keep module names stable while storing the sources in uppercase helper folders.
#[path = "Cli/thread_Config.rs"]
pub mod thread_Config;
#[path = "Cli/level_Config.rs"]
pub mod level_Config;
