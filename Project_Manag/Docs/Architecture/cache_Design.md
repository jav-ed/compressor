# Architecture: Cache design

Build tools delete `dist/` on every run, and Brotli at level 11 is the slowest step of a deploy. The cache keeps every sidecar the tool has made, keyed on what produced it, and puts it back as a hardlink when the same file comes again. It is an optimization only: deleting it costs time, never correctness.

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

`cache_Hash.rs` hashes with BLAKE3: a schema version (`v1`), the codec name, the codec's settings (level; for Brotli also the window and text or generic mode) and the file's bytes, with separator bytes between them. Any change to content, level or mode gives a new hash; raising the schema version invalidates every entry at once.

## A run, per codec

1. Hash every input.
2. **Hit:** the index has this relative path with this hash, and the artifact file exists. The artifact is hardlinked to `file.ext.br` in `--dir`.
3. **Miss:** compress into a temporary file in `--dir`, finish and sync it, then publish the sidecar with a no-replace rename. Hardlink the completed sidecar into `artifacts/` and record its hash in the index.
4. **Copy fallback:** copy into a temporary file in the destination directory, sync it and publish it with the same no-replace rename.
5. An existing output sidecar is an error on every path. A cache store keeps an existing artifact at the same content-addressed key.

`--force-recompress` treats every file as a miss. `--no-cache` skips the cache entirely. A codec that is switched off leaves its part of the cache untouched.

## The index

- `index.json` maps a path relative to `--dir` to one hash per codec. Its keys are written in sorted order so diffs stay readable; the order carries no meaning.
- It is written once at the end of a run, to a temporary file that is then renamed, so a crash never leaves half an index. Its timestamp changes on every run.
- An unreadable or corrupt index is a warning: the cache counts as empty, the run is cold, and a fresh index replaces it. A missing artifact is a cache miss that heals itself.

## What the cache is not

Not a source of truth, not deployed, not shared between projects, not in git. Hardlinks do not survive the deploy copy, which is expected: the server receives normal files.
