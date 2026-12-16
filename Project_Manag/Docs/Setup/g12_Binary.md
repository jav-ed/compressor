# Setup: The binary on g12

How the production server g12 gets `compressor`, and when. javPc builds, tests and sends the finished binary; g12 only receives it, at `/usr/local/bin/compressor`. Two `just` commands do the whole job. The site pipelines do not need this: they run on javPc and use the `~/.local/bin/compressor` link ([Build and test](build_And_Test.md)).

## Only when the user asks

Install on g12 only when the user asks for it. A build on javPc is live for the pipelines at once, but g12 keeps its binary until someone decides to replace it. Today the `Web_Compression_Study` runs its measurements on g12 with that binary, so a silent change would change its results.

## The two commands

Run them from the repository root on javPc.

- `just g12-status`: the build on javPc and the binary on g12 side by side (version, the first 16 characters of the SHA-256, build and install time, the commit on javPc), and whether they are the same file. It changes nothing.
- `just g12-install`: refuses when the working tree has uncommitted changes, so g12 always gets a build of a known commit. Then it builds (`cargo build --release --locked`) and tests (`cargo test --locked`) on javPc, copies the binary next to `/usr/local/bin/compressor` on g12 and swaps it in with one `mv`, so a run on g12 sees the old binary or the new one, never half a file. Last it checks that the SHA-256 on g12 equals the one on javPc and that `--version` runs there, and prints the status.

Every failure stops with a message that names the step and the fix. A failed copy or swap leaves the installed binary as it was. The script is `Code/Just/Scripts/g12_Binary.sh`; it connects as `g12_Root`, because `/usr/local/bin` belongs to root, and it ignores the forwards of the SSH alias.

## Why the ci-cd skill applies here only in part

The `ci-cd` skill describes pipelines on Woodpecker. This repository has none, on purpose: the runner is javPc and builds in the working folder, so a pipeline on every push would replace `target/release/compressor`, the binary every site pipeline uses, possibly while a site is being deployed. So its `.woodpecker.yml`, `Code/CI_CD/` scripts, `env.env` values and its `publish` recipe are not used here.

Four of its rules hold, and the two commands follow them:

1. **Build on javPc, never on g12.** g12 has too little memory to compile; it receives only the finished binary.
2. **Install atomically.** Copy beside the target, then rename.
3. **Verify after installing.** Same checksum, and the binary runs on the host.
4. **A binary both machines can run.** The build targets the baseline x86-64 level and needs glibc 2.34 at most. Read on 2026-12-16: javPc and g12 both support up to `x86-64-v4`; javPc has glibc 2.44, g12 glibc 2.41. A higher CPU level is worth it only after a measurement shows a gain; the skill's page on where builds run says how to choose one.

The public releases on GitHub are a separate path for other users: [Release process](release_Process.md).
