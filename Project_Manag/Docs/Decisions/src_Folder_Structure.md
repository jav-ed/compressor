# Decisions: Source folder structure

**Decision (2025-12-13, done in commit `1c15dc7`):** the flat `src/` was grouped into five folders by purpose, `Cache/`, `Cli/`, `Codecs/`, `File_System/` and `Observability/`, with no change in behavior.

## Why

- A reader sees the parts of the tool in the folder names before opening a file.
- The house naming rule wants folders with a capital first letter and files in `camel_Case_With_Underline`.

## How, and what stayed stable

`main.rs` wires the CLI modules explicitly with `#[path = "Folder/file.rs"] mod file;`. Module names stayed flat (`crate::cache_Manager` still works), and the tests passed unchanged. `lib.rs` wires only `thread_Config`, which integration tests import through the library.

## Cost

A new CLI module needs a `#[path]` line in `main.rs`. Add it to `lib.rs` as well if integration tests import it through the library. [Code map](../Architecture/code_Map.md)
