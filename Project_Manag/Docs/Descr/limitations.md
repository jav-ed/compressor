# Descr: Limitations

The constraints a caller must accept. Most are deliberate: the tool fails loudly instead of guessing, so a pipeline never ships a half-compressed or stale build. The reasons are in [Failure policy](../Decisions/failure_Policy.md).

## Platform

- **Linux only.** The output filesystem must support rename without replacement for fresh sidecars.
- **One filesystem for the output and the cache by default.** A cache hit is a hardlink. Across filesystems, use the explicit `--allow-copy-fallback` option. Its destination filesystem must support rename without replacement.

## Files

- **No overwrite.** If `app.js.br` already exists in the target folder, the run fails and preserves it. A later failure can leave completed sidecars from earlier files in place. Start a retry with a fresh build output.
- **Fixed default extensions.** The ten web extensions are built in; more are added per run with `--include-extension`, never by configuration file.
- **Hidden files and symlinks are skipped** without a message.
- **No runtime compression and no serving.** The tool writes files; the server serves them.

## Settings

- **Levels and threads are checked.** An out-of-range level or an invalid `--threads` value stops the run with status 2. Threads must be a whole number from 1 up or `auto`.

## Performance

- On a cache miss the file is read twice: once to hash it and once to compress it. This keeps the code simple and has not shown up in profiles.
