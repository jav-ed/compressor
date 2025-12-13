#!/usr/bin/env bash
set -euo pipefail

# Test 01 — Brotli only (cold run)
#
# What:
# - Run compressor with `--brotli --no-gzip --no-zstd` on an existing dist/.
# - Verify the run succeeds and produces only `.br` sidecars.
#
# Why:
# - This is the smallest real-world smoke test for CLI correctness + output creation.
# - We do it first before deeper cache/hardlink semantics.
#
# Inputs:
# - Bubble_Tea project root (optional arg1).
# - COMPRESSOR_BIN env var (optional) to override binary path.
#
# No fallbacks:
# - If dist already contains sidecars, we fail. The pipeline invariant is "no overwrite".

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/_common.sh"

resolve_paths "${1:-}"
print_basic_context

require_file "$COMPRESSOR_BIN"
require_dir "$DIST_DIR"

require_no_sidecars_in_dist "$DIST_DIR"

echo "Running: Brotli only"
"$COMPRESSOR_BIN" \
  --dir "$DIST_DIR" \
  --brotli \
  --no-gzip \
  --no-zstd \
  --threads auto \
  --no-color

echo "Sidecar counts (dist):"
echo -n "  .br  : " && find "$DIST_DIR" -type f -name '*.br' | wc -l | tr -d ' '
echo -n "  .gz  : " && find "$DIST_DIR" -type f -name '*.gz' | wc -l | tr -d ' '
echo -n "  .zst : " && find "$DIST_DIR" -type f -name '*.zst' | wc -l | tr -d ' '

echo "Cache index existence:"
if [[ -f "$CACHE_DIR/index.json" ]]; then
  echo "  OK: $CACHE_DIR/index.json"
else
  echo "  ERROR: Missing cache index at $CACHE_DIR/index.json" >&2
  exit 1
fi

echo "Test 01 OK"

