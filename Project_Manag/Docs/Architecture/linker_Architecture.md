# linker_Architecture

How `compressor` is built inside and where it sits outside: the source folders and the order a run goes through them, the cache that makes rebuilds fast, and the place of the tool in a site's push-to-production flow. Read it before changing code; to run the tool, Usage is enough.

## Docs

- [Code map](code_Map.md): the five source folders (`Cli`, `File_System`, `Codecs`, `Cache`, `Observability`) and what each module owns, the run order through the summary, cache index and final report, how modules are wired with `#[path]`, and which test covers what.
- [Cache design](cache_Design.md): where the cache lives (derived from `--dir` or `--cache-dir`), its layout, the content-and-settings hash and its schema version, how a hit is restored and a miss stored as hardlinks, the atomic index write, healing, and what the cache is not.
- [Pipeline workflow](pipeline_Workflow.md): the compressor's place between build and deploy in a site pipeline, what each side may rely on (an uncompressed `dist/` in, a finished folder out, a server that only serves), and where the pipeline itself is owned.
- [Deployment pipeline](deployment_Pipeline.md): a one-line pointer where the `ci-cd` skill looks for a repository's pipeline: this repository has none, and the page says where the build and the install on g12 are described.
