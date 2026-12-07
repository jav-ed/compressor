# Usage: Pipeline integration

How a build pipeline calls `compressor`. The model is simple: the build tool writes files, `compressor` adds the sidecars, the deploy copies the finished folder, and the server only serves. Where this step sits in the whole push-to-production flow of a site: [Pipeline workflow](../Architecture/pipeline_Workflow.md).

## The three steps

```sh
bun run build                                   # 1. build: writes a fresh, uncompressed dist/
compressor --dir dist --no-color                # 2. compress: sidecars next to every text file
rsync -a --delete dist/ host:/srv/site/releases/<id>/   # 3. deploy the prepared folder
```

`dist/` is thrown away by every build. The cache is not: keep it between runs and out of git.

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
- One compress step per build. A second run on the same `dist/` fails on the first existing sidecar, by design.
- No runtime compression on the server: Caddy serves the sidecars (`precompressed br zstd gzip`).
- The cache may be deleted at any time; the next run is slower, never wrong.
- An EXDEV error is a misconfigured environment. Fix the mount; do not add `--allow-copy-fallback` to make it pass.

## Useful variants

```sh
compressor --dir dist --no-cache            # debugging: no cache at all
compressor --dir dist --force-recompress    # cold run that still refreshes the cache
```

Every flag: [CLI reference](cli_Reference.md). Failures: [Troubleshooting](troubleshooting.md).
