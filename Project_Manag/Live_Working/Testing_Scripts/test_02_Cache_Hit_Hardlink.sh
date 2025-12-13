#!/usr/bin/env bash
set -euo pipefail

# Test 02 — Warm run cache hit + hardlink restore (Brotli)
#
# What:
# - Rebuild `dist/` via `bun astro build` (Astro wipes dist/).
# - Run compressor with the same Brotli-only flags as Test 01.
# - Verify:
#   1) stdout contains `[Brotli] CACHE_HIT`
#   2) a chosen sidecar in dist/ is a hardlink to the cache artifact (same inode, nlink >= 2)
#
# Why:
# - This proves the Task 13 “fast path” works on a real project:
#   build wipes dist/ → compressor restores compressed artifacts instantly via hardlinks.
#
# Inputs:
# - Bubble_Tea project root (optional arg1).
# - FILE_REL env var (optional): file key to verify in cache index (default: `index.html`).
# - COMPRESSOR_BIN env var (optional): override compressor binary path.
#
# No fallbacks:
# - If we do not see cache hits, the test fails.
# - If the hardlink inode check fails, the test fails.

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

echo "Step 2: Run compressor (Brotli only)"
OUT_FILE="$(mktemp -t compressor_test_02_XXXXXX.txt)"
if [[ "${KEEP_OUTPUT:-0}" == "1" ]]; then
  echo "NOTE: KEEP_OUTPUT=1, preserving compressor output at: $OUT_FILE"
else
  trap 'rm -f "$OUT_FILE"' EXIT
fi

if [[ "${SHOW_OUTPUT:-0}" == "1" ]]; then
  "$COMPRESSOR_BIN" \
    --dir "$DIST_DIR" \
    --brotli \
    --no-gzip \
    --no-zstd \
    --threads auto \
    --no-color | tee "$OUT_FILE"
else
  "$COMPRESSOR_BIN" \
  --dir "$DIST_DIR" \
  --brotli \
  --no-gzip \
  --no-zstd \
    --threads auto \
    --no-color | tee "$OUT_FILE" >/dev/null
fi

echo "Step 3: Assert cache hits exist"
if ! rg -n "\\[Brotli\\] CACHE_HIT" "$OUT_FILE" >/dev/null 2>&1; then
  echo "ERROR: Expected at least one [Brotli] CACHE_HIT in output, got none." >&2
  echo "Hint: ensure Test 01 has already populated the cache and that the build output is unchanged." >&2
  echo "Output file: $OUT_FILE" >&2
  exit 1
fi

echo "Step 4: Verify hardlink restore for FILE_REL=$FILE_REL"
INDEX_PATH="$CACHE_DIR/index.json"
require_file "$INDEX_PATH"

if ! command -v python3 >/dev/null 2>&1; then
  echo "ERROR: python3 is required to read index.json for this test." >&2
  exit 1
fi

HASH="$(
  python3 - <<PY
import json
path = r"$INDEX_PATH"
file_key = r"$FILE_REL"
with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)
try:
    print(data[file_key]["brotli"])
except Exception as e:
    raise SystemExit(f"Missing brotli cache entry for '{file_key}' in {path}: {e}")
PY
)"

ARTIFACT_PATH="$CACHE_DIR/artifacts/brotli/$HASH.br"
DIST_SIDECAR_PATH="$DIST_DIR/$FILE_REL.br"

require_file "$ARTIFACT_PATH"
require_file "$DIST_SIDECAR_PATH"

ARTIFACT_STAT="$(stat -c '%i %h %n' "$ARTIFACT_PATH")"
DIST_STAT="$(stat -c '%i %h %n' "$DIST_SIDECAR_PATH")"

ARTIFACT_INO="$(echo "$ARTIFACT_STAT" | awk '{print $1}')"
DIST_INO="$(echo "$DIST_STAT" | awk '{print $1}')"
ARTIFACT_NLINK="$(echo "$ARTIFACT_STAT" | awk '{print $2}')"

echo "Hardlink stats:"
echo "  artifact: $ARTIFACT_STAT"
echo "  dist    : $DIST_STAT"

if [[ "$ARTIFACT_INO" != "$DIST_INO" ]]; then
  echo "ERROR: Expected hardlink (same inode) but inode differs." >&2
  exit 1
fi

if [[ "$ARTIFACT_NLINK" -lt 2 ]]; then
  echo "ERROR: Expected artifact link count >= 2, got $ARTIFACT_NLINK." >&2
  exit 1
fi

echo "Test 02 OK"
