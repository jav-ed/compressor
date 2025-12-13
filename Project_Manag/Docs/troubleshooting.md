# Troubleshooting — `compressor`

This document is a practical runbook for common pipeline failures.

---

## Hardlink restore/store failed (EXDEV)

Meaning:
- Cache and `--dir` are on different filesystems/mounts, so hardlinks cannot work.

Typical causes:
- cache placed on a different disk/volume
- build output on a container overlay FS, cache on a host mount (or vice versa)
- cache path configured to `/tmp` or another mount

Fix:
- ensure both paths are on the same filesystem:
  - `<project_root>/dist/`
  - `<project_root>/Cache/Super_Compressor/`

Notes:
- `--allow-copy-fallback` exists but is an explicit escape hatch; do not enable it silently.

---

## Destination sidecar already exists

Meaning:
- A sidecar like `file.ext.br` already exists in `--dir`.
- This is an invariant violation and the tool fails intentionally (no silent overwrite).

Typical causes:
- compressor ran twice on the same `dist/` without a clean build
- another tool/plugin generated sidecars before this tool ran
- build step outputs compressed artifacts (should not)

Fix:
- ensure the build output is uncompressed
- ensure only one compression step writes into `dist/`
- ensure the pipeline ordering is: build → compress → deploy

---

## Cache index corruption warning

Meaning:
- `Cache/Super_Compressor/index.json` is unreadable/corrupt.

Behavior:
- Warns loudly.
- Treats cache as empty for this run (cold rebuild).
- Rewrites index at the end (atomic write).

Fix:
- Usually none required.
- If it repeats, check for:
  - concurrent writers (pipeline should run compressor once per build)
  - filesystem issues

---

## Missing cache artifact referenced by index

Meaning:
- Index says a hash exists, but the artifact file is missing.

Behavior:
- Treated as cache miss.
- Recompresses and heals cache.

Fix:
- Usually none required (cache is an optimization).

