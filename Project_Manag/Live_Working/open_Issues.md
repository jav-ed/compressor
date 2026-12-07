# Live Working: Open issues

What is known to be wrong or unfinished in `compressor`. An item leaves this list when it is fixed or decided; a decision goes to `Docs/Decisions/`.

## Code

- **Out-of-range levels fall back silently to the default** (`src/Cli/level_Config.rs`): `--brotli-level 15` warns and runs at 11. The house rule is a hard error with a clear message; clap's range validation would do it. Changes `test_Levels.rs`.
- **Double read on a cache miss:** the file is read to hash it and again to compress it. Accepted for clarity; revisit only if a profile shows it.

## Ideas, not planned

- A configurable default extension list, only if the behavior stays deterministic.
