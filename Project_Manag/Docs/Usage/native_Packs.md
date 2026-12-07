# Usage: Native packs

Besides website builds, `compressor` packs a reviewed staging folder of an app: shared libraries, data files in JSONL, anything a client downloads and checks. Two flags make this possible: `--include-extension` adds the extensions, and `--report` writes a JSON inventory the caller can verify. The website defaults are unchanged by either.

## The command

```sh
compressor --dir native-stage --include-extension so,jsonl \
  --no-gzip --no-zstd --threads 2 --no-color --report native-report.json
```

- Brotli only, because the client decodes Brotli; add the other codecs only when it decodes them too.
- `so` and other binary extensions are compressed in Brotli's generic mode, `jsonl` in text mode, the same decision the cache hash uses.
- The staging folder holds fresh, reviewed files. Do not rename a library to `.wasm` to get it picked, do not compress sidecars again, and do not edit a cache hardlink in place (it changes the cached artifact too).

## The report

`--report PATH` writes a new file after a successful run. The path must not exist and its folder must. It holds:

- `schema` (1) and `complete: true`;
- `settings`: the levels used;
- `files`: for every input its relative path, size and SHA-256, and for every enabled codec the sidecar's relative path, codec, size and SHA-256.

No file content is in it. Inputs are hashed before compression and again after it; a changed input, a missing sidecar, a report that cannot be written or synced, and an existing report path all end the run with an error. A cache hit is reported like a fresh result.

## What the report does not prove

It proves which bytes were written, nothing more. It is not a decompression test, a signature, an update-security policy or an approval to publish. The calling pipeline owns stripping and compatibility of the libraries, an independent decompression and identity check, signing and the deployment. The tool installs nothing on a device and changes no server configuration.

## History

Added 2026-10-27 for the Quran app's native and data packs. The release candidate passed the discovery, Brotli-golden and cache tests here; the app's producer harness verified the round trips, recomputed the report digests and confirmed that text and WebAssembly sidecars came out byte-identical to the previous binary. The measurements of that workload stay in the app's repository.
