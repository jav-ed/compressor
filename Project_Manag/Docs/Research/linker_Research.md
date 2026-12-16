# linker_Research

This section includes the real-site demo behind the README timings, alongside external references on codecs, server support and compression levels. The sibling `Web_Compression_Study` owns the broader measurements. Changes to defaults are recorded in Decisions. [Internal repo paths](../Setup/internal_Repo_Paths.md)

## Docs

- [Demo run on a real site build](demo_Run.md): one cold and one warm run on a 54-file Astro build (2026-12-07, javPc): sizes and ratios per codec, wall times, and the exact commands. The source of the numbers in the README.
- [Opt-in formats measured](opt_In_Formats.md): one real file per `--include-extension` format (fonts, a shared library, a source map, JSONL, a web manifest, CSV, TSV) compressed with all three codecs (2026-12-16, javPc): the sidecar sizes that admitted each format to the allow-list, the files used, how to add a format (measure, record, the code and test entries, and every place in both repositories that repeats the list), and fonts as a Brotli sidecar against WOFF2 (WOFF2 wins 4 to 6 points on TrueType, nothing on CFF; no site served TTF or OTF to browsers, so no conversion step was added).
