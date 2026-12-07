# Live Working: Open issues

What is known to be wrong or unfinished in `compressor`. An item leaves this list when it is fixed or decided; a decision goes to `Docs/Decisions/`.

## Code

- **An invalid `--threads` value runs with one thread** (`src/Cli/thread_Config.rs`): `--threads 0` or `--threads many` should stop with a message, like the levels do since 2026-12-07.
- **`cargo fmt` would change 17 files.** CI checks clippy and tests but not formatting; one formatting commit, then add `cargo fmt --check` to `.github/workflows/ci.yml`.
- **Double read on a cache miss:** the file is read to hash it and again to compress it. Accepted for clarity; revisit only if a profile shows it.

## Workspace

- **Bridge link `<Compressor_Project>/target`** (made 2026-12-07 when the repo moved into `Compressor_Cli_Code`): the committed `env.env` of Tatmain_Web, Rishta_Web, Zetun_Web and the Intake app's `Rishta_Deploy_Pipe` still name the old `.../Compressor/target/release/compressor`. Their working copies already name `~/.local/bin/compressor`; once each repository commits that, delete the link. The Partner preview names a path that has not existed for longer (`01_Projects/1_Web_Service/...`).

## Ideas, not planned

- A configurable default extension list, only if the behavior stays deterministic.
