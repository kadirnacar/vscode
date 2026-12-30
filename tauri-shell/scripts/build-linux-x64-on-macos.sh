#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DOCKERFILE="$SCRIPT_DIR/../containers/linux-x64.Dockerfile"
IMAGE_NAME="code-tauri-linux-x64-builder:node-24.23.0"
IMAGE_LABEL="io.kadirnacar.tauri.linux-dockerfile-sha"
WORKSPACE_VOLUME="code-tauri-linux-workspace"
OUTPUT_DIR="$REPO_ROOT/.build/tauri-cross/linux-x64"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ "$(uname -s)" == "Darwin" ]] || fail "This entry point is for macOS. Linux builds run in its linux/amd64 Docker container."
command -v docker >/dev/null 2>&1 || fail "Docker Desktop/CLI is required. Install and start Docker Desktop first."
command -v shasum >/dev/null 2>&1 || fail "The macOS shasum utility is required."
docker info >/dev/null 2>&1 || fail "Docker is installed but its engine is not running."

if ! git -C "$REPO_ROOT" rev-parse --verify HEAD >/dev/null 2>&1; then
  fail "Could not determine the source checkout commit."
fi
SOURCE_COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD)"
if [[ -n "$(git -C "$REPO_ROOT" status --porcelain)" ]]; then
  printf '[WARN] Local working-tree changes and untracked files are included; BUILD_SOURCEVERSION remains HEAD=%s.\n' "$SOURCE_COMMIT" >&2
fi

DOCKERFILE_SHA="$(shasum -a 256 "$DOCKERFILE" | awk '{print $1}')"
CACHED_DOCKERFILE_SHA="$(docker image inspect --format "{{ index .Config.Labels \"$IMAGE_LABEL\" }}" "$IMAGE_NAME" 2>/dev/null || true)"

if [[ "$CACHED_DOCKERFILE_SHA" == "$DOCKERFILE_SHA" ]]; then
  printf '== Reusing cached Linux x64 builder image ==\n'
  printf 'Dockerfile SHA-256: %s\n' "$DOCKERFILE_SHA"
else
  printf '== Build/update Linux x64 Tauri builder image ==\n'
  docker build --platform linux/amd64 \
    --label "$IMAGE_LABEL=$DOCKERFILE_SHA" \
    -f "$DOCKERFILE" \
    -t "$IMAGE_NAME" \
    "$REPO_ROOT/tauri-shell"
fi

mkdir -p "$OUTPUT_DIR"
printf '\n== Reusing persistent Linux build workspace and caches ==\n'
printf 'Workspace volume: %s\n' "$WORKSPACE_VOLUME"
printf 'Cached pnpm store, Cargo registry/git, Node headers, Playwright downloads and build outputs are retained between runs.\n'

printf '\n== Build Linux x64 REH + Tauri packages in Linux container ==\n'
docker run --rm --platform linux/amd64 \
  -e BUILD_SOURCEVERSION="$SOURCE_COMMIT" \
  -e VSCODE_TAURI_LINUX_CONTAINER=1 \
  -v "$REPO_ROOT:/source:ro" \
  -v "$OUTPUT_DIR:/output" \
  -v "$WORKSPACE_VOLUME:/work" \
  -v code-tauri-linux-cargo-registry:/root/.cargo/registry \
  -v code-tauri-linux-cargo-git:/root/.cargo/git \
  -v code-tauri-linux-pnpm-store:/root/.local/share/pnpm/store \
  -v code-tauri-linux-root-cache:/root/.cache \
  -v code-tauri-linux-root-npm:/root/.npm \
  -v code-tauri-linux-nuget:/root/.nuget \
  "$IMAGE_NAME" \
  bash /source/tauri-shell/scripts/build-linux-x64-in-container.sh

printf '\n[PASS] Linux x64 package build finished inside linux/amd64.\n'
printf 'Artifacts: %s/bundle\n' "$OUTPUT_DIR"
