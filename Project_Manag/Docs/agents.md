# Agents Quick Guide

Purpose: orient agents/devs fast on how to use and extend the compressor.

Docs entry point:
- `Project_Manag/Docs/getting_Started.md`

## Core facts
- Repo: Rust CLI `compressor` that precompresses static assets to `.br`, `.gz`, `.zst`.
- Codecs: Brotli (`brotli2`), Gzip (`libdeflate-sys`), Zstd (`zstd-sys`); all native C bindings.
- Parallelism: Rayon thread pools per codec; `--threads` controls worker count.
- Logging: color-coded/aligned; `--no-color` disables ANSI for CI.
- Metrics: printed at end (totals, ratios, per-codec durations).
- Task 13 cache: project-local `Cache/Super_Compressor/` with content+settings hashing + hardlink restore/store.
- Pipeline usage: run `compressor` after your static build step (Astro is only one example).

## Run locally
```sh
cargo run -- --dir dist --brotli --gzip --zstd --threads auto
# CI-safe (no color)
cargo run -- --dir dist --brotli --gzip --zstd --threads auto --no-color
```

## Flags
- `--dir <path>`: target directory (Astro `dist`).
- `--brotli/--no-brotli`, `--gzip/--no-gzip`, `--zstd/--no-zstd`: enable/disable codecs.
- `--threads <n>`: worker threads per codec.
- `--no-color`: disable ANSI styling.
- Levels: `--brotli-level 0-11` (default 11), `--gzip-level 1-12` (default 12), `--zstd-level 1-22` (default 19).
- Cache (Task 13):
  - default ON (project-local cache derived from `--dir`'s parent)
  - `--cache/--no-cache`: enable/disable cache
  - `--force-recompress`: ignore cache hits; recompress everything (still refreshes cache if enabled)
  - `--allow-copy-fallback`: if hardlink fails, fall back to copy (never default; loud warning)

## Build binary for integration
```sh
cargo build --release
# binary at target/release/compressor[.exe]
```

## Tests
```sh
cargo test
```
Coverage:
- Golden outputs per codec (`tests/test_Brotli.rs`, `test_Gzip.rs`, `test_Zstd.rs`)
- Discovery, cache semantics (hardlink hits + invalidation), metrics summary, CLI integration, parallel stress (100 files).

## House rules
- Naming: `camel_Case_With_Underline`; folders start uppercase.
- Comments: explain intent/why; keep files <=300 lines.
- Invariants (Task 13): destination sidecars must not already exist (no silent overwrite); hardlink restore/store is strict by default.

## Files to know
- `src/main.rs`: CLI, phases, metrics, logging.
- `src/*_Compressor.rs`: per-codec logic.
- `src/cache_*.rs`: Task 13 cache hashing/index/hardlink helpers + per-codec phases.
- `src/metrics.rs`: aggregation + summary.
- `src/log_Styles.rs`: color/alignment helpers.
- `Project_Manag/Docs/compressor_Overview.md`: architecture summary.
