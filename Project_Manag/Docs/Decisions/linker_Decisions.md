# linker_Decisions

Why `compressor` is built the way it is: the choices that are costly to reverse and that a reader might otherwise "fix". Each page states the decision, the reason and what would make it worth revisiting. What the tool does today is in Descr and Architecture.

## Docs

- [Codec libraries](codec_Libraries.md): why the native C libraries (libbrotli through `brotli2`, libdeflate, libzstd) and not pure Rust or JavaScript, why these default levels, why one Rayon pool per codec, and the watch item on the lightly maintained `brotli2` crate.
- [Failure policy](failure_Policy.md): why an existing sidecar, a failed hardlink and a failed compression stop the run, why a corrupt cache only warns, why copy fallback is opt-in, and the one soft fallback still left (an invalid `--threads` value).
- [Source folder structure](src_Folder_Structure.md): why the source is grouped into five capitalised folders wired with `#[path]` instead of lowercase Rust modules (decided and done 2025-12-13), and what the move kept stable.
