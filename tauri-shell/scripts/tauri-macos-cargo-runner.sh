#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SIGNING_RUNNER="$SCRIPT_DIR/sign-macos-dev-binary.sh"
[[ -x "$SIGNING_RUNNER" ]] || { printf '[FAIL] macOS signing runner is missing: %s\n' "$SIGNING_RUNNER" >&2; exit 2; }

# Tauri invokes this wrapper as: <runner> run|build [cargo arguments...].
# Keep production builds unchanged; only cargo run receives the stable signer.
if [[ "${1:-}" != "run" ]]; then
  exec cargo "$@"
fi
shift

target_triple="$(rustc -vV | sed -n 's/^host: //p')"
args=("$@")
for ((index = 0; index < ${#args[@]}; index++)); do
  case "${args[$index]}" in
    --target)
      if (( index + 1 < ${#args[@]} )); then target_triple="${args[$((index + 1))]}"; fi
      ;;
    --target=*) target_triple="${args[$index]#--target=}";;
    --) break;;
  esac
done

case "$target_triple" in
  *-apple-darwin) ;;
  *) printf '[FAIL] Stable Keychain signing runner only supports macOS targets; received %s.\n' "$target_triple" >&2; exit 2;;
esac
target_key="$(printf '%s' "$target_triple" | tr '[:lower:]-' '[:upper:]_')"
runner_variable="CARGO_TARGET_${target_key}_RUNNER"
export "$runner_variable=$SIGNING_RUNNER"
exec cargo run "$@"
