# linker_Descr

What `compressor` is and does, seen from the outside: the files it reads, the files it writes, who calls it, and the limits it keeps on purpose. Read this area to decide whether the tool fits a task before looking at flags (Usage) or code (Architecture).

## Docs

- [What the compressor does](compressor_Overview.md): the sidecars it writes next to each file, which files it picks (the eleven web extensions, the allow-list of opt-in extensions, the already-compressed formats it never takes, what it never touches), the two kinds of input it serves (a website build in a pipeline, a reviewed native/data pack with a JSON report), the cache in one paragraph, and who uses it today.
- [Limitations](limitations.md): the constraints a caller must accept: Linux only, the cache and the output on one filesystem, no overwrite of an existing sidecar, no runtime compression, out-of-range levels, and the double read on a cache miss.
- [Responsibility](responsibility.md): what this repository owns, what the docs site (Compressor_Docs) owns, and how a change of behaviour reaches the site.
