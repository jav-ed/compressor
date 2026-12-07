# Setup: External Reference Repos

The third-party repositories worth a shallow clone into the gitignored `/Repos/` folder when a task needs their source or docs: the C libraries behind the codecs and the bindings this tool calls. Nothing is cloned yet; run a `Clone:` line when you need it and keep this list in step.

- **brotli**: the reference Brotli library (libbrotli): encoder parameters, window size, text and generic mode.
  - URL: https://github.com/google/brotli
  - Clone: `git clone --depth 1 https://github.com/google/brotli Repos/brotli`
- **libdeflate**: the gzip implementation behind `libdeflate-sys`: levels 1 to 12 and their trade-offs.
  - URL: https://github.com/ebiggers/libdeflate
  - Clone: `git clone --depth 1 https://github.com/ebiggers/libdeflate Repos/libdeflate`
- **zstd**: the reference Zstandard library: levels, window and long mode.
  - URL: https://github.com/facebook/zstd
  - Clone: `git clone --depth 1 https://github.com/facebook/zstd Repos/zstd`
- **brotli2-rs**: the lightly maintained Rust binding this tool uses for Brotli; read it before forking or replacing it.
  - URL: https://github.com/alexcrichton/brotli2-rs
  - Clone: `git clone --depth 1 https://github.com/alexcrichton/brotli2-rs Repos/brotli2-rs`
