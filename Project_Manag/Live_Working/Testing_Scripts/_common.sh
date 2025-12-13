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

DEFAULT_BUBBLE_TEA_ROOT="/home/jav/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/1_Web_Service/0_Bubble_Tea"
DEFAULT_COMPRESSOR_BIN="/home/jav/Schreibtisch/Javed/0_Right_Sirat/1_Code/09_Explore_Tools/05_Webpages/compressor/target/debug/compressor"

resolve_paths() {
  BUBBLE_TEA_ROOT="${1:-$DEFAULT_BUBBLE_TEA_ROOT}"
  DIST_DIR="$BUBBLE_TEA_ROOT/dist"
  CACHE_DIR="$BUBBLE_TEA_ROOT/Cache/Compressor"

  COMPRESSOR_BIN="${COMPRESSOR_BIN:-$DEFAULT_COMPRESSOR_BIN}"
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
  echo "Bubble_Tea root : $BUBBLE_TEA_ROOT"
  echo "dist dir        : $DIST_DIR"
  echo "cache dir       : $CACHE_DIR"
  echo "compressor bin  : $COMPRESSOR_BIN"
  echo "----------------------------------------"
}

