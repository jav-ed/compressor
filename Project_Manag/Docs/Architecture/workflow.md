# Workflow Overview — Git Push → Build → Compress → Deploy

## Purpose

This document defines the **canonical end-to-end workflow** for building, compressing, and deploying static Astro projects in this system.

It is the **authoritative reference** for:
- human developers
- AI agents
- CI scripts
- deployment tooling

All future changes must **conform to this workflow**, not redefine it implicitly.

---

## Core Principles

1. **Build-time work happens once**
2. **Runtime servers are dumb**
3. **Artifacts are immutable**
4. **Caches are optimizations, not sources of truth**
5. **Invariant violations fail fast**
6. **Linux-only, controlled environment**

This is a **professional build pipeline**, not a best-effort consumer setup.

---

## Actors & Roles

### Developer
- Writes code
- Pushes to `origin/main`

### Build Server (CI / Hook Runner)
- CPU-heavy
- Executes builds and compression
- Holds build caches
- Never serves traffic

### Hosting Server (Production)
- IO-heavy
- Runs Caddy
- Serves static files only
- Never builds or compresses assets

---

## Repository Layout (Astro Project)

```

Astro_Project/
├─ src/                       # Source code
├─ public/                    # Static assets
├─ dist/                      # Build output (ephemeral)
├─ Cache/
│  └─ Super_Compressor/       # Compression cache (persistent, gitignored)
├─ package.json
└─ astro.config.mjs

```

### Important Rules

- `dist/` is **ephemeral**
  - Wiped on every build
  - Never relied upon across runs

- `Cache/Super_Compressor/` is **persistent**
  - Survives builds
  - Project-local
  - Gitignored
  - Safe to delete at any time

---

## High-Level Workflow

```

Git Push
↓
Build (Astro)
↓
Compression (super_Compressor)
↓
Deploy (file transfer)
↓
Serve (Caddy)

```

Each phase is **strictly separated**.

---

## Step-by-Step Workflow

### Step 1 — Git Push

A developer pushes changes to:

```

origin/main

````

This triggers the automated pipeline.

---

### Step 2 — Astro Build (Build Server)

The build server runs:

```bash
bun astro build
````

Effects:

* `dist/` is fully deleted
* A fresh `dist/` is created
* Output is **uncompressed**
* No cache is used here

Key invariant:

> Astro build output is deterministic and disposable.

---

### Step 3 — Compression (Build Server)

Immediately after build:

```bash
super_Compressor --dir dist
```

What happens internally:

* Files in `dist/` are discovered
* For each file and codec:

  * Content hash is computed
  * Cache is consulted in `Cache/Super_Compressor/`
  * If cache hit:

    * Cached artifact is restored via **hardlink**
  * If cache miss:

    * File is compressed
    * Artifact stored in cache
* Compression artifacts are written **next to originals**:

  ```
  index.html.br
  index.html.gz
  ```

Key invariants:

* Cache is a performance optimization only
* Cache corruption never breaks correctness
* Hardlink restore is mandatory by default
* Cross-filesystem hardlinks are a configuration error

---

### Step 4 — Deployment (Build → Hosting Server)

The **fully prepared output** is transferred:

```
dist/
  + original files
  + precompressed sidecars
```

Transfer methods may include:

* `rsync`
* `scp`
* `tar | ssh | tar`

Important notes:

* Hardlinks do **not** survive transfer (expected)
* Files arrive as normal regular files
* This is pure I/O, no CPU work

---

### Step 5 — Atomic Activation (Hosting Server)

The hosting server activates the new release, typically via:

* symlink switch
* directory swap
* atomic move

Example:

```
/var/www/site/current → releases/2025-03-01/
```

Benefits:

* Zero downtime
* Easy rollback
* Deterministic state

---

### Step 6 — Serving (Hosting Server)

Caddy serves files:

* Prefers `.br` / `.gz` if supported
* Falls back to original files
* Never compresses at runtime
* Never mutates files

Key invariant:

> The hosting server only serves static, immutable files.

---

## Cache Semantics (Important)

### What the cache is

* Project-local optimization
* Lives in `Cache/Super_Compressor/`
* Contains:

  * compressed artifacts
  * metadata index

### What the cache is NOT

* Not a source of truth
* Not required for correctness
* Not deployed to production
* Not shared across projects

### Cache failure policy

| Condition                | Behavior              |
| ------------------------ | --------------------- |
| Corrupt index.json       | Warn + cold rebuild   |
| Missing artifact file    | Recompress            |
| Disabled codec           | Leave cache untouched |
| Hardlink restore failure | **Fatal by default**  |

---

## Error Philosophy

### Fatal Errors (build must stop)

* Cross-filesystem hardlink failures
* Destination path already exists
* Invariant violations
* Explicit misconfiguration

### Recoverable Conditions (warn + continue)

* Cache corruption
* Missing cache entries
* Cold cache
* First run

---

## Summary

This workflow ensures:

* Fast rebuilds
* Deterministic output
* Clear separation of concerns
* Safe deployments
* Simple runtime servers
* AI-readable system behavior

All tooling and automation must follow this document.

```
