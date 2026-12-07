# Testing guide

How to check `compressor` by hand against a real site build. `cargo test` covers the rules on small fixtures; this runbook covers what only a real build shows: a full `dist/` tree, a rebuild that wipes it, hardlinks on a real disk.

## What `cargo test` already covers

Run it first; a manual run is only worth doing when it passes. It checks byte-identical output against `tests/golden/` for all three codecs, level ranges, refused sidecars, file discovery, cache hits and misses, forced replacement of cached artifacts, invalidation, the report and the CLI end to end. Which file covers what: [Code map](../Docs/Architecture/code_Map.md).

## Before a manual run

- Linux, and a release build: `cargo build --release`.
- An Astro site whose build writes `dist/` with `bun astro build`. The scripts take the site root as their first argument and expect `dist/` and `Cache/Super_Compressor/` in it.
- `dist/` and the cache on one filesystem, because a cache hit is a hardlink. Check with `df -T dist Cache/Super_Compressor`.

## The scripts

The scripts live in `Code/Manual_Tests/`. Run one, read its result, then go on to the next. Each stops at the first failed check.

| Script | What it proves |
| --- | --- |
| `test_01_Brotli_Only.sh` | On the existing `dist/` (no sidecars yet), `--no-gzip --no-zstd` writes only `.br` files. |
| `test_02_Cache_Hit_Hardlink.sh` | After a rebuild, Brotli sidecars come back from the cache as hardlinks. |
| `test_03_All_Codecs.sh` | A rebuild and a run with all codecs write `.br`, `.gz` and `.zst` and fill the cache. |
| `test_04_All_Codecs_Cache_Hit_Hardlink.sh` | After another rebuild, all three come back as hardlinks. |
| `test_05_Content_Change_Invalidation.sh` | One changed file misses for every codec; an unchanged one still hits. |

```sh
bash Code/Manual_Tests/test_02_Cache_Hit_Hardlink.sh /path/to/site
```

Scripts 02 to 05 rebuild the site themselves. Optional settings, as environment variables:

- `COMPRESSOR_BIN`: another binary than `target/release/compressor`.
- `FILE_REL`: the file to check or change, relative to `dist/` (default `index.html`; scripts 02 to 05).
- `CONTROL_FILE_REL`: the unchanged file that must still hit (default `robots.txt`; script 05).
- `SHOW_OUTPUT=1`: print the full run log (scripts 02 and 05).
- `KEEP_OUTPUT=1`: keep the captured log file (scripts 02, 04 and 05).

## Checks without a script

- **Another filesystem.** With the cache on another mount than `dist/`, a run must stop with EXDEV, and pass with `--allow-copy-fallback` and a warning. Only where a second mount is at hand.
- **The served site.** After a run, serve the build the way the site does (Caddy with `precompressed`) and check that pages load and that responses carry `Content-Encoding: br` for a browser that accepts it.
- **A damaged cache.** Truncate `Cache/Super_Compressor/index.json`: the next run warns, runs cold and writes a fresh index. Delete one artifact: that file misses once and is stored again.
