# Architecture: Code map

The source of `compressor` is about 2,600 lines of Rust in five folders, each with one job. `main.rs` is the only entry point and reads top to bottom as the run itself.

## One run

1. **Resolve the flags** (`Cli/`): codec switches, levels, threads, cache flags. Exit at once on a missing `--dir` or a non-Linux system.
2. **Discover** (`File_System/`): walk `--dir`, keep the eleven web extensions plus any allow-listed `--include-extension`, sorted.
3. **Fingerprint for the report** (`Observability/artifact_Report.rs`), only with `--report`.
4. **One phase per codec**, Brotli, then gzip, then Zstandard. With the cache on, each phase (`Cache/cache_Phase_*.rs`) splits the files into hits and misses, restores the hits as hardlinks, compresses the misses in a Rayon pool (`Codecs/`) and stores them in the cache. With the cache off, the codec module compresses everything.
5. **Prepare the report** in memory if requested, then **print the summary** (`Observability/metrics.rs`, `Cache/cache_Summary.rs`).
6. **Write the cache index** atomically (`Cache/cache_Index.rs`) when caching is enabled.
7. **Publish the report** if requested, after the cache index is saved.

## Folders

| Folder | Module | Owns |
| --- | --- | --- |
| `Cli/` | `cli_Config.rs` | Every flag (clap derive) and the rules that resolve positive and negative flags. |
| | `level_Config.rs` | Level ranges: an out-of-range value is a parse error. |
| | `thread_Config.rs` | `--threads auto` and the worker count. |
| `File_System/` | `input_Formats.rs` | Which extensions are inputs: the eleven defaults, the opt-in allow-list and its validation, text or binary for Brotli. |
| | `file_Discovery.rs` | Walking `--dir` and collecting the inputs, sorted. |
| | `sidecar_Publication.rs` | Temporary-file writes, sync, and atomic publication for sidecars, cache artifacts and reports. |
| `Codecs/` | `brotli_Compressor.rs`, `gzip_Compressor.rs`, `zstd_Compressor.rs` | One codec each: the FFI call, writing the sidecar, refusing an existing one. |
| `Cache/` | `cache_Manager.rs` | Cache paths, hardlink restore and store, the EXDEV rule. |
| | `cache_Hash.rs` | The BLAKE3 key of content plus settings. |
| | `cache_Index.rs` | `index.json`: load, tolerate corruption, atomic write. |
| | `cache_Phase_Input.rs` | The inputs every codec phase shares: files, threads, cache flags and paths, metrics. |
| | `cache_Phase_Brotli.rs`, `_Gzip`, `_Zstd` | Hit and miss handling for one codec. |
| | `cache_Summary.rs` | Hit and miss counts. |
| `Observability/` | `log_Styles.rs` | Colours and aligned log lines. |
| | `metrics.rs` | Sizes, ratios and times per codec. |
| | `artifact_Report.rs` | The JSON report of `--report`. |

`lib.rs` exposes `thread_Config` for the integration tests.

## Module wiring

Source folders start with a capital letter (the house naming rule). `main.rs` wires the CLI modules with `#[path = "Folder/file.rs"] mod file;`, so module names stay flat (`crate::cache_Manager`). A module also needs a declaration in `lib.rs` when an integration test imports it through the library. [Source folder structure](../Decisions/src_Folder_Structure.md)

## Tests

`cargo test` runs:

| File | Covers |
| --- | --- |
| `test_Brotli.rs`, `test_Gzip.rs`, `test_Zstd.rs` | Output byte-identical to the golden files in `tests/golden/`. |
| `test_Levels.rs`, `test_Skip.rs` | Level ranges through the CLI, and existing sidecars are refused. |
| `test_File_Discovery.rs` | Extensions, hidden files, the `--include-extension` allow-list and its refusals. |
| `test_Cache.rs` | Hardlink hits, invalidation on content and settings, healing. |
| `test_Metrics.rs`, `test_Integration.rs` | The summary, and the CLI end to end. |

The manual runbook against a real site build is in [Setup](../Setup/linker_Setup.md).
