# Usage: Pipeline integration

How a build pipeline calls `compressor`. The model is simple: the build tool writes files, `compressor` adds the sidecars, the deploy copies the finished folder, and the server only serves. Where this step sits in the whole push-to-production flow of a site: [Pipeline workflow](../Architecture/pipeline_Workflow.md).

## The three steps

```sh
bun run build                                   # 1. build: writes a fresh, uncompressed dist/
compressor --dir dist --no-color                # 2. compress: sidecars next to files selected by extension
rsync -a --delete dist/ host:/srv/site/releases/<id>/   # 3. deploy the prepared folder
```

The compressor selects files by the eleven default web extensions plus any `--include-extension` additions. [File selection](../Descr/compressor_Overview.md#which-files-it-picks)

Each build recreates `dist/`. Keep the cache between runs and out of git.

## Folder layout

```
<project_root>/
├── dist/                    # build output, recreated every build
└── Cache/
    └── Super_Compressor/    # the compressor's cache, persistent, gitignored
```

The default cache is derived from `--dir`: `<parent of --dir>/Cache/Super_Compressor/`. Both folders must be on the same filesystem, because a cache hit is a hardlink.

## Nested output

A build that writes its client files to `dist/client` (TanStack Start, Fumadocs) would get its derived cache inside `dist/`, which the next build deletes. Name the cache explicitly:

```sh
compressor --dir dist/client --cache-dir Cache/Super_Compressor --no-color
```

## Rules a pipeline keeps

- Compress in its own step, after every file of the build exists (social cards and search indexes included), and before the deploy.
- Use one compression step per build. A run fails if a sidecar it would write already exists.
- No runtime compression on the server: Caddy serves the sidecars (`precompressed br zstd gzip`).
- You can delete the cache between runs. The next run builds it again.
- An EXDEV error is a misconfigured environment. Fix the mount; do not add `--allow-copy-fallback` to make it pass.

## Useful variants

```sh
compressor --dir dist --no-cache            # debugging: no cache at all
compressor --dir dist --force-recompress    # recompress and replace cached artifacts
```

Every flag: [CLI reference](cli_Reference.md). Failures: [Troubleshooting](troubleshooting.md).
