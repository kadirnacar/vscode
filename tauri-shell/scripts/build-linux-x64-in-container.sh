#!/usr/bin/env bash
set -euo pipefail

[[ "${VSCODE_TAURI_LINUX_CONTAINER:-0}" == "1" ]] || {
  printf 'ERROR: This script must run inside build-linux-x64-on-macos.sh.\n' >&2
  exit 2
}

mkdir -p /work/repo /output

printf '== Synchronize source into persistent workspace ==\n'
rsync -a --delete \
  --exclude='/.git/' \
  --exclude='/.build/' \
  --exclude='/node_modules/' \
  --exclude='**/node_modules/' \
  --exclude='/tauri-shell/src-tauri/target/' \
  --exclude='/tauri-shell/src-tauri/resources/vscode-server-web/' \
  /source/ /work/repo/

cd /work/repo
export BUILD_SOURCEVERSION="${BUILD_SOURCEVERSION:?BUILD_SOURCEVERSION is required}"

DEPENDENCY_MARKER="/work/.tauri-linux-dependency-fingerprint"
DEPENDENCY_INPUT_HASHES="$(
  find . \
    -type d \( -name .git -o -name node_modules -o -name target -o -name .build \) -prune -o \
    -type f \( -name package.json -o -name pnpm-lock.yaml -o -name pnpm-workspace.yaml -o -name .pnpmfile.mjs -o -name .nvmrc \) -print0 \
    | LC_ALL=C sort -z \
    | xargs -0 -r sha256sum
)"
DEPENDENCY_FINGERPRINT="$(
  {
    printf 'node=%s\n' "$(node --version)"
    printf 'pnpm=%s\n' "$(corepack pnpm --version)"
    printf '%s\n' "$DEPENDENCY_INPUT_HASHES"
  } | sha256sum | awk '{print $1}'
)"

if [[ -f "$DEPENDENCY_MARKER" ]] \
  && [[ "$(cat "$DEPENDENCY_MARKER")" == "$DEPENDENCY_FINGERPRINT" ]] \
  && [[ -f node_modules/gulp/bin/gulp.js ]] \
  && [[ -d remote/node_modules ]]; then
  printf '\n[CACHE] VS Code pnpm dependencies are already installed for this lockfile fingerprint. Skipping pnpm install.\n'
else
  printf '\n== Install/update Linux-native VS Code workspace dependencies ==\n'
  corepack pnpm install --frozen-lockfile
  temporary_marker="$DEPENDENCY_MARKER.tmp"
  printf '%s\n' "$DEPENDENCY_FINGERPRINT" > "$temporary_marker"
  mv "$temporary_marker" "$DEPENDENCY_MARKER"
  printf '[CACHE] Dependency fingerprint recorded for subsequent runs.\n'
fi

printf '\n== Build Linux x64 REH web runtime ==\n'
./tauri-shell/scripts/build-server-linux-x64.sh

printf '\n== Stage Linux x64 REH package ==\n'
VSCODE_TAURI_TARGET=linux-x64 ./tauri-shell/scripts/copy-server-bundle.sh

printf '\n== Build Linux x64 Tauri deb + AppImage ==\n'
cd tauri-shell/src-tauri
cargo tauri build \
  --target x86_64-unknown-linux-gnu \
  --config tauri.linux.conf.json

printf '\n== Export Linux x64 artifacts ==\n'
rm -rf /output/bundle /output/staged-server
mkdir -p /output
cp -a target/x86_64-unknown-linux-gnu/release/bundle /output/bundle
cp -a resources/vscode-server-web /output/staged-server
cat > /output/build-info.txt <<EOF
source_commit=${BUILD_SOURCEVERSION}
reh_commit=$(python3 -c 'import json; print(json.load(open("resources/vscode-server-web/product.json"))["commit"])')
reh_version=$(python3 -c 'import json; print(json.load(open("resources/vscode-server-web/product.json"))["version"])')
target=x86_64-unknown-linux-gnu
container_base=ubuntu-22.04-linux-amd64
EOF

printf '[PASS] Linux package artifacts exported to /output.\n'
