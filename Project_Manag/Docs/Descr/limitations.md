# Descr: Limitations

The constraints a caller must accept. A failed compression step reports an error and exits non-zero. The pipeline can use that status to stop before deploying. [Failure policy](../Decisions/failure_Policy.md)

## Platform

- **Linux only.** The output filesystem must support rename without replacement for fresh sidecars.
- **One filesystem for the output and the cache by default.** A cache hit is a hardlink. Across filesystems, use the explicit `--allow-copy-fallback` option. Its destination filesystem must support rename without replacement.

## Files

- **No overwrite.** If `app.js.br` already exists in the target folder, the run fails and preserves it. A later failure can leave completed sidecars from earlier files in place. Start a retry with a fresh build output.
- **Fixed extensions.** The eleven web extensions are built in, and `--include-extension` picks from a fixed allow-list of twenty-one more (`csv`, `tsv`, `map`, `jsonl`, `webmanifest`, `ttf`, `otf`, `so`, and the code and config files `py`, `rs`, `ts`, `tsx`, `jsx`, `kt`, `kts`, `go`, `sh`, `sql`, `toml`, `yaml`, `yml`). Another format needs a code change once its files are measured to shrink; there is no configuration file.
- **Hidden files and symlinks are skipped** without a message.
- **No runtime compression and no serving.** The tool writes files; the server serves them.

## Settings

- **Levels and threads are checked.** An out-of-range level or an invalid `--threads` value stops the run with status 2. Threads must be a whole number from 1 up or `auto`.

## Performance

- Each enabled codec reads each input to compute a cache key, even with `--no-cache`. It reads the input again when compressing it. With `--report`, the tool also reads each input before and after compression and reads each finished sidecar to record its digest.
