<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Project_Manag/Docs/Brand/readme-opening-dark.svg">
  <img src="Project_Manag/Docs/Brand/readme-opening-light.svg" width="100%" alt="Your HTML says most things twice. Two lines of HTML: the start of the second line points back to the same 19 bytes in the first.">
</picture>

# compressor

Makes the text files of a static website smaller once, right after the build, so your server never has to compress while a visitor waits. A command-line tool for Linux.

**[Documentation](https://compressor.javedab.com/docs)** · **[Install](#install)** · **[Every flag](Project_Manag/Docs/Usage/cli_Reference.md)**

```bash
compressor --dir dist
```

Next to every HTML, CSS, JavaScript, JSON, SVG, XML, text and WebAssembly file in `dist/` it writes a Brotli `.br`, a gzip `.gz` and a Zstandard `.zst` file. Unchanged files come back from a cache on the next run.

## Why it exists

A static site is built once and read many times, so every byte saved at build time is saved for every visitor. Servers that compress on the fly have to pick fast, weaker settings, because they compress while the visitor waits. A build step can afford Brotli at level 11.

But build tools delete `dist/` on every run, and Brotli at level 11 is slow. Compressing the whole site again for every one-line change wastes most of the pipeline's time. So the tool keeps every file it has compressed, keyed on the bytes and the settings that produced it, and links it back when the same file returns.

On a 54-file multilingual Astro build (2.1 MB of text), median of five runs on a 2022 laptop (Intel Core i5-1235U, 15 W) that was in use:

| | Cold run | Warm run |
| --- | --- | --- |
| Time | 1.65 s | 13 ms |
| Sidecars | 162 compressed | 162 restored from the cache |

These are everyday numbers, not a best case: a newer machine or a quiet server should inshallah be faster. Brotli made the text 5.85 times smaller, Zstandard 5.43 and gzip 4.98, whatever the machine. How this was measured: [demo run](Project_Manag/Docs/Research/demo_Run.md).

## Install

For Linux on x86_64 (glibc 2.35 or newer, such as Ubuntu 22.04 or Debian 12):

```bash
V=0.1.0
curl -fLO https://github.com/jav-ed/compressor/releases/download/v$V/compressor-$V-linux-x86_64.tar.gz
tar -xzf compressor-$V-linux-x86_64.tar.gz
install -Dm755 compressor-$V-linux-x86_64/compressor ~/.local/bin/compressor
compressor --version
```

If the shell does not find it, put `~/.local/bin` on your `PATH`. Checksums and other versions are on the [releases page](https://github.com/jav-ed/compressor/releases).

Or build it yourself, with a Rust toolchain and a C compiler (the codec libraries are compiled from source):

```bash
git clone https://github.com/jav-ed/compressor.git
cd compressor
cargo build --release
ln -sfn "$PWD/target/release/compressor" ~/.local/bin/compressor   # optional: put it on PATH
compressor --help
```

## Use

```bash
bun run build                      # any build that writes uncompressed files to dist/
compressor --dir dist --no-color   # .br, .gz and .zst next to every selected file
```

Then deploy `dist/` as it is. With Caddy, the server picks the best file per request:

```caddy
file_server {
	precompressed br zstd gzip
}
```

What a run does:

- **Selects** `html`, `css`, `js`, `mjs`, `cjs`, `json`, `svg`, `xml`, `txt`, `md` and `wasm` files. `--include-extension` adds any of `csv`, `tsv`, `map`, `jsonl`, `webmanifest`, `ttf`, `otf` and `so`, or the code and config files `py`, `rs`, `ts`, `tsx`, `jsx`, `kt`, `kts`, `go`, `sh`, `sql`, `toml`, `yaml` and `yml`, and stops the run on every other extension. Images, audio, video, archives and `woff2` are already compressed and would only grow, so they are not inputs. Hidden files are left alone.
- **Never overwrites.** If a sidecar it would write is already there, the run stops: the build should hand over uncompressed files, and only one step should compress them.
- **Keeps its cache** in `Cache/Super_Compressor/` beside `dist/`, on the same filesystem, because a cache hit is a hardlink. Deleting it between runs is always safe; the next run is just slower.
- **Fails loudly.** Every error says what went wrong and the run exits non-zero, so a broken step stops the deploy instead of shipping a half-compressed site.

The flags you will reach for:

| Flag | Default | What it does |
| --- | --- | --- |
| `--dir PATH` | required | The folder to compress |
| `--no-brotli`, `--no-gzip`, `--no-zstd` | all on | Turn one codec off |
| `--brotli-level`, `--gzip-level`, `--zstd-level` | 11, 12, 19 | Compression levels |
| `--threads N\|auto` | auto | Compression workers per codec. Cache restores use at most four. |
| `--cache-dir PATH` | derived | Cache folder, for a nested output such as `dist/client` |
| `--no-cache` | | Disable cache lookups and writes |
| `--force-recompress` | | Compress everything again and replace the cached copies |
| `--report PATH` | | Write a JSON list of every input and output with size and SHA-256 |
| `--no-color` | | Plain output for CI logs |

Every flag and every exit condition: [CLI reference](Project_Manag/Docs/Usage/cli_Reference.md).

> [!NOTE]
> `compressor` was built for our own pipelines and runs in the deploys of our websites every day. Commands and output can change when those pipelines need it. If it inshallah turns out useful to you, go ahead, at your own risk.

## Ask your agent

The docs in this repository are written for an agent to navigate, not to be read from top to bottom. Point your agent at the entry point and ask:

```
Read @Project_Manag/Docs/doc_Start.md and tell me: [your question]
```

For example:

```
Read @Project_Manag/Docs/doc_Start.md and tell me how to add the compressor to my CI pipeline.
Read @Project_Manag/Docs/doc_Start.md and explain how the cache decides a hit.
Read @Project_Manag/Docs/doc_Start.md and tell me why my run fails with EXDEV.
```

The agent will inshallah read only what it needs and answer directly.

## Development

```bash
cargo test                                   # golden outputs, cache, discovery, CLI
cargo clippy --all-targets -- -D warnings
cargo fmt --check                            # CI runs all three
```

The code is grouped by job in `src/` (`Cli`, `File_System`, `Codecs`, `Cache`, `Observability`); the [code map](Project_Manag/Docs/Architecture/code_Map.md) says what each module owns.

## License

Open source under the [Islamic Software License, Copyleft (ISL-C) 1.2](LICENSE). You may use, change and share it, and changed versions stay open too. It does not allow harmful uses, so it is not on the OSI's list.

Responsibility · [Inshallah](https://compressor.javedab.com/inshallah)

Created by [Zetun Web](https://zetunweb.com/en/)
