#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

// Library exports:
// Tests import this as `compressor::thread_Config`.
// We keep module names stable while storing the sources in uppercase helper folders.
#[path = "Cli/thread_Config.rs"]
pub mod thread_Config;
