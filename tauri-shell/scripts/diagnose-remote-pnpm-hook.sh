#!/usr/bin/env bash
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

mkdir -p .build/tauri-diagnostics
LOG="$REPO_ROOT/.build/tauri-diagnostics/remote-pnpm-install.log"

printf '%s\n' '== Version pins =='
node --version
corepack pnpm --version
node -p "'root packageManager=' + require('./package.json').packageManager"
node -p "'remote packageManager=' + require('./remote/package.json').packageManager"

printf '\n%s\n' '== Direct remote pnpmfile hook smoke test =='
node --input-type=module <<'NODE'
import { hooks } from './remote/.pnpmfile.mjs';
const result = hooks.updateConfig({});
console.log(JSON.stringify({
  hookType: typeof hooks.updateConfig,
  extraEnvKeys: Object.keys(result.extraEnv ?? {}).sort(),
  runtime: result.extraEnv?.npm_config_runtime,
  target: result.extraEnv?.npm_config_target,
  disturl: result.extraEnv?.npm_config_disturl,
}, null, 2));
NODE
HOOK_STATUS=$?
if [[ "$HOOK_STATUS" -ne 0 ]]; then
  printf 'Direct hook smoke test failed with exit code %s. Stop here and share this output.\n' "$HOOK_STATUS" >&2
  exit "$HOOK_STATUS"
fi

printf '\n%s\n' '== Remote install with full diagnostic output =='
set +e
(
  cd remote
  PNPM_CONFIG_FROZEN_LOCKFILE=true corepack pnpm install --reporter=append-only --loglevel=debug
) 2>&1 | tee "$LOG"
INSTALL_STATUS=${PIPESTATUS[0]}
set -e

printf '\nRemote install exit code: %s\nLog: %s\n' "$INSTALL_STATUS" "$LOG"
exit "$INSTALL_STATUS"
