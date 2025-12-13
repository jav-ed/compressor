---
title: Refactor — Folder Structure (Option C)
status: planned
scope: non-functional refactor (structure only)
rules:
  - No behavior changes
  - No fallbacks
  - Keep module names stable
  - Folders use Big_Letter_Camel_Case_With_Underline
  - Everything else uses camel_Case_With_Underline
---

# Goal

Improve readability by grouping related Rust source files into clearly named helper folders, while keeping the current module names (`cache_Manager`, `brotli_Compressor`, etc.) stable.

This is a structure-only refactor.
If any change would require a behavior change, we stop.

---

# Why we do it this way (Option C)

We want:
- clear folder structure for humans
- strict naming rules (folders start with a big letter)
- no semantic changes

Rust’s default module discovery expects lowercase folder/module names.
To keep our naming rules without changing module names, we will wire modules explicitly using:
- `#[path = "…"] mod …;` in `src/main.rs`
- `#[path = "…"] pub mod …;` in `src/lib.rs`

This keeps imports like `use crate::cache_Manager;` unchanged.

---

# Target Structure

```
src/
  Cache/
  Cli/
  Codecs/
  File_System/
  Observability/
```

---

# Checklist

## 1) Create folders
- [ ] Create `src/Cache/`
- [ ] Create `src/Cli/`
- [ ] Create `src/Codecs/`
- [ ] Create `src/File_System/`
- [ ] Create `src/Observability/`

## 2) Move files (history-preserving)
- [ ] Move cache files into `src/Cache/`
  - [ ] `src/cache_Hash.rs` → `src/Cache/cache_Hash.rs`
  - [ ] `src/cache_Index.rs` → `src/Cache/cache_Index.rs`
  - [ ] `src/cache_Manager.rs` → `src/Cache/cache_Manager.rs`
  - [ ] `src/cache_Phase_Brotli.rs` → `src/Cache/cache_Phase_Brotli.rs`
  - [ ] `src/cache_Phase_Gzip.rs` → `src/Cache/cache_Phase_Gzip.rs`
  - [ ] `src/cache_Phase_Zstd.rs` → `src/Cache/cache_Phase_Zstd.rs`
  - [ ] `src/cache_Summary.rs` → `src/Cache/cache_Summary.rs`

- [ ] Move codec implementations into `src/Codecs/`
  - [ ] `src/brotli_Compressor.rs` → `src/Codecs/brotli_Compressor.rs`
  - [ ] `src/gzip_Compressor.rs` → `src/Codecs/gzip_Compressor.rs`
  - [ ] `src/zstd_Compressor.rs` → `src/Codecs/zstd_Compressor.rs`

- [ ] Move CLI/config helpers into `src/Cli/`
  - [ ] `src/cli_Config.rs` → `src/Cli/cli_Config.rs`
  - [ ] `src/level_Config.rs` → `src/Cli/level_Config.rs`
  - [ ] `src/thread_Config.rs` → `src/Cli/thread_Config.rs`

- [ ] Move FS helpers into `src/File_System/`
  - [ ] `src/file_Discovery.rs` → `src/File_System/file_Discovery.rs`

- [ ] Move logging/metrics into `src/Observability/`
  - [ ] `src/log_Styles.rs` → `src/Observability/log_Styles.rs`
  - [ ] `src/metrics.rs` → `src/Observability/metrics.rs`

## 3) Update module wiring (no behavior changes)
- [ ] In `src/main.rs`, replace `mod ...;` with explicit `#[path = "..."] mod ...;`
  - [ ] Keep module identifiers exactly the same
  - [ ] Add a short comment explaining why `#[path]` is used (naming rules + clarity)

- [ ] In `src/lib.rs`, export the two public modules using explicit `#[path]`
  - [ ] `pub mod thread_Config;`
  - [ ] `pub mod level_Config;`

## 4) Verify (must pass)
- [ ] `cargo test` from repo root

## 5) Commit
- [ ] Commit message: `Refactor: group src into folders (Option C)`

