# linker_Setup

Bringing `compressor` up on a machine and checking it: the build, the symlink the pipelines use, the binary on g12, the automated and manual tests, the paths of the sibling repositories on javPc and g12, the reference clones, and the disposable Scratch folder.

## Docs

- [Build and test](build_And_Test.md): `cargo build --release`, linking `~/.local/bin/compressor` for the pipelines, `cargo test`, and the five manual scripts that run the binary against a real site build.
- [The binary on g12](g12_Binary.md): how g12 gets `/usr/local/bin/compressor` and when: only when the user asks. The two commands `just g12-status` (javPc and g12 side by side) and `just g12-install` (build and test the committed code on javPc, swap it in atomically on g12, verify the checksum), and this repository's choices (path, CPU level, glibc, why no Woodpecker); the general method is in the `compilation` skill.
- [Release process](release_Process.md): publishing a version on GitHub from a tag (what the archive holds, the workflow's checks, the local packaging script) and installing the binary from a release.
- [Internal repo paths](internal_Repo_Paths.md): this repo, its binaries and its sibling repositories (CI_CD, Og_Image, Index_Now, the compression study, the Quran app) on javPc and g12, and the site pipelines that hard-code the binary path.
- [External reference repos](repos_List.md): shallow clones of libbrotli, libdeflate, libzstd and the `brotlic` binding into the gitignored `/Repos/`, with their clone commands.
- [Scratch cleanup](scratch.md): manual full reset of disposable files and the four empty folders it recreates.
