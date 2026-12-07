#!/usr/bin/env bash
set -euo pipefail

# Shared helpers for manual test scripts.
#
# What:
# - Centralize common paths and safety checks.
# Why:
# - We run tests step-by-step and want copy/paste friendly scripts.
# - We keep a single source of truth for default locations.
#
# Conventions:
# - No fallbacks: if something is missing or inconsistent, we fail loudly.

resolve_paths() {
  local site_root="$1"
  if [[ ! -d "$site_root" ]]; then
    printf 'ERROR: The first argument must be an existing site directory (got %q).\n' "$site_root" >&2
    printf 'Usage: bash %q <site-root>\n' "$0" >&2
    exit 2
  fi

  SITE_ROOT="$(realpath -e -- "$site_root")"
  DIST_DIR="$SITE_ROOT/dist"
  CACHE_DIR="$SITE_ROOT/Cache/Super_Compressor"

  COMPRESSOR_BIN="${COMPRESSOR_BIN-$SCRIPT_DIR/../../target/release/compressor}"
  if [[ ! -f "$COMPRESSOR_BIN" || ! -x "$COMPRESSOR_BIN" ]]; then
    printf 'ERROR: Cannot execute compressor at %q. Run cargo build --release or set COMPRESSOR_BIN to an executable file.\n' "$COMPRESSOR_BIN" >&2
    exit 1
  fi
}

require_file() {
  local path="$1"
  if [[ ! -f "$path" ]]; then
    echo "ERROR: Required file does not exist: $path" >&2
    exit 1
  fi
}

require_dir() {
  local path="$1"
  if [[ ! -d "$path" ]]; then
    echo "ERROR: Required directory does not exist: $path" >&2
    exit 1
  fi
}

count_sidecars() {
  local dir="$1"
  find "$dir" -type f \( -name '*.br' -o -name '*.gz' -o -name '*.zst' \) | wc -l | tr -d ' '
}

require_no_sidecars_in_dist() {
  local dist_dir="$1"
  local count
  count="$(count_sidecars "$dist_dir")"
  if [[ "$count" != "0" ]]; then
    echo "ERROR: dist contains existing sidecars ($count). This run must start from a clean dist/." >&2
    echo "Fix: rebuild dist/ from scratch (or remove sidecars) and re-run." >&2
    exit 1
  fi
}

print_basic_context() {
  echo "----------------------------------------"
  echo "Site root       : $SITE_ROOT"
  echo "dist dir        : $DIST_DIR"
  echo "cache dir       : $CACHE_DIR"
  echo "compressor bin  : $COMPRESSOR_BIN"
  echo "----------------------------------------"
}

