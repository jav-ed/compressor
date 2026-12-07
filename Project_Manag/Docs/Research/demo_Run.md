# Research: Demo run on a real site build

The numbers the README quotes, with how they were made, so anyone can check or repeat them. It is one run on one machine, not a benchmark; the measurements across settings and sites belong to the sibling `Web_Compression_Study`.

## Setup

- **Date and machine:** 2026-12-07, javPc: an Acer Aspire A515-57G laptop with an Intel Core i5-1235U (2022, 15 W, 2 performance and 8 efficiency cores, 12 threads), 32 GB RAM, NVMe disk, Manjaro Linux 6.1. The desktop was in use during every run, so these are a floor, not a best case: a newer or idle machine, or a server, should be faster.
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
| Brotli | 361,120 | 5.85 : 1 |
| gzip | 424,098 | 4.98 : 1 |
| Zstandard | 389,230 | 5.43 : 1 |

## The Brotli encoder change

The byte counts on this page are from commit `b47a7ba`, which encodes Brotli with Google's C 1.2.1 through `brotlic` (run on the same input at 19:05, five cold and five warm runs, cache hash and inode from the last warm run). Brotli wrote 361,120 bytes instead of 361,192, three of the four files below changed by a few bytes, and gzip and Zstandard are byte for byte the same. The times above and below were measured with the earlier encoder. Alternating both binaries ten times each on the same input under the same load (one-minute load 2.5 to 3.0) gave cold medians of 2.37 s for the old encoder and 2.33 s for the new one, and warm runs between 13 and 30 ms for both: the encoder change does not move the times, the load does.

## Single files of the cold run

Byte sizes of the original and its three sidecars, read with `stat -c%s` from the compressed copy. The CSS bundle name is shortened from `_index_.DeH-MsKO.css`.

| File | Original | `.br` | `.gz` | `.zst` |
| --- | --- | --- | --- | --- |
| `index.html` | 80,220 | 8,430 | 10,062 | 9,445 |
| `de/index.html` | 80,284 | 8,564 | 10,147 | 9,551 |
| `_astro/_index_.css` | 168,765 | 23,429 | 27,034 | 25,305 |
| `sitemap-0.xml` | 8,326 | 345 | 473 | 423 |

The public docs site (`Compressor_Docs`) shows this table and the result above on its landing page; a new measurement updates both.

## Five runs, desktop in use

Repeated the same day at 16:45 with the release binary of commit `3363f60` (identical output bytes), five cold and five warm runs, nothing else heavy running. The docs site shows the medians: **1.65 s cold, 13 ms warm**.

| Run | Load | Cold | Warm | Brotli phase |
| --- | --- | --- | --- | --- |
| 1 | 1.55 | 1.66 s | 12 ms | 1,259 ms |
| 2 | 1.67 | 1.64 s | 13 ms | 1,244 ms |
| 3 | 1.67 | 1.63 s | 13 ms | 1,249 ms |
| 4 | 1.67 | 1.65 s | 13 ms | 1,257 ms |
| 5 | 2.10 | 1.65 s | 16 ms | 1,257 ms |

## The same run under load

Repeated the same day with the release binary of commit `e60d0d4` (identical output bytes), five times each, while two Codex workers ran on the same machine. Load average (1 minute) before each run, wall time, and the Brotli phase of the cold run:

| Run | Load | Cold | Warm | Brotli phase |
| --- | --- | --- | --- | --- |
| 1 | 2.77 | 2.86 s | 25 ms | 1,978 ms |
| 2 | 3.51 | 2.91 s | 17 ms | 2,252 ms |
| 3 | 3.51 | 2.31 s | 21 ms | 1,753 ms |
| 4 | 3.39 | 2.94 s | 26 ms | 1,947 ms |
| 5 | 3.39 | 3.63 s | 27 ms | 2,660 ms |

The busy warm runs had a median of 25 ms. A warm run reads and hashes the inputs, creates the hardlinks and saves the cache index.

## One sidecar, two names

After the warm run, `stat -c '%h %i %s'` on `dist/index.html.br` gives 2 links, inode 7506879, 8,430 bytes, and `find Cache -inum 7506879` finds `Cache/Super_Compressor/artifacts/brotli/a821d4c15c7e8ece810e5521c9089ff3c5229670fdfb999096dfe2b4e5a68705.br`: the restored sidecar and the cached artifact are one file. The docs site draws this beside the timings.
