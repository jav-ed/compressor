# Usage: Troubleshooting

The runbook for the failures seen in practice. Each entry says what the message means, what usually causes it and what to do. The tool fails on purpose in the first two cases; the last two only warn.

## Hardlink restore or store failed (EXDEV)

**Meaning:** the cache and `--dir` are on different filesystems, so a hardlink between them is impossible.

**Usual causes:** the cache on another disk or volume; the build on a container overlay and the cache on a host mount (or the reverse); a `--cache-dir` under `/tmp`.

**Fix:** put both on the same filesystem, for example `<project_root>/dist/` and `<project_root>/Cache/Super_Compressor/`. `df -T dist Cache/Super_Compressor` shows whether the mounts match. `--allow-copy-fallback` exists for an environment that cannot meet the rule; it is never the fix for a misconfiguration.

## Destination sidecar already exists

**Meaning:** a sidecar the tool would write, such as `app.js.br`, is already in `--dir`. The tool preserves the sidecar and stops.

**Usual causes:** the compressor ran twice on the same `dist/` without a fresh build; another tool or plugin wrote sidecars first; the build itself emits compressed files.

**Fix:** keep the order build, compress, deploy with one compress step, and make the build write uncompressed files only.

## Cache index corrupt (warning)

**Meaning:** `Cache/Super_Compressor/index.json` cannot be read or parsed.

**What happens:** the tool warns and treats the cache as empty. After compression, it saves a new index atomically. A save failure stops the run.

**Fix:** usually nothing. If it repeats, look for two runs writing the same cache at once, or for filesystem errors.

## Cache artifact missing (warning)

**Meaning:** the index names an artifact that is no longer on disk.

**What happens:** it counts as a cache miss; the file is compressed again and the cache is healed.

**Fix:** no action is needed. You can remove cache files between runs.
