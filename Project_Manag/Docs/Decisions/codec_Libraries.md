# Decisions: Codec libraries

**Decision.** Compress with the reference C libraries through thin Rust bindings. Use libbrotli through `brotlic`, libdeflate through `libdeflate-sys` and libzstd through `zstd-sys`.

## Why

- **Ratio and speed.** The reference libraries give the best ratios at a given speed. libdeflate produces smaller gzip files than zlib at the top levels and is much faster. A JavaScript or WebAssembly compressor in the build would be slower and gain nothing.
- **Strong defaults** (Brotli 11, gzip 12, Zstandard 19). Cache hits reuse the compressed bytes. The 54-file demo restored 162 sidecars in a median of 13 ms. [Demo run](../Research/demo_Run.md)
- **Three codecs.** Brotli is the best for browsers, Zstandard is supported by newer browsers and proxies, gzip is the fallback every client understands. The server picks per request.
- **Separate pools for compression and cache restores.** A codec creates each pool as needed. Its compression pool uses the size set by `--threads`. Its restore pool uses at most four workers and stays within the requested size.

## Pinned codec versions

- **Gzip uses libdeflate 1.27** through `libdeflate-sys` 1.27.0. The comparison with libdeflate 1.25 matched all 174 sidecars across the checked-in fixtures, synthetic inputs and a local website build.
- **Zstandard uses libzstd 1.6.0** through `zstd-sys` 2.2.0. The comparison with libzstd 1.5.7 matched all 274 sidecars across the same corpora. The new binding no longer needs bindgen in the default build.
- **Brotli uses Google's C 1.2.1 encoder** through `brotlic` 0.8.4 and its locked `brotlic-sys` 0.2.5. The CLI streams the input, flushes the encoder before finishing and publishes the completed sidecar. The binding ships its C source and Rust declarations.

We chose `brotlic` for the maintained reference encoder and a compact executable. On the 54-file website build at level 11, `brotlic` took 2.170 s and `mbrotli` took 1.368 s, using the median of five single-worker runs. Both produced the same 361,120 bytes. The stripped benchmark executables were 1.39 MB and 5.21 MB respectively. Dropbox's `brotli` took 2.319 s and produced 361,379 bytes. `mbrotli` is the faster one, but it is young and has one maintainer, and the time it saves (about 0.4 s on a fully cold build of that site) does not weigh up a new supply-chain risk in every deploy. It writes the same bytes as Google's encoder, so moving to it later needs no new cache revision. Neither choice makes the files meaningfully smaller: 72 bytes less in 357 KB.

The previous C 0.6.0 encoder produced 361,192 bytes on the same website build. The new encoder changes 42 of the 54 sidecars. The Brotli cache key now includes `brotlic-0.8.4-c-1.2.1`, so the first run rebuilds Brotli sidecars and can still restore gzip and Zstandard. The golden fixtures cover the C encoder change and a WebAssembly input in generic mode.

## Revisit when

Revisit when a candidate offers better encoding time or ratio within the release size budget, or when the tool needs a codec feature such as shared dictionaries.
