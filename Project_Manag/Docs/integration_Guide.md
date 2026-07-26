# Integration Guide — Using `compressor` in a Pipeline

This document is for developers and CI maintainers integrating the `compressor` CLI into a build pipeline.

Core mental model:
- Build tools generate static assets
- `compressor` optimizes those artifacts
- Deploy copies the fully prepared output
- Production servers only serve files (no runtime compression)

---

## Canonical pipeline (Linux build server)

Example for an Astro project:
```sh
# 1) Build
bun astro build

# 2) Compress (Task 13 cache enabled by default)
./target/release/compressor --dir dist

# 3) Deploy (example)
rsync -a --delete dist/ user@host:/var/www/site/releases/<release_id>/
```

Notes:
- `dist/` is expected to be ephemeral (wiped every build).
- `Cache/Super_Compressor/` is expected to be persistent and gitignored.

---

## Recommended layout inside a project repo

```
<Project_Root>/
├─ dist/                     # build output (ephemeral)
└─ Cache/
   └─ Super_Compressor/      # compression cache (persistent, gitignored)
```

Why this matters:
- `compressor` restores sidecars via hardlinks on cache hits.
- Hardlinks require `dist/` and `Cache/Super_Compressor/` to be on the same filesystem.

---

## Most important operational rules

- Run `compressor` as a separate pipeline step after the build step completes.
- Do not run runtime compression on the production server (Caddy should serve sidecars).
- Treat cache as an optimization:
  - safe to delete at any time (worst case = cold rebuild)
  - corruption does not break correctness
- Do not ignore hardlink failures:
  - EXDEV means misconfiguration (different mount / filesystem)
  - fix the environment; do not silently fall back unless explicitly intended

---

## Common flags

Typical build:
```sh
./target/release/compressor --dir dist --threads auto --no-color
```

Disable cache (debugging only):
```sh
./target/release/compressor --dir dist --no-cache
```

Force cold rebuild while keeping cache enabled:
```sh
./target/release/compressor --dir dist --force-recompress
```

Nested client output with an explicit repository cache:
```sh
./target/release/compressor --dir dist/client --cache-dir Cache/Super_Compressor
```

---

## Troubleshooting

For a longer runbook, see `Project_Manag/Docs/troubleshooting.md`.

### Hardlink failure (EXDEV)

Symptom:
- error mentions EXDEV / cross-filesystem hardlink

Fix:
- ensure `dist/` and `Cache/Super_Compressor/` are on the same mount
- ensure you are not putting cache on `/tmp`, a docker volume, or a separate disk

### Destination sidecar already exists

Symptom:
- tool fails because `file.ext.br` (or `.gz`/`.zst`) already exists

Fix:
- ensure your build step outputs *uncompressed* assets only
- ensure no previous compression step writes into `dist/` before `compressor` runs
