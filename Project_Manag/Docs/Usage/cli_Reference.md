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
- `--include-extension <EXT>`: adds an input extension to the eleven web defaults, from a fixed allow-list: `csv`, `tsv`, `map`, `jsonl`, `webmanifest`, `ttf`, `otf`, `so`, and the code and config files `py`, `rs`, `ts`, `tsx`, `jsx`, `kt`, `kts`, `go`, `sh`, `sql`, `toml`, `yaml`, `yml`. Repeat it or separate values with commas (`--include-extension so,jsonl`). A value is a bare ASCII extension without dot or path, matched without regard to case; naming a default extension again is accepted and changes nothing. Any other extension stops the run with exit status 1 and an error that lists the supported ones. Already-compressed formats (images, audio, video, archives, `woff2`) are never accepted. Which files are picked: [What the compressor does](../Descr/compressor_Overview.md).

## Codecs

- `--brotli` / `--no-brotli`, `--gzip` / `--no-gzip`, `--zstd` / `--no-zstd`.
- Every codec is on by default. The negative flag wins: `--no-gzip` turns gzip off even when `--gzip` is also given. Turning all three off stops the run with exit status 2, because it would write nothing.

## Levels

| Flag | Range | Default |
| --- | --- | --- |
| `--brotli-level` | 0 to 11 | 11 |
| `--gzip-level` | 1 to 12 | 12 |
| `--zstd-level` | 1 to 22 | 19 |

A value outside the range stops the run before anything is read, with exit status 2 and a message that names the flag, the value and the allowed range.

## Threads

- `--threads <N|auto>` (default `auto`). A codec's compression pool uses this many workers. Its separate cache-restore pool uses the smaller of this size and four. It takes `auto` (in any case) or a whole number from 1 up. Anything else stops the run with exit status 2.
- `auto` is `physical cores - 1`, capped by the number of files, never below 1. It leaves one core free on a shared build server and starts no large pool for three files.

## Output

- Fresh sidecars and cache copies are written and synced in temporary files next to their destinations. The final name appears only after the write succeeds. An existing destination is preserved.
- `--no-color`: no ANSI colours. Use it in CI logs.
- `--report <PATH>`: publishes a JSON inventory as the last step of a successful run, after saving the cache index when caching is enabled. Before compression, the tool checks that the destination is absent and its parent directory exists. A failed run publishes no report. [Native packs](native_Packs.md)
- The run ends with a summary: files, bytes before and after, ratio and time per codec, and cache hits and misses.

## Cache

- `--cache` / `--no-cache`: on by default; the negative flag wins.
- `--cache-dir <PATH>`: an explicit cache folder, for a nested output such as `dist/client` (the derived default would land inside the build). It must be outside the compressed folder. Use the same filesystem for hardlinks or opt into copying with `--allow-copy-fallback`.
- `--force-recompress`: recompresses all selected files for enabled codecs. With caching enabled, it atomically replaces each cached artifact with the fresh result. Sidecars from earlier builds keep their original inode and bytes.
- `--allow-copy-fallback`: when a hardlink fails, copy the file instead. Off by default, and only for an environment where the filesystem rule cannot be met.

After upgrading to the C Brotli 1.2.1 encoder, the first run rebuilds Brotli sidecars in an existing cache. Gzip and Zstandard can still use their cached sidecars.

Where the cache lives by default and how it decides a hit: [Cache design](../Architecture/cache_Design.md).

## Help and version

- `-h` / `--help` prints the help and exits.
- `-V` / `--version` prints the version and exits.

## Exit behavior

The run stops with a non-zero exit when:

- `--dir` is missing. If the supplied path is missing or is not a directory, the error names that path.
- A level is out of range, a `--threads` value is not `auto` or a whole number from 1 up, or an `--include-extension` value is invalid or not on the allow-list.
- `--cache-dir` is combined with `--no-cache` (exit status 2).
- Every codec is turned off (exit status 2).
- A sidecar it would write already exists.
- A hardlink restore or store fails (unless `--allow-copy-fallback`).
- The cache folder cannot be resolved, or `index.json` cannot be written.
- An encoder, sidecar write, sync or publication fails, or an input changed while the run read it (with `--report`).
- The report destination is occupied, its parent directory is missing or invalid, or writing or publishing the report fails.

It warns and continues when:

- `index.json` of the cache is unreadable or corrupt (the cache counts as empty, this run is cold);
- an artifact named in the index is missing (a cache miss, compressed again and stored).

Why the line is drawn here: [Failure policy](../Decisions/failure_Policy.md).
