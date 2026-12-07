# Descr: What this repo is responsible for

The `compressor` CLI: its code, its behaviour and every fact about it.

## This repository

- The tool, its flags, messages, cache and report: [CLI reference](../Usage/cli_Reference.md), [cache design](../Architecture/cache_Design.md).
- The measured demo run the site shows: [demo run](../Research/demo_Run.md).
- The README, the licence and the release builds.

## Compressor_Docs

The public site at https://compressor.javedab.com. Start at its `Project_Manag/Docs/doc_Start.md`.

It owns the landing page, the docs pages and their design and words. It owns no fact about the tool: it quotes them from here.

Where the two depend on each other:

- **Behaviour on the site.** A change here to a flag, a default, a message, an exit status or the cache changes `Usage/cli_Reference.md` in the same commit, and the matching page under `content/docs/` in Compressor_Docs follows.
- **The demo run.** Compressor_Docs copies its numbers into `src/lib/demo-run.ts`. A new measurement here changes that file too.
- **Its own pipeline** compresses the site with this repository's release binary through `Compressor_Bin`, like every other site.

## Writing a fact that touches two repositories

Write it in the repository that owns it according to this page, and leave one sentence and a pointer by the shortcut name in the other. The names resolve in [internal repo paths](../Setup/internal_Repo_Paths.md).
