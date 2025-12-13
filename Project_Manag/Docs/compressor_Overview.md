# Compressor Overview

This document captures the current state of our static-asset compression tool: what we built, which libraries we chose, how to run it, and what’s next.

## What we built
- A Rust CLI (`compressor`) that post-processes Astro build output (or any static directory) and produces pre-compressed sidecars: `.br`, `.gz`, `.zst`.
- Uses native C libraries for maximum performance and quality:
  - **Brotli** via `brotli2` (libbrotli)
  - **Gzip** via `libdeflate-sys` (libdeflate, faster than zlib)
  - **Zstd** via `zstd-sys` (libzstd)
- Parallelized with Rayon: each codec runs across a custom thread pool (`--threads`), saturating multiple cores.
- Task 13 cache: avoids recompressing unchanged files by restoring cached sidecars via Linux hardlinks.

## Why these choices
- Native C bindings give best-in-class speed and ratios (no JS/WASM).
- `brotli2`: stable libbrotli FFI; highest compression for text assets.
- `libdeflate-sys`: materially faster gzip than zlib, better ratios.
- `zstd-sys`: excellent speed/ratio balance; useful for CDNs/proxies.
- Rayon pools per codec so we can cap CPU usage explicitly.

## Current CLI usage
From repo root:
```sh
cargo run -- --dir dist --brotli --gzip --zstd --threads 8
```
Flags:
- `--dir <path>`: directory to compress (e.g., Astro `dist`).
- `--brotli/--no-brotli`, `--gzip/--no-gzip`, `--zstd/--no-zstd`: enable/disable codecs (default enabled).
- `--threads <n>|auto`: number of worker threads per codec (auto = min(physical cores - 1, file count)).
- `--brotli-level <0-11>` default 11, `--gzip-level <1-12>` default 12, `--zstd-level <1-22>` default 19.

Outputs:
- Sidecar files alongside originals:
  - `file.ext.br`
  - `file.ext.gz`
  - `file.ext.zst`
- Logs per codec: start/end, OK/FAIL.
- Metrics summary (Task 8): totals, ratios, per-codec durations printed at end of run.
- Logs now color-coded/aligned (Task 9): per-file lines with status and Unicode arrow; `--no-color` flag disables ANSI for CI.
- Automated test suite (Task 10+13): golden-file checks, discovery tests, cache semantics (hardlink hits + invalidation), integration CLI, and metrics snapshots via `cargo test`.
- Auto threads (Task 12): `--threads auto` resolves to min(physical cores - 1, file count) with floor 1; logged for clarity; manual values still supported.

## Task 13 — Cache semantics (pipeline-grade)

Problem:
- `astro build` wipes and recreates `dist/` every run.
- High-quality compression (especially Brotli) is CPU-expensive.
- Most files are unchanged across builds, so recompressing is wasted work.

Solution:
- The compressor maintains a **project-local cache** and restores cached sidecars via **hardlinks**.

Cache location (default):
- Derived from `--dir` (not from CWD):
  - project root = parent of `--dir`
  - cache root = `<project_root>/Cache/Compressor/`

Cache layout:
```
Cache/
  Compressor/
    index.json
    artifacts/
      brotli/<hash>.br
      gzip/<hash>.gz
      zstd/<hash>.zst
```

Key invariants:
- Linux-only, controlled environment.
- `--dir` and cache must be on the same filesystem (hardlinks).
- Destination sidecars must not already exist (no silent overwrite).
- Corrupt index is recoverable (warn + cold rebuild); hardlink failures are fatal by default.

Index notes:
- `index.json` is written atomically (temp file + rename), so its timestamp may change on each run.
- Key order in `index.json` is deterministic (diff-friendly), but order is not semantically meaningful.

Cache flags:
- `--cache/--no-cache`: enable/disable cache (default ON).
- `--force-recompress`: ignore cache hits; recompress everything (still refreshes cache if enabled).
- `--allow-copy-fallback`: if hardlink fails, fall back to file copy (explicit opt-in only).

## Integration into a pipeline

This tool is pipeline-centric and framework-agnostic:

- Build step (example): `bun astro build` → produces `dist/`
- Compress step: `compressor --dir dist`
- Deploy step: transfer the prepared `dist/` (originals + sidecars)

The compressor is deliberately not shipped as a framework plugin in this repo; integrations are treated as optional helpers outside the core tool.

## Notes / caveats
- Naming: project follows `camel_Case_With_Underline` per house style; lints are relaxed accordingly.
- Test assets live in `tests/` (fixtures + golden) and are explicitly whitelisted in `.gitignore`.
- `brotli2` is lightly maintained but wraps stable libbrotli; we can fork if upstream lags on security/toolchain updates.

## Next steps (optional improvements)

This tool is already pipeline-ready. Future work should be deliberate and should not weaken invariants:

- Add an advanced `--cache-dir` override (with strict same-filesystem requirement).
- Add a first-class “supported extensions” doc or configurable extension list (only if we can keep behavior boring and deterministic).
- Reduce double-reads (hash + compression) if profiling shows it matters.
- If you have an older cache directory from a previous version, rename it to `Cache/Compressor/` to reuse it (optional).
