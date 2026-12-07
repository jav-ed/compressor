# Decisions: Codec libraries

**Decision:** compress with the reference C libraries through thin Rust bindings: libbrotli (`brotli2`), libdeflate (`libdeflate-sys`) and libzstd (`zstd-sys`), each at its strongest practical level by default.

## Why

- **Ratio and speed.** The reference libraries give the best ratios at a given speed. libdeflate produces smaller gzip files than zlib at the top levels and is much faster. A JavaScript or WebAssembly compressor in the build would be slower and gain nothing.
- **Strong defaults** (Brotli 11, gzip 12, Zstandard 19). The work is done once per file and per change, the cache makes repeats free, and every visitor downloads the result. Spending build time for smaller files pays off.
- **Three codecs.** Brotli is the best for browsers, Zstandard is supported by newer browsers and proxies, gzip is the fallback every client understands. The server picks per request.
- **One Rayon pool per codec,** sized by `--threads`, so a run never takes more cores than it was given on a shared build server.

## Watch item

`brotli2` is lightly maintained, but it wraps libbrotli, which is. If it falls behind a security fix or a toolchain change, fork it or move to another libbrotli binding; the output must stay byte-identical to the golden files.

## Revisit when

A pure-Rust implementation matches the reference library byte for byte at the same speed, or a codec gains a mode (shared dictionaries) the bindings cannot reach.
