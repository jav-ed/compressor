#!/usr/bin/env bash
set -euo pipefail

# Test 03 — All codecs (cold run)
#
# What:
# - Rebuild `dist/` via `bun astro build` (Astro wipes dist/).
# - Run compressor with all codecs enabled: Brotli + Gzip + Zstd.
# - Verify:
#   1) The run succeeds
#   2) dist contains `.br`, `.gz`, `.zst` sidecars (counts > 0)
#   3) Cache index contains entries for all codecs for a chosen file
#
# Why:
# - Test 01 + 02 validated Brotli output + Brotli cache/hardlinks.
# - We still must prove:
#   - gzip and zstd outputs are produced as required
#   - cache can store entries for all codecs (per-codec cache semantics)
#
# Inputs:
# - Bubble_Tea project root (optional arg1).
# - FILE_REL env var (optional): file key to validate in cache index (default: `index.html`).
# - COMPRESSOR_BIN env var (optional): override compressor binary path.
#
# No fallbacks:
# - We require a fresh dist/ (no sidecars) before running.
# - If any codec output count is zero, the test fails.

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/_common.sh"

resolve_paths "${1:-}"
print_basic_context

FILE_REL="${FILE_REL:-index.html}"

require_file "$COMPRESSOR_BIN"
require_dir "$BUBBLE_TEA_ROOT"

if ! command -v bun >/dev/null 2>&1; then
  echo "ERROR: bun is not installed or not on PATH (required for Bubble_Tea build)." >&2
  exit 1
fi

if [[ ! -f "$BUBBLE_TEA_ROOT/package.json" ]]; then
  echo "ERROR: $BUBBLE_TEA_ROOT does not look like a JS project (missing package.json)." >&2
  exit 1
fi

echo "Step 1: Rebuild dist/ (Astro wipes dist/)"
(cd "$BUBBLE_TEA_ROOT" && bun astro build)

require_dir "$DIST_DIR"
require_no_sidecars_in_dist "$DIST_DIR"

echo "Step 2: Run compressor (Brotli + Gzip + Zstd)"
"$COMPRESSOR_BIN" \
  --dir "$DIST_DIR" \
  --brotli \
  --gzip \
  --zstd \
  --threads auto \
  --no-color

echo "Step 3: Verify sidecar outputs exist"
BR_COUNT="$(find "$DIST_DIR" -type f -name '*.br' | wc -l | tr -d ' ')"
GZ_COUNT="$(find "$DIST_DIR" -type f -name '*.gz' | wc -l | tr -d ' ')"
ZST_COUNT="$(find "$DIST_DIR" -type f -name '*.zst' | wc -l | tr -d ' ')"

echo "Sidecar counts (dist):"
echo "  .br  : $BR_COUNT"
echo "  .gz  : $GZ_COUNT"
echo "  .zst : $ZST_COUNT"

if [[ "$BR_COUNT" -lt 1 ]]; then
  echo "ERROR: Expected at least 1 .br output, got $BR_COUNT." >&2
  exit 1
fi
if [[ "$GZ_COUNT" -lt 1 ]]; then
  echo "ERROR: Expected at least 1 .gz output, got $GZ_COUNT." >&2
  exit 1
fi
if [[ "$ZST_COUNT" -lt 1 ]]; then
  echo "ERROR: Expected at least 1 .zst output, got $ZST_COUNT." >&2
  exit 1
fi

echo "Step 4: Verify cache index has entries for FILE_REL=$FILE_REL"
INDEX_PATH="$CACHE_DIR/index.json"
require_file "$INDEX_PATH"

if ! command -v python3 >/dev/null 2>&1; then
  echo "ERROR: python3 is required to read index.json for this test." >&2
  exit 1
fi

python3 - <<PY
import json
path = r"$INDEX_PATH"
file_key = r"$FILE_REL"
with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)
if file_key not in data:
    raise SystemExit(f"Missing file entry '{file_key}' in {path}")
entry = data[file_key]
for codec in ("brotli", "gzip", "zstd"):
    if codec not in entry:
        raise SystemExit(f"Missing codec entry '{codec}' for '{file_key}' in {path}")
    if not isinstance(entry[codec], str) or not entry[codec]:
        raise SystemExit(f"Invalid hash for '{file_key}' codec '{codec}' in {path}")
print("OK: index.json contains brotli+gzip+zstd hashes for", file_key)
PY

echo "Test 03 OK"

