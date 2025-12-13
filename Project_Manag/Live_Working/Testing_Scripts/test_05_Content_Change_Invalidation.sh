#!/usr/bin/env bash
set -euo pipefail

# Test 05 — Invalidation on content change (single file)
#
# What:
# - Rebuild `dist/` via `bun astro build` (Astro wipes dist/).
# - Modify exactly one file inside dist/ (default: `index.html`).
# - Run compressor with all codecs enabled.
# - Verify:
#   1) The modified file is a CACHE_MISS for Brotli/Gzip/Zstd
#   2) At least one unchanged file is a CACHE_HIT for Brotli/Gzip/Zstd
#   3) The cache hashes for the modified file change (index.json updated)
#   4) The restored sidecars are hardlinks to the cache artifacts (same inode, nlink >= 2)
#
# Why:
# - This proves the core Task 13 behavior:
#   only changed files recompress, unchanged files are restored instantly from cache.
#
# Inputs:
# - Bubble_Tea project root (optional arg1).
# - FILE_REL env var (optional): file to mutate (default: `index.html`).
# - CONTROL_FILE_REL env var (optional): unchanged file to assert hits (default: `robots.txt`).
# - COMPRESSOR_BIN env var (optional): override compressor binary path.
#
# No fallbacks:
# - If the marker already exists in the file, we fail (to avoid ambiguous repeated mutations).

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/_common.sh"

resolve_paths "${1:-}"
print_basic_context

FILE_REL="${FILE_REL:-index.html}"
CONTROL_FILE_REL="${CONTROL_FILE_REL:-robots.txt}"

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

INDEX_PATH="$CACHE_DIR/index.json"
require_file "$INDEX_PATH"

TARGET_PATH="$DIST_DIR/$FILE_REL"
CONTROL_PATH="$DIST_DIR/$CONTROL_FILE_REL"
require_file "$TARGET_PATH"
require_file "$CONTROL_PATH"

read_hash() {
  local file_key="$1"
  local codec_key="$2"
  python3 - <<PY
import json
path = r"$INDEX_PATH"
file_key = r"$file_key"
codec = r"$codec_key"
with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)
try:
    print(data[file_key][codec])
except Exception as e:
    raise SystemExit(f"Missing cache entry for '{file_key}' codec '{codec}' in {path}: {e}")
PY
}

OLD_BR_HASH="$(read_hash "$FILE_REL" brotli)"
OLD_GZ_HASH="$(read_hash "$FILE_REL" gzip)"
OLD_ZST_HASH="$(read_hash "$FILE_REL" zstd)"

MARKER_PREFIX="compressor_test_05_content_change"
if rg -n "$MARKER_PREFIX" "$TARGET_PATH" >/dev/null 2>&1; then
  echo "ERROR: Found test marker prefix '$MARKER_PREFIX' in $TARGET_PATH; refusing to mutate." >&2
  echo "Why: we want dist/ to be purely generated output, not a previously mutated file." >&2
  echo "Fix: rebuild dist/ from scratch and re-run, or choose a different FILE_REL." >&2
  exit 1
fi

# Make this test repeatable:
# Each run must mutate the file to a *new* unique content so we always force invalidation even if
# a previous run has already cached another mutated variant.
RUN_ID="$(date +%s%N)"
MARKER="<!-- ${MARKER_PREFIX}:${RUN_ID} -->"

echo "Step 2: Mutate one file to force invalidation (FILE_REL=$FILE_REL)"
echo "  Marker: $MARKER"
printf "\n%s\n" "$MARKER" >>"$TARGET_PATH"

echo "Step 3: Run compressor (all codecs)"
OUT_FILE="$(mktemp -t compressor_test_05_XXXXXX.txt)"
if [[ "${KEEP_OUTPUT:-0}" == "1" ]]; then
  echo "NOTE: KEEP_OUTPUT=1, preserving compressor output at: $OUT_FILE"
else
  trap 'rm -f "$OUT_FILE"' EXIT
fi

if [[ "${SHOW_OUTPUT:-0}" == "1" ]]; then
  "$COMPRESSOR_BIN" \
    --dir "$DIST_DIR" \
    --brotli \
    --gzip \
    --zstd \
    --threads auto \
    --no-color | tee "$OUT_FILE"
else
  "$COMPRESSOR_BIN" \
    --dir "$DIST_DIR" \
    --brotli \
    --gzip \
    --zstd \
    --threads auto \
    --no-color | tee "$OUT_FILE" >/dev/null
fi

echo "Step 4: Assert misses for modified file"
for codec in Brotli Gzip Zstd; do
  if ! rg -n "\\[$codec\\] CACHE_MISS\\s+$FILE_REL" "$OUT_FILE" >/dev/null 2>&1; then
    echo "ERROR: Expected [$codec] CACHE_MISS for $FILE_REL, but did not find it." >&2
    echo "Output file: $OUT_FILE" >&2
    exit 1
  fi
done

echo "Step 5: Assert hits for unchanged control file"
for codec in Brotli Gzip Zstd; do
  if ! rg -n "\\[$codec\\] CACHE_HIT\\s+$CONTROL_FILE_REL" "$OUT_FILE" >/dev/null 2>&1; then
    echo "ERROR: Expected [$codec] CACHE_HIT for control file $CONTROL_FILE_REL, but did not find it." >&2
    echo "Hint: choose a different CONTROL_FILE_REL that exists in dist/ and was not modified." >&2
    echo "Output file: $OUT_FILE" >&2
    exit 1
  fi
done

echo "Step 6: Verify index.json hashes changed for modified file"
NEW_BR_HASH="$(read_hash "$FILE_REL" brotli)"
NEW_GZ_HASH="$(read_hash "$FILE_REL" gzip)"
NEW_ZST_HASH="$(read_hash "$FILE_REL" zstd)"

if [[ "$NEW_BR_HASH" == "$OLD_BR_HASH" ]]; then
  echo "ERROR: Brotli hash did not change for $FILE_REL." >&2
  exit 1
fi
if [[ "$NEW_GZ_HASH" == "$OLD_GZ_HASH" ]]; then
  echo "ERROR: Gzip hash did not change for $FILE_REL." >&2
  exit 1
fi
if [[ "$NEW_ZST_HASH" == "$OLD_ZST_HASH" ]]; then
  echo "ERROR: Zstd hash did not change for $FILE_REL." >&2
  exit 1
fi

echo "Step 7: Verify hardlinks for modified file sidecars"
check_hardlink() {
  local codec_label="$1"
  local ext="$2"
  local subdir="$3"
  local hash="$4"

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

check_hardlink "Brotli" "br" "brotli" "$NEW_BR_HASH"
check_hardlink "Gzip" "gz" "gzip" "$NEW_GZ_HASH"
check_hardlink "Zstd" "zst" "zstd" "$NEW_ZST_HASH"

echo "Test 05 OK"
