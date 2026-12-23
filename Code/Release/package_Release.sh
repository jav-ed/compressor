#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 || ! ${1-} =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    printf 'Expected one release tag in vX.Y.Z form, got %s argument(s) with first value %q. Run Code/Release/package_Release.sh vX.Y.Z.\n' \
        "$#" "${1-}" >&2
    exit 1
fi
tag="$1"

repo_Root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd -- "$repo_Root"

version="$(cargo metadata --locked --no-deps --format-version 1 \
    | jq -er '.packages[] | select(.name == "compressor") | .version')"
if [[ "$tag" != "v$version" ]]; then
    printf 'Tag %s does not match Cargo.toml version %s. Use tag v%s or update Cargo.toml and Cargo.lock.\n' \
        "$tag" "$version" "$version" >&2
    exit 1
fi

host="$(uname -sm)"
if [[ "$host" != 'Linux x86_64' ]]; then
    printf 'Cannot build this release on %s. Run the script on Linux x86_64.\n' "$host" >&2
    exit 1
fi

for file in LICENSE README.md; do
    if [[ ! -f "$file" || ! -r "$file" || ! -s "$file" ]]; then
        printf 'Cannot package %s/%s. Add a readable, nonempty %s before building a release.\n' \
            "$repo_Root" "$file" "$file" >&2
        exit 1
    fi
done

if ! cargo about --version >/dev/null 2>&1; then
    printf 'cargo-about is missing: it writes the licence notices of the bundled libraries. Run cargo install cargo-about --version 0.9.2 --locked --features cli.\n' >&2
    exit 1
fi

target=x86_64-unknown-linux-gnu
cargo build --locked --release --target "$target" --target-dir target

name="compressor-$version-linux-x86_64"
output_Dir="$repo_Root/target/release-assets"
mkdir -p "$output_Dir"

# The libraries in the binary require their licence texts to travel with it.
cargo about generate --locked --fail -c Code/Release/about.toml \
    -o "$output_Dir/THIRD_PARTY_LICENSES.txt" Code/Release/notices.hbs

# Only these four files belong in the download. Prefix their names for a single extraction directory.
tar -czf "$output_Dir/$name.tar.gz" --transform="s,^,$name/," \
    -C "$repo_Root/target/$target/release" compressor \
    -C "$output_Dir" THIRD_PARTY_LICENSES.txt \
    -C "$repo_Root" LICENSE README.md

cd -- "$output_Dir"
sha256sum "$name.tar.gz" > SHA256SUMS
printf 'Wrote %s and SHA256SUMS in %s\n' "$name.tar.gz" "$output_Dir"
