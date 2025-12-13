# Getting Started — `compressor`

This repo provides a **pipeline-grade, Linux-only** Rust CLI named `compressor` that precompresses static build outputs into sidecar files:
- Brotli: `*.br`
- Gzip: `*.gz`
- Zstd: `*.zst`

It is **framework-agnostic**: Astro is only an example build step.

---

## 1) Quickstart (local)

From the repo root:
```sh
cargo build --release
./target/release/compressor --dir dist --threads auto --no-color
```

This assumes:
- your build output directory exists (e.g. `dist/`)
- your build output is **uncompressed** (no pre-existing `.br/.gz/.zst` sidecars)

---

## 2) Where the cache lives (Task 13)

The cache is **project-local** and derived from `--dir` (not from CWD):
- project root = parent of `--dir`
- cache root = `<project_root>/Cache/Super_Compressor/`

Hardlink restores require:
- `dist/` and `Cache/Super_Compressor/` on the **same filesystem**

---

## 3) What to read next

- Canonical pipeline workflow: `Project_Manag/Docs/Architecture/workflow.md`
- CLI flags and failure semantics: `Project_Manag/Docs/cli_Reference.md`
- Integration into CI/build pipelines: `Project_Manag/Docs/integration_Guide.md`
- High-level architecture overview: `Project_Manag/Docs/compressor_Overview.md`
- Limitations: `Project_Manag/Docs/limitations.md`
- Troubleshooting: `Project_Manag/Docs/troubleshooting.md`
