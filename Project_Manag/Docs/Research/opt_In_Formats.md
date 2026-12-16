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

For comparison, an `ogg` or `opus` file (already compressed) came out larger under every codec: 4,000 bytes became 4,004 (`.br`), 4,023 (`.gz`) and 4,010 (`.zst`). That run, with the binary before this change, is why the list is an allow-list.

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

## Measuring a new format

Put a few real files of the format in an empty folder, add the extension to `opt_In_Formats` in a local build, and run it with `--include-extension <ext> --no-cache`. Compare each sidecar with its original. If any codec makes a typical file larger, the format stays off the list. A font for the web is better shipped as `woff2` by the build than compressed here.
