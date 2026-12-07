# Setup: Build and test

How to build `compressor`, link the binary the pipelines use, and run its tests. The tool needs Linux and a Rust toolchain; the C libraries are compiled by their `-sys` crates, so a C compiler must be present.

## Build

```sh
cargo build --release
./target/release/compressor --dir dist --no-color    # dist/ must hold uncompressed files
```

## Link the binary for the pipelines

Pipelines and the `web-comp-tools` skill reach the tool through a symlink on `PATH`, so every release build is live at once:

```sh
ln -sfn "$PWD/target/release/compressor" ~/.local/bin/compressor
command -v compressor
```

Every site pipeline names this link, never the checkout path, so moving the repository needs only the link changed ([internal repo paths](internal_Repo_Paths.md)).

## Automated tests

```sh
cargo test
```

Golden outputs per codec, levels, refused sidecars, discovery, cache hits and invalidation, metrics and the CLI end to end. Which file covers what: [Code map](../Architecture/code_Map.md).

## Manual tests against a real build

Five step-by-step scripts run the release binary against a real site build: Brotli only, cache hit with hardlink, all codecs, all codecs from cache, invalidation on a content change. The runbook with the pre-flight checks is [Testing guide](../../Live_Working/testing_Guide.md); the scripts sit beside it in `Live_Working/Testing_Scripts/`.
