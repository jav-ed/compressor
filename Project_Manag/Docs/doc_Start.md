# doc_Start

*This `doc_Start.md` is the docs entry point, structured so an agent can quickly decide what to read and what to skip. It opens with a short summary of the repo and key entry-point files, then routes to each topic area through labeled links. Open a linker only when the task calls for it; the labels are written to make that decision possible without clicking.*

`compressor` is a Linux-only Rust CLI that precompresses a static build folder. It selects files by the eleven default web extensions plus any `--include-extension` additions. It writes a Brotli `.br`, a gzip `.gz` and a Zstandard `.zst` sidecar, so a server such as Caddy serves precompressed files and never compresses at request time. It runs between the build and deploy of the owner's websites. It also packs reviewed native and data files for an app and can write a JSON inventory of the file sizes and SHA-256 digests on disk at the end of the run. A project-local cache keyed on content and settings restores unchanged sidecars as hardlinks. Codecs are the native C libraries (libbrotli, libdeflate, libzstd), run in parallel with Rayon. Out of scope: serving, deploying, runtime compression and any framework plugin.

Entry points:

- `src/main.rs`: the run from start to end: CLI, discovery, one phase per codec, metrics, report.
- `src/Cli/cli_Config.rs`: every flag and the rules that resolve them.
- `src/Cache/cache_Manager.rs`: where the cache lives, hardlink restore and store.
- `tests/`: golden outputs per codec and the cache, discovery and CLI tests (`cargo test`).

## Docs

- [Descr](Descr/linker_Descr.md): what the tool does and for whom: the sidecars it writes, which files it picks, the two kinds of input (a website build, a native/data pack), and the deliberate limits (Linux only, no overwrite, same filesystem for the cache). Start here to decide whether the tool fits a task.
- [Usage](Usage/linker_Usage.md): running it: every flag with its default and its exit behavior, how a pipeline calls it (build, compress, deploy, nested `dist/client`), native packs with the JSON report, and the runbook for its errors (EXDEV, "sidecar already exists", a corrupt index).
- [Architecture](Architecture/linker_Architecture.md): how it is built: the source folders and what each module owns, how the cache hashes, stores and restores, and where the tool sits in the push, build, compress, deploy workflow of a site.
- [Decisions](Decisions/linker_Decisions.md): why it is built this way: the native codec libraries, the failure policy (what is fatal and what only warns), and the explicit module wiring that keeps the uppercase source folders.
- [Brand](Brand/linker_Brand.md): how the project speaks: the voice file for the README, the docs, the help text and every message the CLI prints.
- [Setup](Setup/linker_Setup.md): building, installing and testing on a fresh machine, where the binary is linked for the pipelines, how and when g12 gets the binary (`just g12-install`, only when asked), the manual test scripts, and the paths of the sibling repositories.
- [Research](Research/linker_Research.md): quick external lookups about codecs and compression. The measurements of this tool live in a sibling study, named there.

## Repo References

- [Internal repo paths](Setup/internal_Repo_Paths.md): first-party repo shortcut names and host-scoped checkout paths: this repo on javPc and g12, the binaries the pipelines and the study use, the CI runtime and the projects that call the tool.
- [External reference repos](Setup/repos_List.md): third-party or external shallow clones that belong under the gitignored `/Repos/` folder. Use this for upstream source/docs clones used as references.

## Live work

- [Open issues](../Live_Working/open_Issues.md): what is known to be wrong or unfinished, and the work in progress.
