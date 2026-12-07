# linker_Usage

How to run `compressor`: the command line, the way a pipeline calls it, the native-pack mode with its report, and what to do when a run fails. These pages are for whoever operates the tool; how it works inside is in Architecture.

## Docs

- [CLI reference](cli_Reference.md): every flag with its default and range (`--dir`, codecs, levels, `--threads`, `--no-color`, the cache flags, `--include-extension`, `--report`), the rules that resolve a positive and a negative flag, and which conditions end the run with a non-zero exit and which only warn.
- [Pipeline integration](pipeline_Integration.md): the build, compress, deploy order on a build server, the folder layout that keeps the cache on the same filesystem, nested outputs such as `dist/client` with `--cache-dir`, and the rules a pipeline must keep (one compress step, no runtime compression on the server).
- [Native packs](native_Packs.md): compressing a reviewed staging folder of native libraries and data files with `--include-extension` and Brotli only, the JSON report (schema, what it proves and what it does not), and what stays the caller's job.
- [Troubleshooting](troubleshooting.md): the runbook for the failures seen in practice: EXDEV on a hardlink, "destination sidecar already exists", a corrupt `index.json`, a cache artifact that went missing.
