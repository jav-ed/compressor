# Setup: The binary on g12

How the production server g12 gets `compressor`, and when. The general method (build on javPc, copy, swap atomically, verify; CPU level and glibc; why no Woodpecker) is in the `compilation` skill. This page holds what is particular to this repository. The site pipelines do not need any of it: they run on javPc and use the `~/.local/bin/compressor` link ([Build and test](build_And_Test.md)).

## Only when the user asks

Install on g12 only when the user asks for it. A build on javPc is live for the pipelines at once, but g12 keeps its binary until someone decides to replace it. Today the `Web_Compression_Study` runs its measurements on g12 with that binary, so a silent change would change its results.

## The two commands

Run them from the repository root on javPc.

- `just g12-status`: the build on javPc and the binary on g12 side by side (version, the first 16 characters of the SHA-256, build and install time, the commit on javPc), and whether they are the same file. It changes nothing.
- `just g12-install`: refuses a working tree with uncommitted changes, builds and tests the committed code on javPc, copies it to `/usr/local/bin/compressor` on g12 as `g12_Root`, swaps it in with one `mv` and checks the SHA-256 and `--version` there.

The script is `Code/Just/Scripts/g12_Binary.sh`; the `compilation` skill's template is the same script with the values left open.

## This repository's choices

- **Path on g12:** `/usr/local/bin/compressor`, root-owned, so the script connects as `g12_Root`.
- **CPU level:** the baseline (no `target-cpu` flag). The highest level both machines support is `x86-64-v3` (read on 2026-12-16: javPc v3, g12 v4); moving to it needs a measurement that shows a gain.
- **glibc:** the release build needs `GLIBC_2.34` at most; g12 has 2.41 (2026-12-16).
- **No Woodpecker:** a pipeline on every push would build in this working folder and replace `target/release/compressor`, the binary every site pipeline runs, possibly during a deploy.

The public releases on GitHub are a separate path for other users: [Release process](release_Process.md).
