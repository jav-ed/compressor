#!/usr/bin/env bash
# The compressor binary on g12, run through `just g12-status` and `just g12-install`.
# g12 never compiles (too little memory): javPc builds, tests and sends the finished binary.
# Install only when the user asks for it. Doc: Project_Manag/Docs/Setup/g12_Binary.md; method: the `compilation` skill.
set -euo pipefail

# root, because /usr/local/bin on g12 belongs to root.
G12_ROOT_ALIAS="g12_Root"
G12_BINARY="/usr/local/bin/compressor"
# ClearAllForwardings: the alias may carry forwards (audio) that would fail and end the connection.
SSH_OPTIONS=(-o BatchMode=yes -o ClearAllForwardings=yes -o ConnectTimeout=10)

fail() {
  printf 'g12 binary: %s\n' "$*" >&2
  exit 1
}

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
REPO_ROOT="$(cd -- "$SCRIPT_DIR/../../.." && pwd -P)"
LOCAL_BINARY="$REPO_ROOT/target/release/compressor"
cd "$REPO_ROOT"

remote() {
  ssh "${SSH_OPTIONS[@]}" "$G12_ROOT_ALIAS" "$@"
}

sha_Of() {
  sha256sum "$1" | cut -d' ' -f1
}

print_Status() {
  [[ -x "$LOCAL_BINARY" ]] || fail "no release build at $LOCAL_BINARY. Run cargo build --release --locked first."
  local local_Sha tree_State remote_Info remote_Sha
  local_Sha="$(sha_Of "$LOCAL_BINARY")"
  tree_State="clean"
  [[ -z "$(git status --porcelain)" ]] || tree_State="uncommitted changes"

  remote_Info="$(remote "if [ -x '$G12_BINARY' ]; then sha256sum '$G12_BINARY' | cut -d' ' -f1; stat -c %y '$G12_BINARY' | cut -d. -f1; '$G12_BINARY' --version; else echo missing; fi")" \
    || fail "cannot reach $G12_ROOT_ALIAS over SSH. Check the alias in ~/.ssh/config and that g12 is up."

  printf 'javPc  %s  sha256 %s  built %s  (HEAD %s, %s)\n' \
    "$("$LOCAL_BINARY" --version)" "${local_Sha:0:16}" "$(stat -c %y "$LOCAL_BINARY" | cut -d. -f1)" \
    "$(git rev-parse --short HEAD)" "$tree_State"
  if [[ "$remote_Info" == "missing" ]]; then
    printf 'g12    no binary at %s\n' "$G12_BINARY"
    return
  fi
  remote_Sha="$(sed -n 1p <<< "$remote_Info")"
  printf 'g12    %s  sha256 %s  installed %s\n' \
    "$(sed -n 3p <<< "$remote_Info")" "${remote_Sha:0:16}" "$(sed -n 2p <<< "$remote_Info")"
  if [[ "$remote_Sha" == "$local_Sha" ]]; then
    echo "Same binary on both machines."
  else
    echo "The binaries differ: g12 has another build. just g12-install brings it up to date (only when asked)."
  fi
}

install_On_G12() {
  # g12 only receives committed code, so a binary can always be traced back to a commit.
  [[ -z "$(git status --porcelain)" ]] \
    || fail "refusing to install: the working tree has uncommitted changes. Commit them first, so g12 gets a build of a known commit."

  echo "Building and testing commit $(git rev-parse --short HEAD) on javPc ..."
  cargo build --release --locked
  cargo test --locked --quiet
  local local_Sha temporary
  local_Sha="$(sha_Of "$LOCAL_BINARY")"
  "$LOCAL_BINARY" --version >/dev/null || fail "the new build does not run on javPc: $LOCAL_BINARY --version failed."

  # Copy beside the target, then rename: on the same filesystem the swap is atomic,
  # so a run on g12 sees the old binary or the new one, never half a file.
  temporary="$(dirname "$G12_BINARY")/.compressor.new.$$"
  echo "Sending the binary to $G12_ROOT_ALIAS:$G12_BINARY ..."
  scp -q "${SSH_OPTIONS[@]}" "$LOCAL_BINARY" "$G12_ROOT_ALIAS:$temporary" \
    || fail "copy to $G12_ROOT_ALIAS:$temporary failed. The installed binary is unchanged."
  remote "chmod 755 '$temporary' && mv -f '$temporary' '$G12_BINARY'" \
    || { remote "rm -f '$temporary'" || true; fail "swap on g12 failed. The installed binary is unchanged; the temporary copy was removed."; }

  local remote_Sha
  remote_Sha="$(remote "sha256sum '$G12_BINARY' | cut -d' ' -f1")" || fail "installed, but cannot read the checksum on g12 to verify it."
  [[ "$remote_Sha" == "$local_Sha" ]] \
    || fail "verification failed: g12 has sha256 ${remote_Sha:0:16}, javPc built ${local_Sha:0:16}. Run just g12-install again."
  remote "'$G12_BINARY' --version" >/dev/null || fail "installed, but $G12_BINARY --version fails on g12. Check glibc and the CPU level (Setup/g12_Binary.md)."

  echo "Installed commit $(git rev-parse --short HEAD) on g12 and verified it."
  print_Status
}

case "${1:-}" in
  status) print_Status ;;
  install) install_On_G12 ;;
  *) fail "unknown mode '${1:-}'. Use just g12-status or just g12-install." ;;
esac
