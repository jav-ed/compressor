# Limitations — `compressor`

This document lists the intentional constraints of the `compressor` CLI so pipelines stay predictable.

---

## Platform / environment

- Linux-only (hard invariant).
- Hardlink-based cache requires the compressed output and `Cache/Super_Compressor/` to be on the **same filesystem**.

---

## File handling behavior

- The tool writes sidecars next to originals:
  - `.br`, `.gz`, `.zst`
- Destination sidecars must **not** already exist:
  - if `file.ext.br` exists, the run fails (no silent overwrite).
- Only a fixed set of “compressible” extensions are discovered (currently not CLI-configurable):
  - `html`, `css`, `js`, `mjs`, `cjs`, `json`, `svg`, `xml`, `txt`, `wasm`
- Brotli selects generic mode for `.wasm`; the remaining supported extensions use text mode.

---

## Cache behavior (Task 13)

- The derived cache directory is `Cache/Super_Compressor/`; nested outputs may set an explicit path with `--cache-dir`.
- Cache is an optimization:
  - safe to delete anytime (cold rebuild)
  - index corruption is recoverable (warn + rebuild)
- Hardlink failures are fatal by default:
  - copy fallback exists only via explicit opt-in (`--allow-copy-fallback`)

---

## Performance notes

- On cache misses, the current implementation reads file bytes for hashing and again for compression (double-read).
  - This is accepted for now in favor of clarity and determinism.
