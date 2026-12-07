# Decisions: Failure policy

**Decision:** the tool stops with a descriptive error whenever its output could be wrong or its environment is misconfigured, and only warns when the problem costs time but not correctness.

## Fatal, and why

- **A sidecar already exists.** Either the build already compressed, or the step ran twice. Overwriting would hide the real problem and could mix outputs of two runs.
- **A hardlink fails** (EXDEV or any other error). It means the cache and the output are not where the setup says. Copying instead would work silently, slowly, and with twice the disk use, so the copy is an explicit opt-in (`--allow-copy-fallback`), never a default.
- **A compression fails,** or with `--report` an input changed while it was read. A release with missing or stale sidecars must not deploy.
- **The cache index cannot be written.** The next run would trust stale data.

## Warning only, and why

- **Corrupt or unreadable `index.json`:** the cache is an optimization, so the run treats it as empty, compresses everything and writes a fresh index.
- **A missing cache artifact:** a cache miss; it is compressed again and stored.

## The soft fallback still left

An out-of-range level (`--brotli-level 15`) prints a warning and runs at the default. This predates the house rule of hard errors and is tracked in [open issues](../../Live_Working/open_Issues.md).
