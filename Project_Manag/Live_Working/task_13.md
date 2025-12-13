# Task_13 — Build-Time Compression Cache (Working Notes)

This file is the **planning truth** for Task_13.
It captures:
- what we demand (requirements + invariants)
- what already exists in the other implementation
- where the other implementation is misaligned / wrong
- the decision: port-as-guideline vs reimplement

---

## 1) Our Demands (Requirements + Invariants)

Source of truth:
- `Project_Manag/Docs/Architecture/workflow.md`
- `Project_Manag/Docs/agents.md`
- team clarifications (pipeline-centric, Linux-only, strict invariants)

### 1.1 Core Mental Model

- The system is **pipeline-centric**, not Astro-centric.
- Astro is a build step that produces static artifacts.
- The compressor is a **standalone CLI** that optimizes artifacts.
- The pipeline orchestrates: `Build → Compress → Deploy → Serve`.

### 1.2 Inputs / Outputs

- Input: `--dir <PATH>` points to the build output directory (e.g. `dist/`).
- Output: sidecars next to originals:
  - Brotli: `file.ext.br`
  - Gzip: `file.ext.gz`
  - Zstd: `file.ext.zst`

### 1.3 Cache Location (Project-Local)

- Cache is **project-owned and project-scoped** (gitignored).
- Default cache root is derived from `--dir`'s project root so it strongly implies the same filesystem.
  - Expected layout:
    - `<Project_Root>/dist/`
    - `<Project_Root>/Cache/Super_Compressor/`
- The cache is safe to delete any time (worst case = cold rebuild).
- Advanced override is allowed (optional): `--cache-dir <PATH>`
  - Documented requirement: must be on the same filesystem as `--dir` for hardlinks to work.

### 1.4 Cache Semantics (Task_13)

- Cache key must represent **content + settings**.
- For each input file and codec:
  1) Compute a hash from:
     - file content bytes
     - codec name (brotli/gzip/zstd)
     - codec settings (level, and any codec-specific parameters)
     - cache schema version (so future schema changes invalidate safely)
  2) Look up the cache index:
     - key: relative path under `--dir` (e.g. `assets/app.js`)
     - value: per-codec hash
  3) If cache hit and artifact exists:
     - restore the sidecar into `--dir` via **Linux hardlink**
  4) If cache miss:
     - compress the file (create sidecar in `--dir`)
     - store the result into the cache (content-addressed by hash)

### 1.5 Hardlink Policy (Strict by Default)

- Linux-only, controlled environment.
- Hardlink restore is **mandatory by default**.
- Cross-filesystem hardlink failure is a configuration error and must be **fatal** by default.
- Optional explicit escape hatch may exist (advanced):
  - `--allow-copy-fallback` (never default; loud warning)

### 1.6 Failure Philosophy

Fatal (build must stop):
- `--dir` missing / invalid.
- Destination sidecar already exists (no silent overwrite).
- Hardlink restore/store fails (EXDEV, permissions, etc.) unless explicitly overridden.
- Invariant violations / explicit misconfiguration.

Recoverable (warn + continue):
- Corrupt / unreadable `index.json` (cache is an optimization) → treat as empty.
- Missing artifact file referenced by index → treat as miss, recompress, and heal cache.

### 1.7 Correctness + Determinism

- Cache index writes must be atomic (avoid partially-written JSON).
- Cache is not a source of truth; it must never break correctness.
- Output is deterministic for the given input + settings.

---

## 2) What the Other Implementation Already Has

Location:
- `/home/jav/Schreibtisch/Javed/0_Right_Sirat/1_Code/09_Explore_Tools/04_Webserver/astro-compressor/super_Compressor`

This implementation already contains a full Task_13-style cache system.

### 2.1 Cache Building Blocks

- `src/cache_Hash.rs`
  - Uses `blake3`
  - Includes `CACHE_SCHEMA_VERSION`
  - Hash inputs include codec + settings + content bytes
- `src/cache_Index.rs`
  - `index.json` maps `relative_path_under_dir -> codec -> hash`
  - Corrupt/unreadable index is recoverable (warn + empty)
  - Atomic store (`.tmp` + rename)
- `src/cache_Manager.rs`
  - Defines codec metadata (name, extension, artifact subdir)
  - Hardlink restore: `cache_artifact → dist_sidecar`
  - Hardlink store: `dist_sidecar → cache_artifact`
  - EXDEV handling is fatal by default
  - Optional `--allow-copy-fallback`

### 2.2 CLI / Behavior

- Linux-only check (fails fast on non-Linux).
- Cache flags exist:
  - `--cache` / `--no-cache` (default ON)
  - `--force-recompress`
  - `--allow-copy-fallback`
- On cache hit:
  - prints `CACHE_HIT`
  - restores sidecar via hardlink
- On cache miss:
  - prints `CACHE_MISS`
  - compresses and stores into cache
- Sidecar destination already exists:
  - treated as invariant violation (fatal)

### 2.3 Tests Proving Task_13 Semantics

- `tests/test_Cache.rs`
  - cache hit restores via hardlink (same inode + nlink>=2)
  - invalidation on input file change
  - invalidation on compression level change

Conclusion: the other implementation is **not just partial**; it is already a working Task_13 cache design with tests.

---

## 3) Where the Other Implementation Is Wrong / Misaligned

The implementation is close, but not perfectly aligned with our clarified direction and house rules.

### 3.1 Cache Dir Derivation Rule (Important)

Current behavior:
- cache base is resolved from **current working directory**:
  - `Cache/Super_Compressor/` relative to `CWD`

Why this is a problem:
- It depends on the pipeline always setting CWD correctly.
- It is less explicit than deriving from `--dir`'s project root.
- It weakens the "same filesystem as --dir" guarantee unless the pipeline is perfect.

Required change:
- Default cache path must be derived from `--dir`'s parent/project root (explicit rule).
- `--cache-dir` may exist as an advanced override with documented same-filesystem requirement.

### 3.2 House Rule: Max 300 Lines per File

Current state:
- `src/main.rs` in the other implementation is very large and repetitive (per-codec cache logic blocks).

Required change:
- Split cache logic into focused modules (e.g. `cache_Manager`, `cache_Index`, `cache_Hash`, plus a thin per-codec runner).
- Keep files small and readable (≤300 lines) while adding high-quality “why” comments.

### 3.3 Naming / Packaging

Current state:
- Still named `super_Compressor` (crate + binary).
- Cache folder name is `Cache/Super_Compressor/`.

Planned direction:
- Root folder stays `compressor` (repo root).
- Rust crate folder can be `Compressor/` (folder naming rule).
- Rust binary/crate name should become `compressor`.

Decision needed:
- Whether cache folder should remain `Cache/Super_Compressor/` for continuity, or be renamed (and how to migrate).

### 3.4 Efficiency Notes (Not “Wrong”, but Worth Improving)

Current state:
- Hashing reads full file bytes into memory in `main.rs`.
- Miss compression then reads again in codec compressor (double read).

Potential improvement:
- Stream the hash from file on disk to reduce memory overhead.
- Optional: reuse bytes for compression (only if it remains simple and clear).

---

## 4) Decision: Port as Guideline vs Reimplement

### Option A — Port the Existing Task_13 Implementation (Recommended)

Pros:
- Already implements the core Task_13 semantics (hash + index + artifacts + hardlink restore).
- Has tests proving hardlink restores and invalidation behavior.
- Reduces risk and time: we focus on alignment, refactor, and rename instead of inventing.

Cons:
- Needs refactor for file-size/readability rules.
- Needs cache path derivation fix (`CWD` → derived from `--dir`).
- Needs repo-wide naming alignment (`super_Compressor` → `compressor`, folder `Compressor/`).

### Option B — Reimplement from Scratch

Pros:
- We can design the exact module boundaries and style from day one.
- No legacy code migration concerns.

Cons:
- High risk of missing invariants or edge cases.
- More time, more bugs, more test work.
- Duplicates work that already exists and is tested.

### Recommendation

Use the other implementation as the **guideline / baseline** and port it into this repo,
then fix the known misalignments (cache path derivation, refactor for ≤300 lines, naming).

This gives us the fastest path to a correct, strict, pipeline-grade Task_13 implementation.

---

## 5) Port Plan (Concrete Steps + Done Criteria)

Goal:
- Port the existing Task_13 cache implementation from:
  - `04_Webserver/astro-compressor/super_Compressor`
- Into this repo (current workspace):
  - `05_Webpages/compressor/super_Compressor`
- While preserving semantics and aligning the few explicit misalignments.

Non-goals (explicitly deferred):
- Repo-wide rename to `compressor` / `Compressor/` / cache folder rename.
- Performance optimizations (e.g., eliminating double-reads).

### 5.1 Step 0 — Baseline Snapshot (No Behavior Changes)

Actions:
- Record current state:
  - current `super_Compressor/src/*`
  - current tests
- Identify exact files to import from the other repo:
  - `src/cache_Hash.rs`
  - `src/cache_Index.rs`
  - `src/cache_Manager.rs`
  - `src/main.rs` (Task_13-enabled version)
  - `tests/test_Cache.rs` (+ any test adjustments required)
  - `Cargo.toml` dependency additions (`blake3`, `serde`, `serde_json`)

Done criteria:
- We can point to the precise source files + target files for the port.
- No code has been modified yet.

### 5.2 Step 1 — Port Task_13 Files (Baseline Semantics)

Actions:
- Copy the Task_13 cache modules into this repo:
  - add/replace `super_Compressor/src/cache_Hash.rs`
  - add/replace `super_Compressor/src/cache_Index.rs`
  - add/replace `super_Compressor/src/cache_Manager.rs`
- Update `super_Compressor/src/main.rs` to include the cache behavior:
  - linux-only guard
  - cache flags
  - hit/miss restore/store logic per codec
  - sidecar exists => fatal
- Update `super_Compressor/Cargo.toml`:
  - add `blake3`, `serde`, `serde_json`
  - ensure dependency versions are compatible with existing lockfile/toolchain
- Port tests:
  - add `super_Compressor/tests/test_Cache.rs`
  - adjust existing tests if semantics changed (e.g. "skip" → "fatal if exists")

Done criteria:
- `cargo test` passes in `super_Compressor/`.
- `tests/test_Cache.rs` exists and passes.
- Behavior matches other implementation for:
  - cache hit hardlink restore
  - cache invalidation on content/settings change
  - corrupt index recovery
  - fatal invariants (destination exists)

### 5.3 Step 2 — Alignment Fix: Cache Dir Derived From `--dir` (Not CWD)

Problem:
- Other implementation resolves cache root from CWD, which is implicit.

Required behavior:
- Default cache path is derived from `--dir` so it strongly implies same filesystem:
  - project root = parent directory of `--dir` (after normalization/canonicalization where reasonable)
  - cache root = `<project_root>/Cache/Super_Compressor/`

Actions:
- Change cache path resolution logic (likely in `cache_Manager::cache_Paths`):
  - add `resolve_From_Target_Dir(target_Dir_Path: &Path) -> Result<cache_Paths, String>`
  - use this in `main.rs` when cache is enabled
- (Optional advanced) add `--cache-dir <PATH>` override:
  - documented requirement: must be on same filesystem as `--dir`
  - still strict hardlink by default

Done criteria:
- Running from any CWD still uses the correct project-local cache derived from `--dir`.
- `tests/test_Cache.rs` continues to pass using a temp project root with `dist/`.

### 5.4 Step 3 — Refactor Oversized Code to Respect House Rules (≤300 Lines)

Problem:
- Task_13 version of `main.rs` is large and repetitive.

Actions:
- Split into small modules with clear responsibilities and strong “why” comments:
  - example structure (names are flexible):
    - `cache_Pipeline.rs` (hit/miss classification, restore/store orchestration)
    - `cli_Config.rs` (CLI parsing + normalization rules)
    - keep `cache_{Hash,Index,Manager}.rs` focused
- Keep each file ≤300 lines.
- Avoid abstractions that hide behavior: clarity over cleverness.

Done criteria:
- No single file exceeds 300 lines.
- Behavior is identical (tests prove this).
- Comments explain:
  - invariants
  - failure classification
  - why hardlinks are mandatory

### 5.5 Step 4 — Docs + Pipeline-Centric Comments

Actions:
- Update docs in this repo so they match pipeline authority:
  - `Project_Manag/Docs/agents.md` (if it mentions outdated semantics)
  - `Project_Manag/Docs/compressor_Overview.md` (if needed)
  - add/update `super_Compressor/README.md` to describe Task_13 cache behavior
- Ensure wording is framework-agnostic:
  - Astro is an example build step, not the owner.

Done criteria:
- Docs describe: `Build → Compress → Deploy → Serve`.
- Cache description matches implementation (derived from `--dir`).

### 5.6 Step 5 — Final Verification Checklist

Must pass:
- `cargo test` in `super_Compressor/`
- Cache tests:
  - cache hit restores via hardlink (inode equality)
  - invalidation on file change
  - invalidation on level change

Manual sanity run (optional but recommended):
- Build a small `dist/` fixture and run:
  - first run: shows `CACHE_MISS`, writes cache artifacts
  - wipe `dist/` and rebuild originals
  - second run: shows `CACHE_HIT`, restores via hardlink

---

## 6) Follow-Up Milestone (After Task_13 Port)

Rename plan (separate decision, separate task):
- Rename Rust crate/binary: `super_Compressor` → `compressor`
- Possibly rename cache folder: `Cache/Super_Compressor/` → `Cache/Compressor/` (with migration rules)
- Update integration path and any docs/tests referencing the old name
