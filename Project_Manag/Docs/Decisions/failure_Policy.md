# Decisions: Failure policy

**Decision:** the tool stops with a descriptive error whenever its output could be wrong or its environment is misconfigured, and only warns when the problem costs time but not correctness.

## Fatal, and why

- **A sidecar already exists.** A cache hit's hardlink and a fresh sidecar's no-replace rename both preserve the existing file. This also covers a destination created by a second run during compression.
- **A hardlink fails** (EXDEV or any other error). Copying uses more disk and is an explicit opt-in (`--allow-copy-fallback`). A copy failure stops the run and reports the paths.
- **An encoder, write, sync or publication fails.** The tool reports the destination and removes the unfinished temporary file. With `--report`, an input change detected while the run reads it is also fatal.
- **The cache index cannot be written.** The next run would trust stale data.
- **A level is out of range.** Running at a different level than asked would ship other bytes than the pipeline expects.
- **A `--threads` value is invalid.** Running with another pool than asked would hide a broken configuration; the run stops with status 2 and names the value and what it accepts.

## Warning only, and why

- **Corrupt or unreadable `index.json`:** the cache is an optimization, so the run treats it as empty, compresses everything and writes a fresh index.
- **A missing cache artifact:** a cache miss; it is compressed again and stored.
