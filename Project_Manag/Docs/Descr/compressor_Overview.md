# Descr: What the compressor does

`compressor` turns a folder of built files into a folder a static server can serve precompressed. It is a command-line tool with no server, no daemon and no framework plugin: a pipeline calls it once, after the build and before the deploy.

## What it writes

For every selected file it writes up to three sidecars next to the original, one per codec:

| Codec | Sidecar | Library | Default level |
| --- | --- | --- | --- |
| Brotli | `app.js.br` | libbrotli (through the `brotlic` crate) | 11 (of 0 to 11) |
| gzip | `app.js.gz` | libdeflate (through `libdeflate-sys`) | 12 (of 1 to 12) |
| Zstandard | `app.js.zst` | libzstd (through `zstd-sys`) | 19 (of 1 to 22) |

The original stays untouched. A server that supports precompressed files (Caddy's `precompressed br zstd gzip`) then picks the best sidecar per request. Each codec can be switched off on its own. Why these three libraries: [Codec libraries](../Decisions/codec_Libraries.md).

## Which files it picks

- By default the eleven web extensions: `html`, `css`, `js`, `mjs`, `cjs`, `json`, `svg`, `xml`, `txt`, `md`, `wasm` (case-insensitive). `md` covers the Markdown copies docs sites serve to agents.
- `--include-extension` adds extensions from a fixed allow-list: `csv`, `tsv`, `map`, `jsonl`, `webmanifest` and the code and config files `py`, `rs`, `ts`, `tsx`, `jsx`, `kt`, `kts`, `go`, `sh`, `sql`, `toml`, `yaml`, `yml` (text), and `ttf`, `otf`, `so` (binary). Any other value stops the run before anything is written, with an error that lists what is supported. The list says what is accepted, not what is refused, because a list of refused formats is never complete.
- Already-compressed formats (images, audio, video, archives, `woff`, `woff2`, `pdf`) are not inputs. Brotli, gzip and Zstandard only make them larger, and a sidecar beside a media file could be served with `Content-Encoding` and break the byte-range requests a player uses to seek.
- Each allowed extension was measured on real files before it joined the list, and a new one joins the same way (`src/File_System/input_Formats.rs`). [Opt-in formats measured](../Research/opt_In_Formats.md)
- Never: hidden files (name starting with a dot), symlinks, and the sidecars themselves.
- Brotli uses text mode for the default extensions apart from `wasm`, and for the text opt-ins (`csv`, `tsv`, `map`, `jsonl`, `webmanifest`). It uses generic mode for `wasm`, `ttf`, `otf` and `so`.

## Two kinds of input

1. **A website build.** The common case: `dist/` of an Astro or Fumadocs site, compressed in the pipeline step between build and deploy. [Pipeline integration](../Usage/pipeline_Integration.md).
2. **A native or data pack.** A reviewed staging folder of an app (shared libraries, JSONL data), compressed with Brotli only and described by a JSON report that lists every input and output with its size and SHA-256. [Native packs](../Usage/native_Packs.md).

## The cache in one paragraph

The tool keeps a cache beside the build (`Cache/Super_Compressor/`), keyed on the file's content and the codec settings. An unchanged file gets its sidecar back as a hardlink. The 54-file demo restored 162 sidecars in a median of 13 ms. You can delete the cache between runs. The next run builds it again. [Demo run](../Research/demo_Run.md) · [Cache design](../Architecture/cache_Design.md)

## Who uses it

- The deploy pipelines of the owner's static sites call the release binary (the CI runtime and the sites are listed in [internal repo paths](../Setup/internal_Repo_Paths.md)).
- The Quran app packs its native and data files with it and checks the JSON report.
- The web compression study measures it on a real site.
