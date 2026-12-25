#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
cd "$REPO_ROOT"
SERVER_APP="$(node -p "require('./product.json').serverApplicationName || 'code-server-oss'" 2>/dev/null || printf '%s' 'code-server-oss')"

printf '%s\n' '== Checkout =='
printf 'Root:       %s\n' "$REPO_ROOT"
printf 'Build root: %s\n' "$BUILD_ROOT"
printf 'HEAD: '
git rev-parse --short HEAD 2>/dev/null || printf '%s\n' 'not a Git checkout'
printf 'Server app: %s\n' "$SERVER_APP"

printf '\n%s\n' '== Local Gulp output (expected) =='
printf '%s\n' "$BUILD_ROOT/vscode-reh-web-darwin-arm64"
if [[ -d "$BUILD_ROOT/vscode-reh-web-darwin-arm64" ]]; then
  ls -ld "$BUILD_ROOT/vscode-reh-web-darwin-arm64"
  if [[ -d "$BUILD_ROOT/vscode-reh-web-darwin-arm64/bin" ]]; then
    ls -la "$BUILD_ROOT/vscode-reh-web-darwin-arm64/bin"
  fi
else
  printf '%s\n' 'Not present'
fi

printf '\n%s\n' '== CI-renamed output (optional) =='
printf '%s\n' "$BUILD_ROOT/vscode-server-darwin-arm64-web"
if [[ -d "$BUILD_ROOT/vscode-server-darwin-arm64-web" ]]; then
  ls -ld "$BUILD_ROOT/vscode-server-darwin-arm64-web"
  if [[ -d "$BUILD_ROOT/vscode-server-darwin-arm64-web/bin" ]]; then
    ls -la "$BUILD_ROOT/vscode-server-darwin-arm64-web/bin"
  fi
else
  printf '%s\n' 'Not present (normal for a local Gulp invocation; Azure CI performs the rename)'
fi

printf '\n%s\n' '== Candidate launchers in both output locations =='
for package_dir in \
  "$BUILD_ROOT/vscode-reh-web-darwin-arm64" \
  "$BUILD_ROOT/vscode-server-darwin-arm64-web" \
  "$REPO_ROOT/vscode-reh-web-darwin-arm64" \
  "$REPO_ROOT/vscode-server-darwin-arm64-web"; do
  if [[ -d "$package_dir" ]]; then
    find "$package_dir" -maxdepth 8 \( -type f -o -type l \) \
      \( -name "$SERVER_APP" -o -name 'code-server' -o -name 'code-server-oss' \) \
      -print 2>/dev/null | sort || true
  fi
done

printf '\n%s\n' '== Gulp packaging path evidence =='
if [[ -f build/gulpfile.reh.ts ]]; then
  grep -n -E 'BUILD_ROOT =|destinationFolderName|vscode-\$\{type\}|serverApplicationName|vscode-reh-web' build/gulpfile.reh.ts | tail -35 || true
else
  printf '%s\n' 'build/gulpfile.reh.ts not found in this checkout'
fi

printf '\n%s\n' 'Inspection complete. No source files were changed.'
