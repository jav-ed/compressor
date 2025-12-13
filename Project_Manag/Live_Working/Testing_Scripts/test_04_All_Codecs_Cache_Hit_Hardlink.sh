#!/usr/bin/env bash
set -euo pipefail

# Test 04 — Warm run cache hits + hardlink restore (Brotli + Gzip + Zstd)
#
# What:
# - Rebuild `dist/` via `bun astro build` (Astro wipes dist/).
# - Run compressor with all codecs enabled (same settings as Test 03).
# - Verify:
#   1) stdout contains CACHE_HIT for Brotli, Gzip, and Zstd
#   2) for a chosen file, each dist sidecar is a hardlink to its cache artifact
#
# Why:
# - Test 02 proved Brotli cache hits + hardlinks.
# - After Test 03 populated gzip/zstd cache entries, we must prove the same semantics for them:
#   gzip and zstd should restore via hardlinks (not recompress) on a warm build.
#
# Inputs:
# - Bubble_Tea project root (optional arg1).
# - FILE_REL env var (optional): file key to verify (default: `index.html`).
# - COMPRESSOR_BIN env var (optional): override compressor binary path.
#
# No fallbacks:
# - If any codec has zero CACHE_HIT lines, the test fails.
# - If any inode check fails, the test fails.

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

if ! command -v rg >/dev/null 2>&1; then
  echo "ERROR: rg (ripgrep) is required for this test script." >&2
  exit 1
fi

if ! command -v python3 >/dev/null 2>&1; then
  echo "ERROR: python3 is required to read index.json for this test." >&2
  exit 1
fi

echo "Step 1: Rebuild dist/ (Astro wipes dist/)"
(cd "$BUBBLE_TEA_ROOT" && bun astro build)

require_dir "$DIST_DIR"
require_no_sidecars_in_dist "$DIST_DIR"

echo "Step 2: Run compressor (all codecs)"
OUT_FILE="$(mktemp -t compressor_test_04_XXXXXX.txt)"
if [[ "${KEEP_OUTPUT:-0}" == "1" ]]; then
  echo "NOTE: KEEP_OUTPUT=1, preserving compressor output at: $OUT_FILE"
else
  trap 'rm -f "$OUT_FILE"' EXIT
fi

"$COMPRESSOR_BIN" \
  --dir "$DIST_DIR" \
  --brotli \
  --gzip \
  --zstd \
  --threads auto \
  --no-color | tee "$OUT_FILE" >/dev/null

if [[ "${SHOW_SUMMARY:-0}" == "1" ]]; then
  echo "----------------------------------------"
  echo "Compressor timing summary (from output):"
  echo "----------------------------------------"
  awk 'BEGIN{p=0} /Compression Summary/{p=1} p{print}' "$OUT_FILE"
  echo "----------------------------------------"
fi

echo "Step 3: Assert cache hits exist for all codecs"
for codec in Brotli Gzip Zstd; do
  if ! rg -n "\\[$codec\\] CACHE_HIT" "$OUT_FILE" >/dev/null 2>&1; then
    echo "ERROR: Expected at least one [$codec] CACHE_HIT in output, got none." >&2
    echo "Hint: ensure Test 03 has already populated cache entries for gzip/zstd." >&2
    echo "Output file: $OUT_FILE" >&2
    exit 1
  fi
done

echo "Step 4: Verify hardlink restore for FILE_REL=$FILE_REL (all codecs)"
INDEX_PATH="$CACHE_DIR/index.json"
require_file "$INDEX_PATH"

read_hash() {
  local codec_key="$1"
  python3 - <<PY
import json
path = r"$INDEX_PATH"
file_key = r"$FILE_REL"
codec = r"$codec_key"
with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)
try:
    print(data[file_key][codec])
except Exception as e:
    raise SystemExit(f"Missing cache entry for '{file_key}' codec '{codec}' in {path}: {e}")
PY
}

check_hardlink() {
  local codec_label="$1"
  local codec_key="$2"
  local ext="$3"
  local subdir="$4"

  local hash
  hash="$(read_hash "$codec_key")"

  local artifact_path="$CACHE_DIR/artifacts/$subdir/$hash.$ext"
  local dist_path="$DIST_DIR/$FILE_REL.$ext"

  require_file "$artifact_path"
  require_file "$dist_path"

  local artifact_stat dist_stat
  artifact_stat="$(stat -c '%i %h %n' "$artifact_path")"
  dist_stat="$(stat -c '%i %h %n' "$dist_path")"

  local artifact_ino dist_ino artifact_nlink
  artifact_ino="$(echo "$artifact_stat" | awk '{print $1}')"
  dist_ino="$(echo "$dist_stat" | awk '{print $1}')"
  artifact_nlink="$(echo "$artifact_stat" | awk '{print $2}')"

  echo "Hardlink stats ($codec_label):"
  echo "  artifact: $artifact_stat"
  echo "  dist    : $dist_stat"

  if [[ "$artifact_ino" != "$dist_ino" ]]; then
    echo "ERROR: $codec_label expected hardlink (same inode) but inode differs." >&2
    exit 1
  fi

  if [[ "$artifact_nlink" -lt 2 ]]; then
    echo "ERROR: $codec_label expected artifact link count >= 2, got $artifact_nlink." >&2
    exit 1
  fi
}

check_hardlink "Brotli" "brotli" "br" "brotli"
check_hardlink "Gzip" "gzip" "gz" "gzip"
check_hardlink "Zstd" "zstd" "zst" "zstd"

echo "Test 04 OK"
