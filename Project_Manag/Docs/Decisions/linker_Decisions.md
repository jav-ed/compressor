# linker_Decisions

Why `compressor` is built the way it is: the choices that are costly to reverse and that a reader might otherwise "fix". Each page states the decision, the reason and what would make it worth revisiting. What the tool does today is in Descr and Architecture.

## Docs

- [Codec libraries](codec_Libraries.md): the native C libraries (libbrotli through `brotlic`, libdeflate, libzstd), default levels, pool sizes and the Brotli encoder choice.
- [Failure policy](failure_Policy.md): the errors that stop a run, including an invalid `--threads` value, why a corrupt cache index only warns, and why copy fallback is opt-in.
- [Source folder structure](src_Folder_Structure.md): why the source is grouped into five capitalised folders wired with `#[path]` instead of lowercase Rust modules (decided and done 2025-12-13), and what the move kept stable.
