#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DOCKERFILE="$SCRIPT_DIR/../containers/linux-x64.Dockerfile"
IMAGE_NAME="code-tauri-linux-x64-builder:node-24.23.0"
OUTPUT_DIR="$REPO_ROOT/.build/tauri-cross/linux-x64"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ "$(uname -s)" == "Darwin" ]] || fail "This entry point is for macOS. Linux builds run in its linux/amd64 Docker container."
command -v docker >/dev/null 2>&1 || fail "Docker Desktop/CLI is required. Install and start Docker Desktop first."
docker info >/dev/null 2>&1 || fail "Docker is installed but its engine is not running."

if ! git -C "$REPO_ROOT" rev-parse --verify HEAD >/dev/null 2>&1; then
  fail "Could not determine the source checkout commit."
fi
SOURCE_COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD)"
if [[ -n "$(git -C "$REPO_ROOT" status --porcelain --untracked-files=no)" ]]; then
  printf '[WARN] Tracked working-tree changes will be included; BUILD_SOURCEVERSION remains HEAD=%s.\n' "$SOURCE_COMMIT" >&2
fi

mkdir -p "$OUTPUT_DIR"
printf '== Build Linux x64 Tauri builder image ==\n'
docker build --platform linux/amd64 -f "$DOCKERFILE" -t "$IMAGE_NAME" "$REPO_ROOT/tauri-shell"

printf '\n== Build Linux x64 REH + Tauri packages in Linux container ==\n'
docker run --rm --platform linux/amd64 \
  -e BUILD_SOURCEVERSION="$SOURCE_COMMIT" \
  -e VSCODE_TAURI_LINUX_CONTAINER=1 \
  -v "$REPO_ROOT:/source:ro" \
  -v "$OUTPUT_DIR:/output" \
  -v code-tauri-linux-cargo-registry:/root/.cargo/registry \
  -v code-tauri-linux-cargo-git:/root/.cargo/git \
  -v code-tauri-linux-rustup:/root/.rustup \
  -v code-tauri-linux-pnpm-store:/root/.local/share/pnpm/store \
  "$IMAGE_NAME" \
  bash /source/tauri-shell/scripts/build-linux-x64-in-container.sh

printf '\n[PASS] Linux x64 package build finished inside linux/amd64.\n'
printf 'Artifacts: %s/bundle\n' "$OUTPUT_DIR"
