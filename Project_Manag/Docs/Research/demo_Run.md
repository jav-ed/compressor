# Research: Demo run on a real site build

The numbers the README quotes, with how they were made, so anyone can check or repeat them. It is one run on one machine, not a benchmark; the measurements across settings and sites belong to the sibling `Web_Compression_Study`.

## Setup

- **Date and machine:** 2026-12-07, javPc (Linux, 12 threads).
- **Binary:** `target/release/compressor`, built 2026-10-27 from commit `d06d1a8`'s code, default levels (Brotli 11, gzip 12, Zstandard 19), `--threads auto`.
- **Input:** a copy of a multilingual Astro site build: 133 files, 8.3 MB on disk, of which 54 text files (2,111,951 bytes) are selected; images and fonts are not.
- **Commands:** `compressor --dir dist --no-color` on a fresh copy with an empty cache (cold), then again on a second fresh copy of the build with the cache kept (warm). Wall time with `date +%s.%N` around the call.

## Result

| | Cold run | Warm run |
| --- | --- | --- |
| Sidecars | 162 compressed and stored | 162 restored as hardlinks |
| Wall time | 1.60 s | 0.012 s |
| Brotli phase | 1,224 ms | 1 ms |

| Codec | Output bytes | Ratio |
| --- | --- | --- |
| Brotli | 361,192 | 5.85 : 1 |
| gzip | 424,098 | 4.98 : 1 |
| Zstandard | 389,230 | 5.43 : 1 |
