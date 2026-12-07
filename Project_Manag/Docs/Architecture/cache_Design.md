# Architecture: Cache design

Build tools delete `dist/` on every run, and Brotli at level 11 is the slowest step of a deploy. The cache stores sidecars by content and codec settings and restores them as hardlinks. You can delete the cache between runs. The next run builds it again.

## Where it lives

- Default: derived from `--dir`, not from the working directory: `<parent of --dir>/Cache/Super_Compressor/`. For `--dir dist` that is `Cache/Super_Compressor/` beside `dist/`.
- `--cache-dir <PATH>` replaces it, for nested outputs such as `dist/client`. A cache inside the compressed folder is refused: the next build would delete it, and it could be shipped.
- The cache and `--dir` must be on one filesystem for hardlinks. `--allow-copy-fallback` opts into copying when a hardlink fails.

```
Cache/Super_Compressor/
├── index.json                 # relative path -> codec -> hash
└── artifacts/
    ├── brotli/<hash>.br
    ├── gzip/<hash>.gz
    └── zstd/<hash>.zst
```

## The key

`cache_Hash.rs` hashes the schema version (`v1`), codec name, codec settings and input bytes with BLAKE3. Brotli includes its window, text or generic mode, and an encoder revision. The revision `brotlic-0.8.4-c-1.2.1` makes cached Brotli sidecars from the previous encoder miss. Gzip and Zstandard keep their existing cache keys. Bumping the schema version invalidates every codec's cache.

## A run, per codec

1. Hash every input.
2. **Hit:** the index has this relative path with this hash, and the artifact file exists. The artifact is hardlinked to `file.ext.br` in `--dir`.
3. **Miss:** compress into a temporary file in `--dir`, finish and sync it, then publish the sidecar with a no-replace rename. Hardlink the completed sidecar into `artifacts/` and record its hash in the index.
4. **Copy fallback:** copy into a temporary file in the destination directory, sync it and publish it. The rename replaces the destination only for a forced cache store.
5. An existing output sidecar is an error on every path. An ordinary cache store keeps an existing artifact at the same content-addressed key.

`--force-recompress` treats every selected file as a miss. With caching enabled, it stages a hardlink to the fresh sidecar next to the cached artifact and atomically renames it over the cache entry. Earlier build hardlinks keep their original inode and bytes. `--no-cache` disables cache lookups and writes. A codec that is switched off leaves its part of the cache untouched.

## The index

- `index.json` maps a path relative to `--dir` to one hash per codec. Its keys are written in sorted order so diffs stay readable; the order carries no meaning.
- A run with caching enabled saves it once after compression and before report publication. It writes a temporary file and renames it over the index. A write or rename failure stops the run.
- An unreadable or corrupt index triggers a warning. The run treats it as an empty cache and writes a fresh index when it reaches the save step. A missing artifact is a cache miss that heals itself.

## What the cache is not

The cache is disposable build data. Different build roots can use the same explicit cache in successive runs. A hit requires the same relative path and hash, so a rename can miss even if the artifact is present. Keep the cache out of git and deploy only the build folder. The deploy copy gives the server normal files.
