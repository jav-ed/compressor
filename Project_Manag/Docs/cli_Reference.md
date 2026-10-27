# CLI Reference — `compressor`

This is the canonical CLI reference for the Rust `compressor` binary.

---

## Quickstart

Build and run:
```sh
cargo build --release
./target/release/compressor --dir dist
```

Typical run (all codecs enabled, auto threads):
```sh
./target/release/compressor --dir dist --brotli --gzip --zstd --threads auto
```

CI-friendly (disable ANSI colors):
```sh
./target/release/compressor --dir dist --no-color
```

---

## Required argument

- `--dir <PATH>`
  - Directory to compress (typically your static build output such as `dist/`)
  - Must exist

---

## Supported file discovery

The compressor targets text-like assets and WebAssembly binaries that benefit from reusable HTTP sidecars.

Default extensions (case-insensitive, unchanged):
- `html`, `css`, `js`, `mjs`, `cjs`, `json`, `svg`, `xml`, `txt`, `wasm`

Notes:
- `--include-extension so --include-extension jsonl` adds explicit uncompressed input extensions. Comma-separated values also work. Values are bare ASCII extensions, without a leading dot or path. Defaults remain included.
- Invalid and already-compressed extensions fail before encoding. Discovery errors are fatal rather than silently skipping unreadable entries. Symlinks and hidden files are not selected.
- Sidecar files themselves (`.br/.gz/.zst`) are never inputs.
- Brotli uses text mode for the default text assets and opt-in JSONL. WebAssembly and other opt-in binary extensions use generic mode; cache hashing uses the same decision.

## Machine-readable inventory

`--report PATH` creates a new JSON report after successful encoding, with schema 1, selected levels, exact input/output relative paths, byte lengths and SHA-256. The destination must not already exist; its parent directory must exist. Reports contain no file content.

Inputs are fingerprinted before encoding and rechecked afterwards. Every enabled codec must have its regular sidecar file. Changed inputs, absent outputs, report write/sync failures and existing report paths are hard errors. The report is produced for cache hits too. It establishes byte identities, not a decompression test, module signature, update-security policy or publication approval; the calling pipeline owns those checks.

Example for a reviewed native/data staging folder, Brotli only:

```sh
compressor --dir native-stage --include-extension so,jsonl \
  --no-gzip --no-zstd --threads 2 --no-color --report native-report.json
```

Use fresh build output. Do not rename a library to `.wasm` to trigger discovery, compress existing sidecars again, or edit cache hardlinks in place.

---

## Codec flags

Codec enablement rule:
- Default ON
- `--no-<codec>` forces OFF
- `--<codec>` forces ON (unless the disable flag is also present)

Flags:
- `--brotli` / `--no-brotli`
- `--gzip` / `--no-gzip`
- `--zstd` / `--no-zstd`

---

## Compression levels

- `--brotli-level <0-11>` (default `11`)
- `--gzip-level <1-12>` (default `12`)
- `--zstd-level <1-22>` (default `19`)

Invalid values are normalized to safe defaults (and a warning is printed).

---

## Threads

- `--threads <N|auto>` (default `auto`)

`auto` resolves to:
- `min(physical_cores - 1, file_count)` with a floor of `1`

Why:
- avoids oversubscription on shared build servers
- avoids spinning up large pools for tiny inputs

---

## Output formatting

- `--no-color`
  - Disables ANSI color output (recommended for CI logs)

---

## Cache (Task 13)

Cache enablement rule:
- Default ON
- `--no-cache` forces OFF
- `--cache` forces ON (unless the disable flag is present)

Flags:
- `--cache` / `--no-cache`
- `--cache-dir <PATH>`
  - Uses an explicit persistent cache directory when `--dir` targets a nested build folder.
  - The cache must remain outside the compressed output tree.
- `--force-recompress`
  - Ignores cache hits and recompresses everything (still refreshes cache if enabled)
- `--allow-copy-fallback`
  - If hardlink fails, fall back to file copy (explicit opt-in only; never default)

Cache location (default):
- Derived from `--dir` (not from CWD)
- project root = parent of `--dir`
- cache root = `<project_root>/Cache/Super_Compressor/`
- `--cache-dir` replaces the derived root when supplied

Cache invariants:
- Linux-only
- `--dir` and the cache must be on the same filesystem for hardlinks
- Destination sidecars must not already exist (no silent overwrite)

---

## Exit behavior (important)

Fatal errors (exit non-zero):
- missing/invalid `--dir`
- destination sidecar already exists
- hardlink restore/store failures (unless `--allow-copy-fallback`)
- any compression failure

Recoverable conditions (warn + continue):
- corrupt/unreadable `index.json` (cache treated as empty; cold rebuild)
- missing cache artifact referenced by index (treated as cache miss; recompress + heal)
