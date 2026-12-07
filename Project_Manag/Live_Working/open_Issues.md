# Live Working: Open issues

What is known to be wrong or unfinished in `compressor`. An item leaves this list when it is fixed or decided; a decision goes to `Docs/Decisions/`.

## Code

- **All codecs off still reports success.** `--no-brotli --no-gzip --no-zstd` writes nothing, exits 0 and prints `Result: FULL CACHE REUSE`. It should stop with exit status 2 and say that no codec is on; that changes the CLI contract, so it waits for the owner.
- **Double read on a cache miss:** the file is read to hash it and again to compress it. Accepted for clarity; revisit only if a profile shows it.

## Workspace

- **Bridge link `<Compressor_Project>/target`** (made 2026-12-07 when the repo moved into `Compressor_Cli_Code`): the committed `env.env` of Tatmain_Web, Rishta_Web, Zetun_Web and the Intake app's `Rishta_Deploy_Pipe` still name the old `.../Compressor/target/release/compressor`. Their working copies already name `~/.local/bin/compressor`; once each repository commits that, delete the link. The Partner preview names a path that has not existed for longer (`01_Projects/1_Web_Service/...`).

## Ideas, not planned

- A configurable default extension list, only if the behavior stays deterministic.
