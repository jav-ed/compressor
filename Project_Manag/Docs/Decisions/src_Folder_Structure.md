# Decisions: Source folder structure

**Decision (2025-12-13, done in commit `1c15dc7`):** the flat `src/` was grouped into five folders by purpose, `Cache/`, `Cli/`, `Codecs/`, `File_System/` and `Observability/`, with no change in behavior.

## Why

- A reader sees the parts of the tool in the folder names before opening a file.
- The house naming rule wants folders with a capital first letter and files in `camel_Case_With_Underline`.

## How, and what stayed stable

Rust discovers module folders by lowercase name, so the capitalised folders cannot be plain modules. Instead `main.rs` and `lib.rs` wire every file explicitly with `#[path = "Folder/file.rs"] mod file;`. Module names did not change (`crate::cache_Manager` still works), so no import moved, and the tests passed unchanged.

## Cost

A new source file needs a `#[path]` line in `main.rs` and, if tests use it, in `lib.rs`. The [code map](../Architecture/code_Map.md) lists the folders.
