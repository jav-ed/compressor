# Architecture: Pipeline workflow

Where `compressor` sits when one of the owner's static sites goes from a push to production, and what each side of the step may rely on. The pipeline itself (Forgejo, Woodpecker, its steps and their `env.env`, the release layout, rollback) is owned by the `ci-cd` skill and the CI_CD runtime; this page holds only the compressor's part of it.

## The flow

```
push -> build -> (social cards, search index) -> compress -> deploy -> activate -> serve
```

1. **Build** on the build server writes a fresh, uncompressed `dist/`. Nothing of the previous build survives.
2. **Everything else that adds files** to the build runs before compression, so files with a default web extension or an extension added with `--include-extension` can get their sidecars. [File selection](../Descr/compressor_Overview.md#which-files-it-picks)
3. **Compress:** the pipeline's compress step calls the release binary with `--dir` (and `--cache-dir` for `dist/client`) and `--no-color`. Unchanged files come back from the cache.
4. **Deploy** copies the finished folder, originals and sidecars, to a new release folder on the host. Hardlinks become normal files there.
5. **Activate** switches the `current` link to the new release, so a rollback is one more switch.
6. **Serve:** Caddy picks `.br`, `.zst` or `.gz` per request and falls back to the original. It never compresses and never changes a file.

## What each side relies on

- **The compressor relies on** an uncompressed build that it alone compresses, and a cache folder that survives between builds on the same filesystem.
- **The pipeline relies on** a non-zero exit for every invariant violation, so a broken step stops the deploy instead of shipping a half-compressed release.
- **The server relies on** finished, immutable files. Build-time work happens once, on the build server.

The same principles, stated once: build-time work happens once; the server only serves; releases are immutable; caches are optimizations; an invariant violation fails fast. Why the tool fails instead of repairing: [Failure policy](../Decisions/failure_Policy.md).
