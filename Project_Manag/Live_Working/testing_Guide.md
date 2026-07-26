---
title: Testing Guide (Pipeline + Task 13)
audience: developers
scope: runbook / checklist (manual verification)
---

# Why this exists

`compressor` is a pipeline step that operates on a static output directory (usually `dist/`).
This guide lists the *important* manual tests to validate:
- CLI correctness (flags behave as documented)
- output artifacts (`*.br/*.gz/*.zst`)
- Task 13 cache semantics (hashing + hardlink restore + strict invariants)

This is intentionally Linux-first and strict: if an invariant is violated, we want a hard failure.

To make tests easy to run and share, each “first-class” test has a copy/paste-friendly shell script:
- `Project_Manag/Live_Working/Testing_Scripts/`

---

# Test Target (Real Project)

We use the Astro project here because it reliably produces a realistic `dist/` tree:

`/home/jav/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/1_Web_Service/0_Bubble_Tea`

Build command (uses `bun`, not `npm`):
- `bun astro build`

Expected layout after build:
- `<project_root>/dist/` (created by Astro)
- `<project_root>/Cache/Super_Compressor/` (created/used by `compressor`, gitignored, persistent)

---

# Pre-flight Checks (must pass)

- [ ] Linux host (hard invariant).
- [ ] `dist/` exists (produced by `bun astro build`).
- [ ] Cache filesystem invariant:
  - `dist/` and `Cache/Super_Compressor/` must be on the **same filesystem** for hardlinks.
  - Suggested check: `df -T dist Cache/Super_Compressor` (types + mounts should match).

---

# How to run the scripts

Scripts are step-based: run exactly one, report results, then move on.

Example (Test 01):
- `bash Project_Manag/Live_Working/Testing_Scripts/test_01_Brotli_Only.sh`

Example (Test 02: warm run cache hit + hardlink):
- `bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh`

Example (Test 03: all codecs output + cache populate):
- `bash Project_Manag/Live_Working/Testing_Scripts/test_03_All_Codecs.sh`

Example (Test 04: all codecs cache hit + hardlink):
- `bash Project_Manag/Live_Working/Testing_Scripts/test_04_All_Codecs_Cache_Hit_Hardlink.sh`

Example (Test 05: single-file invalidation):
- `bash Project_Manag/Live_Working/Testing_Scripts/test_05_Content_Change_Invalidation.sh`
  - Note: Test 05 uses a unique per-run marker so you can rerun it repeatedly; each run forces a fresh invalidation for the chosen file.

If your Bubble_Tea project lives somewhere else, pass it as arg1:
- `bash Project_Manag/Live_Working/Testing_Scripts/test_01_Brotli_Only.sh /abs/path/to/0_Bubble_Tea`
- `bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh /abs/path/to/0_Bubble_Tea`
- `bash Project_Manag/Live_Working/Testing_Scripts/test_03_All_Codecs.sh /abs/path/to/0_Bubble_Tea`
- `bash Project_Manag/Live_Working/Testing_Scripts/test_04_All_Codecs_Cache_Hit_Hardlink.sh /abs/path/to/0_Bubble_Tea`
- `bash Project_Manag/Live_Working/Testing_Scripts/test_05_Content_Change_Invalidation.sh /abs/path/to/0_Bubble_Tea`

If your `compressor` binary is somewhere else, override via env:
- `COMPRESSOR_BIN=/abs/path/to/compressor bash Project_Manag/Live_Working/Testing_Scripts/test_01_Brotli_Only.sh`
- `COMPRESSOR_BIN=/abs/path/to/compressor bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh`
- `COMPRESSOR_BIN=/abs/path/to/compressor bash Project_Manag/Live_Working/Testing_Scripts/test_03_All_Codecs.sh`
- `COMPRESSOR_BIN=/abs/path/to/compressor bash Project_Manag/Live_Working/Testing_Scripts/test_04_All_Codecs_Cache_Hit_Hardlink.sh`
- `COMPRESSOR_BIN=/abs/path/to/compressor bash Project_Manag/Live_Working/Testing_Scripts/test_05_Content_Change_Invalidation.sh`

To see full `compressor` stdout (all CACHE_HIT / CACHE_MISS lines), set:
- `SHOW_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh`
- `SHOW_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_04_All_Codecs_Cache_Hit_Hardlink.sh`
- `SHOW_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_05_Content_Change_Invalidation.sh`

To keep the captured output file for debugging (instead of deleting it), set:
- `KEEP_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh`
- `KEEP_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_04_All_Codecs_Cache_Hit_Hardlink.sh`
- `KEEP_OUTPUT=1 bash Project_Manag/Live_Working/Testing_Scripts/test_05_Content_Change_Invalidation.sh`

To verify the hardlink for a different file than `index.html`, set `FILE_REL`:
- `FILE_REL=_astro/some_File.js bash Project_Manag/Live_Working/Testing_Scripts/test_02_Cache_Hit_Hardlink.sh`

---

# Minimal “Must Pass” Suite (fast)

If time is limited, run these first:
- [ ] CLI runs and produces sidecars for all enabled codecs.
- [ ] Second run on identical output produces **cache hits**.
- [ ] Sidecars restored on hit are **hardlinks** (same inode as cache artifact).
- [ ] Content change invalidates cache (miss + recompress).
- [ ] Existing destination sidecar causes a **hard failure** (no overwrite).

---

# A) Smoke / Safety Tests

- [ ] Missing `--dir` fails with a clear error.
- [ ] `--dir` points to a non-existent directory fails with a clear error.

---

# B) CLI Argument Tests (parsing + behavior)

## Codec enable/disable
- [ ] `--brotli --no-gzip --no-zstd` creates only `*.br`
- [ ] `--no-brotli --gzip --no-zstd` creates only `*.gz`
- [ ] `--no-brotli --no-gzip --zstd` creates only `*.zst`
- [ ] `--brotli --gzip --zstd` creates all sidecars
- [ ] `--no-brotli --no-gzip --no-zstd` does not create sidecars (should exit cleanly)

## Levels (clamping)
- [ ] Out-of-range levels clamp exactly as documented:
  - `--brotli-level <too_low|too_high>`
  - `--gzip-level <too_low|too_high>`
  - `--zstd-level <too_low|too_high>`

## Threads
- [ ] `--threads auto` chooses a reasonable value:
  - does not exceed physical cores
  - does not exceed file count
- [ ] invalid `--threads` value falls back predictably (current behavior is `1`)

## Output formatting
- [ ] `--no-color` removes ANSI escape sequences from output.

---

# C) Output Artifact Tests (what is created)

- [ ] Sidecars are written next to originals inside `dist/`:
  - Brotli: `file.ext.br`
  - Gzip: `file.ext.gz`
  - Zstd: `file.ext.zst`
- [ ] Only supported extensions are compressed (others are ignored).
- [ ] Recursion works: nested `dist/**` assets get compressed.
- [ ] Sidecars are non-empty (quick sanity check).

---

# D) Strict Invariants (must fail loudly)

## Destination sidecar already exists
Why: we do not silently overwrite pipeline outputs; this surfaces broken orchestration.

- [ ] Create any `dist/<file>.br` manually (or keep one from a previous run).
- [ ] Run with Brotli enabled.
- [ ] Expect a hard failure mentioning an invariant violation (destination already exists).

## Same-filesystem hardlink invariant
Why: Task 13 requires hardlinks to be deterministic and fast.

- [ ] Put `Cache/Super_Compressor/` on a different filesystem than `dist/` (only if you can do it safely).
- [ ] Run with cache enabled.
- [ ] Expect a hard failure (EXDEV) unless `--allow-copy-fallback` is explicitly enabled.

---

# E) Task 13 Cache Semantics (the core)

## 1) Cold run populates cache
- [ ] Ensure `Cache/Super_Compressor/` does not exist (or is empty).
- [ ] Run `compressor` on `dist/`.
- [ ] Expect mostly cache misses and compression work.
- [ ] Expect `Cache/Super_Compressor/index.json` to be created.
- [ ] Expect artifacts under `Cache/Super_Compressor/artifacts/<codec>/...`.

## 2) Warm run restores via hardlink (cache hit)
Why: this is the main performance win.

- [ ] Run `bun astro build` again (it wipes/recreates `dist/`).
- [ ] Run `compressor` again with identical codec settings.
- [ ] Expect **CACHE_HIT** logs for many files.
- [ ] Verify hardlink behavior for at least one file:
  - cache artifact and dist sidecar must share the same inode
  - link count should be `>= 2`
  - Suggested check: `stat -c '%i %h %n' <cache_artifact> <dist_sidecar>`

## 3) Invalidation on content change
- [ ] Modify a generated file in `dist/` (or rebuild with a change).
- [ ] Run `compressor`.
- [ ] Expect cache miss and recompress for that file.

## 4) Invalidation on settings change
- [ ] Keep file content identical.
- [ ] Change compression level (e.g. `--brotli-level`).
- [ ] Run `compressor`.
- [ ] Expect cache miss and a new artifact hash.

## 5) Cache healing
Why: cache corruption should be recoverable, but not silently ignored.

- [ ] Corrupt `Cache/Super_Compressor/index.json` (truncate or write invalid JSON).
- [ ] Run `compressor`.
- [ ] Expect a loud warning and a cold-cache rebuild (not a crash).

- [ ] Delete a specific artifact file referenced by the index.
- [ ] Run `compressor`.
- [ ] Expect a cache miss for that file and re-compression, healing the cache.

## 6) Force / disable switches
- [ ] `--force-recompress` recompresses even when a cache hit is possible.
- [ ] `--no-cache` does not consult/restore from cache (pipeline “always recompress” mode).

---

# F) Real-world “Did We Break Anything?” Check

Compression should be a pure optimization step.

- [ ] After running `compressor`, start a local preview/serve step (whatever the project uses).
- [ ] Confirm site behavior matches expectations.
