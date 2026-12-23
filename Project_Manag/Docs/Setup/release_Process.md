# Setup: Release process

How a version of `compressor` is published on GitHub, and how a user installs it. A pushed tag does the work: GitHub Actions builds the Linux x86_64 binary on Ubuntu 22.04 (the oldest runner, so the binary runs on older glibc), checks it, and publishes a GitHub Release with the archive and its checksum.

## What a release holds

- `compressor-X.Y.Z-linux-x86_64.tar.gz`: one folder with `compressor`, `LICENSE`, `README.md` and `THIRD_PARTY_LICENSES.txt`, the notices of the libraries in the binary. `cargo-about` writes them from `Code/Release/about.toml`; a library whose licence is not on that list stops the release.
- `SHA256SUMS`: the checksum of the archive.

## Cut a release

1. Raise `version` in `Cargo.toml`, run `cargo check` so `Cargo.lock` follows, set `V=` in the README, commit and push to both remotes: `origin` is our Forgejo, `github` is where the release is built. Wait until the `ci` workflow on GitHub is green.
2. Tag that commit with the same version and push the tag:

   ```sh
   git tag vX.Y.Z
   git push github vX.Y.Z
   git push origin vX.Y.Z
   ```

3. The `release` workflow stops when the tag and `Cargo.toml` disagree. Otherwise it builds with the pinned toolchain and the lockfile, unpacks the archive again, runs `--version` on the unpacked binary, and publishes the release with generated notes.
4. Set the version on the docs site too: the get started page and the landing page.

The same packaging runs locally: `Code/Release/package_Release.sh vX.Y.Z` (Linux x86_64 only). It needs the pinned Rust toolchain, a C compiler, Clang with its headers, `jq`, `cargo-about` 0.9.2, `tar` and `sha256sum`, and writes both files to `target/release-assets/`.

## Install from a release

Download the archive and `SHA256SUMS` from the same release, then in the download folder:

```sh
sha256sum --check SHA256SUMS && tar -xzf compressor-X.Y.Z-linux-x86_64.tar.gz
install -Dm755 compressor-X.Y.Z-linux-x86_64/compressor ~/.local/bin/compressor
compressor --version
```

## Watch

Ubuntu 22.04 runners are announced to retire on 2027-04-17. Moving the build to a newer runner raises the glibc the binary needs; say so in that release's notes.
