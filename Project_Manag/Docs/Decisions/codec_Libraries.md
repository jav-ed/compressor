# Decisions: Codec libraries

**Decision:** compress with the reference C libraries through thin Rust bindings: libbrotli (`brotli2`), libdeflate (`libdeflate-sys`) and libzstd (`zstd-sys`), each at its strongest practical level by default.

## Why

- **Ratio and speed.** The reference libraries give the best ratios at a given speed. libdeflate produces smaller gzip files than zlib at the top levels and is much faster. A JavaScript or WebAssembly compressor in the build would be slower and gain nothing.
- **Strong defaults** (Brotli 11, gzip 12, Zstandard 19). Cache hits reuse the compressed bytes. The 54-file demo restored 162 sidecars in a median of 13 ms. [Demo run](../Research/demo_Run.md)
- **Three codecs.** Brotli is the best for browsers, Zstandard is supported by newer browsers and proxies, gzip is the fallback every client understands. The server picks per request.
- **Separate pools for compression and cache restores.** A codec creates each pool as needed. Its compression pool uses the size set by `--threads`. Its restore pool uses at most four workers and stays within the requested size.

## Pinned codec versions

- **Gzip uses libdeflate 1.27** through `libdeflate-sys` 1.27.0. The comparison with libdeflate 1.25 matched all 174 sidecars across the checked-in fixtures, synthetic inputs and a local website build.
- **Zstandard uses libzstd 1.6.0** through `zstd-sys` 2.2.0. The comparison with libzstd 1.5.7 matched all 274 sidecars across the same corpora. The new binding no longer needs bindgen in the default build.
- **Brotli stays on the C 0.6.0 encoder** bundled by `brotli-sys` 0.3.2 and used through `brotli2` 0.3.2. The CLI only encodes. The remaining RustSec advisory concerns the decoder. [RUSTSEC-2021-0131](https://rustsec.org/advisories/RUSTSEC-2021-0131.html)

The C Brotli 1.2.1 trial kept the same wrapper and settings. The checked-in golden matched, but 71 of 174 sidecars changed, including 42 of 54 from the website build at level 11. Moving to a newer encoder needs wider golden coverage and a cache-key revision so existing caches cannot restore sidecars from the previous encoder. The new encoder brings no size gain worth that: on the 42 changed website sidecars, 17 got smaller and 17 bigger, 72 bytes less in total out of 357 KB (0.02 %). The reason to move one day is upkeep, not size: `brotli2` and `brotli-sys` have had no release since 2017.

## Revisit when

A pure-Rust implementation matches the reference library byte for byte at the same speed, or a codec gains a mode (shared dictionaries) the bindings cannot reach.
