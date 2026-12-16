# Research: Opt-in formats measured

Why each extension on the `--include-extension` allow-list is there, and how a Brotli sidecar of a font compares with WOFF2: one real file per format, compressed with all three codecs at the default levels. A format joins the list only when its files shrink like these. The list itself is in `src/File_System/input_Formats.rs`.

## Result (2026-12-16, javPc)

Sidecar size as a share of the original. Release build of the allow-list change, `--no-cache`, default levels (Brotli 11, gzip 12, Zstandard 19).

| Format | File | Original bytes | `.br` | `.gz` | `.zst` |
| --- | --- | ---: | ---: | ---: | ---: |
| `ttf` | NotoSerif-Light.ttf | 721,944 | 38% | 47% | 40% |
| `otf` | FreeSerif.otf (GNU FreeFont) | 2,047,320 | 49% | 59% | 52% |
| `so` | libsqlite3.so | 1,673,352 | 46% | 51% | 47% |
| `map` | an Astro build's `.js.map` | 24,261 | 28% | 32% | 32% |
| `jsonl` | a Codex worker log | 723,086 | 11% | 21% | 12% |
| `webmanifest` | daisyUI docs `manifest.webmanifest` | 302 | 44% | 48% | 46% |
| `csv` | IMDb top 1000 sample data | 206,906 | 36% | 42% | 40% |
| `tsv` | a file list from a review log | 305,898 | 4% | 6% | 5% |
| `py` | 12 files from the owner's projects, summed | 53,663 | 35% | 40% | 40% |
| `rs` | 12 files from the owner's projects, summed | 188,202 | 19% | 21% | 21% |
| `ts` | 12 files from the owner's projects, summed | 41,975 | 36% | 42% | 42% |
| `tsx` | 12 files from the owner's projects, summed | 60,510 | 30% | 35% | 35% |
| `jsx` | 12 files from the owner's projects, summed | 56,054 | 25% | 29% | 29% |
| `kt` | 12 files from the owner's projects, summed | 47,920 | 31% | 37% | 37% |
| `kts` | 5 files from the owner's projects, summed | 37,288 | 28% | 33% | 33% |
| `go` | 3 files from the owner's projects, summed | 24,111 | 31% | 34% | 34% |
| `sh` | 12 files from the owner's projects, summed | 48,038 | 29% | 33% | 33% |
| `sql` | 12 files from the owner's projects, summed | 55,502 | 20% | 23% | 23% |
| `toml` | 12 files from the owner's projects, summed | 37,903 | 41% | 45% | 46% |
| `yaml` | 10 files from the owner's projects, summed | 32,947 | 41% | 47% | 47% |
| `yml` | 2 files from the owner's projects, summed | 27,203 | 15% | 18% | 18% |

For comparison, an `ogg` or `opus` file (already compressed) came out larger under every codec: 4,000 bytes became 4,004 (`.br`), 4,023 (`.gz`) and 4,010 (`.zst`). That run, with the binary before this change, is why the list is an allow-list.

The code and config formats (`py` to `yml`, added 2026-12-16 on the owner's word) were measured on several real files each, taken from the owner's projects, with the same release build and levels; the row gives their summed size.

## Fonts: a Brotli sidecar against WOFF2 (2026-12-16, javPc)

For the web, a font can also be converted to WOFF2 by the build. That changes the file name the CSS references, so it is a build step, not a job for this tool. Measured to see whether the step is worth adding:

| Font | Original bytes | `.br` sidecar | WOFF2 |
| --- | ---: | ---: | ---: |
| NotoSerif-Light.ttf (TrueType) | 721,944 | 38% | 34% (`woff2_compress`) |
| FreeSerif.otf (CFF) | 2,047,320 | 49% | 49% (`woff2_compress`) |
| KaTeX_Main-Regular.ttf | 53,580 | 55% | 49% (KaTeX's own WOFF2) |
| KaTeX_AMS-Regular.ttf | 63,632 | 50% | 44% (KaTeX's own WOFF2) |
| KaTeX_Main-Bold.ttf | 51,336 | 56% | 49% (KaTeX's own WOFF2) |

WOFF2 wins by 4 to 6 points on TrueType outlines and gains nothing on CFF outlines. On the same day no site of the owner served a TTF or OTF to browsers: every site's own CSS loads WOFF2, KaTeX lists its TTF only as a last fallback after WOFF2, and the remaining TTFs belong to apps (Quran, games) or to server-side PDF rendering (the Intake app's invoices), which need TrueType. So no conversion step was added. A site that starts to ship a TTF for the web should convert it to WOFF2 in its build.

## Adding a format

Before measuring, check the list in `src/File_System/input_Formats.rs` (or run `compressor --dir <folder> --include-extension <ext>`: a refused extension prints the whole list). A format already there needs nothing.

1. **Measure.** Put a few real files of the format in an empty folder, add the extension to `opt_In_Formats` in a local build, and run it with `--include-extension <ext> --no-cache`. Build into a scratch folder (`CARGO_TARGET_DIR=<scratch>/target cargo build --release`): `~/.local/bin/compressor` links to this checkout's `target/release/compressor`, so a release build here is live for every site pipeline at once. If any codec makes a typical file larger, the format stays off the list. A font for the web is better shipped as `woff2` by the build than compressed here.
2. **Record the numbers** in the table above: one row per format, with the file, its size and the three shares.
3. **Add the entry** to `opt_In_Formats` in `src/File_System/input_Formats.rs` (`true` for text, which Brotli encodes in text mode) and to `opt_in_accepts_allow_listed_extensions` in `tests/test_File_Discovery.rs`. Run `cargo test --locked`, `cargo clippy` and `cargo fmt --check`.
4. **Update every copy of the list,** in the same change (counts such as "eight more" change too):
   - `src/Cli/cli_Config.rs`: the `--include-extension` help text.
   - `README.md`: the "Selects" line.
   - `Project_Manag/Docs/Usage/cli_Reference.md`: the `--include-extension` entry.
   - `Project_Manag/Docs/Descr/compressor_Overview.md`: "Which files it picks", split into text and binary.
   - `Project_Manag/Docs/Descr/limitations.md`: "Fixed extensions".
   - The docs site repository (`Compressor_Docs`, beside this one): `src/content/docs/docs/cli.mdx` (the `--help` block, copied from the new build, and the `--include-extension` section), `errors.mdx` (the "is not a supported input" message, pasted from the new build's real output) and `limits.mdx` ("Fixed extensions").
5. **Commit, then release-build in the checkout,** so the pipelines get the committed code. g12 gets it only when the user asks: `just g12-install` ([The binary on g12](../Setup/g12_Binary.md)).
