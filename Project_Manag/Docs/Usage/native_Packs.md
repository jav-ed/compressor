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

`--report PATH` publishes a new file as the last step of a successful run. Before compression, the tool checks that the destination is absent and its parent directory exists. The report holds:

- `schema` (1) and `complete: true`;
- `settings`: the configured levels for all codecs and the Brotli window size;
- `files`: for every input its relative path, size and SHA-256, and for every enabled codec the sidecar's relative path, codec, size and SHA-256.

Inputs are hashed before and after compression. The inventory includes cache hits and fresh sidecars. When caching is enabled, the cache index is saved before the report is written. The tool writes and syncs the JSON in a temporary file beside the destination, then publishes it without replacing an existing entry.

A changed input, missing sidecar, cache index failure or report publication failure stops the run without publishing a report. Completed sidecars from the run can remain in the staging folder.

## What the report does not prove

The report records the bytes on disk at the end of the run. The calling pipeline establishes how the files were produced and owns library stripping and compatibility, independent decompression and identity checks, signing and deployment.

## History

Added 2026-10-27 for the Quran app's native and data packs. The release candidate passed the discovery, Brotli-golden and cache tests here; the app's producer harness verified the round trips, recomputed the report digests and confirmed that text and WebAssembly sidecars came out byte-identical to the previous binary. The measurements of that workload stay in the app's repository.
