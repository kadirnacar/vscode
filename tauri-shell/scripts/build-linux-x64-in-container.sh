#!/usr/bin/env bash
set -euo pipefail

[[ "${VSCODE_TAURI_LINUX_CONTAINER:-0}" == "1" ]] || {
  printf 'ERROR: This script must run inside build-linux-x64-on-macos.sh.\n' >&2
  exit 2
}

mkdir -p /work/repo /output
rm -rf /work/repo/*
tar -C /source \
  --exclude='./.git' \
  --exclude='./.build' \
  --exclude='./.build/*' \
  --exclude='node_modules' \
  --exclude='*/node_modules' \
  --exclude='*/node_modules/*' \
  --exclude='./tauri-shell/src-tauri/target' \
  --exclude='./tauri-shell/.build' \
  -cf - . | tar -C /work/repo -xf -

cd /work/repo
export BUILD_SOURCEVERSION="${BUILD_SOURCEVERSION:?BUILD_SOURCEVERSION is required}"

printf '== Install Linux-native VS Code workspace dependencies ==\n'
corepack pnpm install --frozen-lockfile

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
