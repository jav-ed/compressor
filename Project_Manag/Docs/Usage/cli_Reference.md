# Usage: CLI reference

Every flag of `compressor`, its default, and what ends a run. `compressor --help` prints the same list from the code; this page adds the rules behind it.

## Quickstart

```sh
cargo build --release
./target/release/compressor --dir dist                 # all three codecs, auto threads, cache on
./target/release/compressor --dir dist --no-color      # the same for CI logs
```

## Input

- `--dir <PATH>` (required): the folder to compress, usually a build output such as `dist/`. It must exist.
- `--include-extension <EXT>`: adds an input extension to the ten web defaults. Repeat it or separate values with commas (`--include-extension so,jsonl`). A value is a bare ASCII extension without dot or path; an extension of an already-compressed format is refused. Which files are picked: [What the compressor does](../Descr/compressor_Overview.md).

## Codecs

- `--brotli` / `--no-brotli`, `--gzip` / `--no-gzip`, `--zstd` / `--no-zstd`.
- Every codec is on by default. The negative flag wins: `--no-gzip` turns gzip off even when `--gzip` is also given.

## Levels

| Flag | Range | Default |
| --- | --- | --- |
| `--brotli-level` | 0 to 11 | 11 |
| `--gzip-level` | 1 to 12 | 12 |
| `--zstd-level` | 1 to 22 | 19 |

A value outside the range stops the run before anything is read, with exit status 2 and a message that names the flag, the value and the allowed range.

## Threads

- `--threads <N|auto>` (default `auto`). Each codec runs in its own Rayon pool of this size. It takes `auto` (in any case) or a whole number from 1 up; anything else stops the run with exit status 2.
- `auto` is `physical cores - 1`, capped by the number of files, never below 1. It leaves one core free on a shared build server and starts no large pool for three files.

## Output

- Fresh sidecars and cache copies are written and synced in temporary files next to their destinations. The final name appears only after the write succeeds. An existing destination is preserved.
- `--no-color`: no ANSI colours. Use it in CI logs.
- `--report <PATH>`: publishes a JSON inventory as the last step of a successful run, after saving the cache index when caching is enabled. Before compression, the tool checks that the destination is absent and its parent directory exists. A failed run publishes no report. [Native packs](native_Packs.md)
- The run ends with a summary: files, bytes before and after, ratio and time per codec, and cache hits and misses.

## Cache

- `--cache` / `--no-cache`: on by default; the negative flag wins.
- `--cache-dir <PATH>`: an explicit cache folder, for a nested output such as `dist/client` (the derived default would land inside the build). It must be outside the compressed folder. Use the same filesystem for hardlinks or opt into copying with `--allow-copy-fallback`.
- `--force-recompress`: ignores every cache hit and compresses everything again; the fresh results still refresh the cache.
- `--allow-copy-fallback`: when a hardlink fails, copy the file instead. Off by default, and only for an environment where the filesystem rule cannot be met.

Where the cache lives by default and how it decides a hit: [Cache design](../Architecture/cache_Design.md).

## Exit behavior

The run stops with a non-zero exit when:

- `--dir` is missing or not a folder, a level is out of range, a `--threads` value is not `auto` or a whole number from 1 up, or an `--include-extension` value is invalid;
- a sidecar it would write already exists;
- a hardlink restore or store fails (unless `--allow-copy-fallback`);
- the cache folder cannot be resolved, or `index.json` cannot be written at the end;
- an encoder, sidecar write, sync or publication fails, or an input changed while the run read it (with `--report`);
- the report destination is occupied, its parent directory is missing, or writing or publishing the report fails.

It warns and continues when:

- `index.json` of the cache is unreadable or corrupt (the cache counts as empty, this run is cold);
- an artifact named in the index is missing (a cache miss, compressed again and stored).

Why the line is drawn here: [Failure policy](../Decisions/failure_Policy.md).
