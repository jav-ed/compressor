# Descr: Limitations

The constraints a caller must accept. Most are deliberate: the tool fails loudly instead of guessing, so a pipeline never ships a half-compressed or stale build. The reasons are in [Failure policy](../Decisions/failure_Policy.md).

## Platform

- **Linux only.** The binary exits with an error on any other system. Hardlinks and the filesystem checks are written for Linux.
- **One filesystem for the output and the cache.** A cache hit is a hardlink, and a hardlink cannot cross filesystems. A cache on `/tmp`, another disk or a container volume fails with EXDEV.

## Files

- **No overwrite.** If `app.js.br` already exists in the target folder, the run fails. The build must hand over uncompressed files, and only one step may compress them.
- **Fixed default extensions.** The ten web extensions are built in; more are added per run with `--include-extension`, never by configuration file.
- **Hidden files and symlinks are skipped** without a message.
- **No runtime compression and no serving.** The tool writes files; the server serves them.

## Settings

- **An out-of-range level falls back to the default with a warning** (for example `--brotli-level 15` runs at 11). This is the one soft fallback in the tool and is listed in [open issues](../../Live_Working/open_Issues.md).

## Performance

- On a cache miss the file is read twice: once to hash it and once to compress it. This keeps the code simple and has not shown up in profiles.
