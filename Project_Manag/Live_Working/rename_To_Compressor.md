# Milestone — Rename Rust CLI to `compressor` (Task Spec + Checklist)

Purpose:
- Provide a **clear task description** + a **detailed checklist** (with checkboxes) for the rename milestone.
- This is meant to be reviewed by the manager before we continue any implementation work.

Status:
- ⚠️ Some steps were started before this spec was requested; they are marked explicitly below.

---

## 1) Goal (What “Done” Means)

We consider this milestone complete when:
- The Rust CLI is built and invoked as **`compressor`** (crate name + binary name).
- The Rust crate lives at the **repo root** (no nested `super_Compressor/` as the crate root).
- The full test suite passes from repo root: `cargo test`.
- Docs, integration defaults, and references are aligned with the new binary location/name.
- No behavior/invariants from Task 13 are weakened or changed implicitly.

Non-goals (explicitly out of scope unless we choose otherwise):
- Renaming the cache directory `Cache/Super_Compressor/` to a different name (requires migration decision).
- Renaming the TS integration folder/file names (`astro_super_compressor`) (optional follow-up).

---

## 2) Context / Constraints

Hard constraints (must hold):
- Task 13 semantics remain unchanged:
  - hardlink restore/store strict by default
  - cache derived from `--dir`'s parent
  - index corruption recoverable
  - sidecar already exists = fatal invariant
- Linux-only assumption remains.
- Keep code readable and within the house rule limits (≤300 lines per file).

---

## 3) Key Design Decisions (Confirm Before Finalizing)

### 3.1 Cache directory naming

Current behavior:
- Cache lives at `<project_root>/Cache/Super_Compressor/` (derived from `--dir`).

Decision needed:
- [x] Keep cache directory name as `Cache/Super_Compressor/` for continuity (recommended for now).
- [ ] Rename cache directory to `Cache/Compressor/` (requires migration rules and test updates).

### 3.2 Repo layout

Proposed target layout:
```
compressor/                 # repo root (already)
├─ Cargo.toml               # rust crate root
├─ Cargo.lock
├─ src/                     # rust sources
├─ tests/                   # rust integration tests
├─ Integrations/            # astro integration(s)
├─ Project_Manag/Docs/      # docs
└─ ...
```

---

## 4) Checklist (Concrete Steps)

### Phase A — Preparation / Safety

- [ ] Confirm working tree is clean OR commit/branch before rename
- [ ] Capture baseline command expectations:
  - build: `cargo build --release`
  - test: `cargo test`
  - integration binary path: `target/release/compressor[.exe]`

### Phase B — Move crate to repo root

- [x] Move `super_Compressor/Cargo.toml` → `Cargo.toml`
- [x] Move `super_Compressor/Cargo.lock` → `Cargo.lock`
- [x] Move `super_Compressor/src/` → `src/`
- [x] Move `super_Compressor/tests/` → `tests/`
- [x] Decide what to do with leftover `super_Compressor/` directory (now just `dist/` + `target/`):
  - [x] Remove from git if tracked (should not be tracked)
  - [x] Ensure `.gitignore` covers build artifacts
  - [x] Remove the leftover folder from workspace

### Phase C — Rename crate + binary to `compressor`

- [ ] Update `Cargo.toml`:
  - [x] `[package].name = "compressor"`
  - [ ] ensure `edition`, deps unchanged
- [ ] Update CLI identity strings:
  - [x] `clap` command name to `"compressor"`
  - [x] startup banner text uses `compressor`
- [x] Update any internal imports from `super_Compressor::...` to `compressor::...`

### Phase D — Update tests + tooling assumptions

- [ ] Update `assert_cmd::cargo_bin_cmd!` uses:
  - [x] from `cargo_bin_cmd!("super_Compressor")` → `cargo_bin_cmd!("compressor")`
- [ ] Verify test file naming convention is preserved:
  - [x] tests files use `camel_Case_With_Underline` naming (e.g. `test_Cache.rs`)
- [x] Run `cargo test` from repo root and ensure all tests pass

### Phase E — Update integration defaults (Astro helper)

- [ ] Update `Integrations/astro_super_compressor/index.ts` defaults:
  - [x] default binary path to `target/release/compressor`
  - [x] log prefix string alignment (optional, but keeps output consistent)
- [ ] Decide whether to rename integration folder/file names (optional follow-up)

### Phase F — Update docs + references

- [ ] Update docs mentioning old crate path/name:
  - [x] `Project_Manag/Docs/agents.md`
  - [x] `Project_Manag/Docs/compressor_Overview.md`
  - [x] `Project_Manag/Docs/Architecture/workflow.md`
  - [x] `Project_Manag/Live_Working/task_13.md` (historical plan references)
- [ ] Update `.gitignore`:
  - [x] remove `super_Compressor/target/` specific ignores
  - [x] ensure fixtures/golden sidecars under `tests/` stay whitelisted

### Phase G — Commit + Verification

- [x] Run `cargo test` (repo root)
- [x] Run `cargo build --release` (repo root)
- [ ] Make a dedicated commit:
  - message example: `Rename: super_Compressor -> compressor`

---

## 5) Current Progress (What Was Already Done Before This Spec)

The following items were already started (needs review/confirmation):
- [x] Rust crate files were moved from `super_Compressor/` to repo root (`Cargo.toml`, `Cargo.lock`, `src/`, `tests/`)
- [x] `Cargo.toml` package name updated to `compressor`
- [x] Tests updated to call `cargo_bin_cmd!("compressor")` and import `compressor::...`
- [x] `.gitignore` updated to whitelist `tests/fixtures` and `tests/golden` sidecars
- [x] Astro integration default binary path updated to `target/release/compressor`

Remaining (not yet verified in this spec):
- [ ] Decide cache directory naming (`Cache/Super_Compressor/` vs `Cache/Compressor/`)
- [x] Update docs still referencing `super_Compressor` (agents/workflow/overview/task_13)
- [x] Run `cargo test` from repo root and confirm pass
- [ ] Create the rename commit (separate from Task 13 commit)
