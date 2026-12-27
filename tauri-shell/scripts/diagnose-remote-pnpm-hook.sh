#!/usr/bin/env bash
set -uo pipefail
REPO_ROOT="$(cd "$(dirname "$BASH_SOURCE")/../.." && pwd)"
cd "$REPO_ROOT"
mkdir -p .build/tauri-diagnostics
LOG="$REPO_ROOT/.build/tauri-diagnostics/remote-pnpm-install.log"
PROBE_ROOT="$(mktemp -d "$(dirname "$REPO_ROOT")/.tauri-pnpmfile-worker-probes.XXXXXX")"

printf '%s\n' '== Runtime and package-manager identity =='
printf 'node executable: %s\n' "$(command -v node)"
node --version
corepack pnpm --version
node -p "'root packageManager=' + require('./package.json').packageManager"
node -p "'remote packageManager=' + require('./remote/package.json').packageManager"
printf 'probe workspace: %s\n' "$PROBE_ROOT"
df -P "$PROBE_ROOT" | tail -1

printf '\n%s\n' '== Direct remote pnpmfile hook smoke test (does not spawn the pnpm worker) =='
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
  printf 'Direct hook smoke test failed with exit code %s.\n' "$HOOK_STATUS" >&2
  exit "$HOOK_STATUS"
fi

# Exercise pnpm 12's NodeWorker with progressively closer pnpmfiles:
# CommonJS, minimal ESM, and ESM importing the real nativeBuildEnv.ts module.
# These fixtures are outside the VS Code workspace but on the same filesystem.
node - "$PROBE_ROOT" "$REPO_ROOT" <<'NODE'
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const probeRoot = process.argv[2];
const repoRoot = process.argv[3];
const nativeBuildModule = pathToFileURL(path.join(repoRoot, 'build/npm/pnpm/nativeBuildEnv.ts')).href;
const remoteRoot = path.join(repoRoot, 'remote');

function createProject(name, pnpmfileName, pnpmfileSource) {
  const dir = path.join(probeRoot, name);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify({
    name: 'tauri-pnpmfile-probe-' + name,
    version: '1.0.0',
    private: true,
    packageManager: 'pnpm@12.26.0',
  }, null, 2) + '\n');
  fs.writeFileSync(path.join(dir, 'pnpm-workspace.yaml'), 'packages: []\npnpmfile: ' + pnpmfileName + '\n');
  fs.writeFileSync(path.join(dir, pnpmfileName), pnpmfileSource);
}

const cjsSource = [
  "module.exports = {",
  "  hooks: {",
  "    updateConfig(config) {",
  "      return { ...config, extraEnv: { ...(config.extraEnv || {}), TAURI_PNPMFILE_WORKER_PROBE: 'commonjs' } };",
  "    },",
  "  },",
  "};",
].join('\n') + '\n';
const esmSource = [
  "export const hooks = {",
  "  updateConfig(config) {",
  "    return { ...config, extraEnv: { ...(config.extraEnv ?? {}), TAURI_PNPMFILE_WORKER_PROBE: 'esm' } };",
  "  },",
  "};",
].join('\n') + '\n';
const nativeBuildSource =
  'import { createNativeBuildHooks } from ' + JSON.stringify(nativeBuildModule) + ';\n' +
  'export const hooks = createNativeBuildHooks(' + JSON.stringify(remoteRoot) + ');\n';

createProject('commonjs', '.pnpmfile.cjs', cjsSource);
createProject('esm', '.pnpmfile.mjs', esmSource);
createProject('native-build-ts', '.pnpmfile.mjs', nativeBuildSource);
NODE
GENERATE_STATUS=$?
if [[ "$GENERATE_STATUS" -ne 0 ]]; then
  printf '[FAIL] Could not create isolated pnpm worker probes (exit %s).\n' "$GENERATE_STATUS" >&2
  exit "$GENERATE_STATUS"
fi

PROBE_FAILURES=0
run_worker_probe() {
  local name="$1"
  local description="$2"
  local probe_log="$PROBE_ROOT/$name.log"
  printf '\n== pnpm NodeWorker probe: %s ==\n' "$description"
  if (
    cd "$PROBE_ROOT/$name"
    corepack pnpm install --lockfile-only --ignore-scripts --reporter=append-only
  ) 2>&1 | tee "$probe_log"; then
    printf '[PASS] %s\n' "$description"
  else
    local status=$?
    PROBE_FAILURES=$((PROBE_FAILURES + 1))
    printf '[FAIL] %s (exit %s); log: %s\n' "$description" "$status" "$probe_log" >&2
  fi
}

run_worker_probe commonjs "minimal CommonJS pnpmfile worker"
run_worker_probe esm "minimal ESM pnpmfile worker"
run_worker_probe native-build-ts "ESM worker importing the real nativeBuildEnv.ts module"
printf '\nWorker probe failures: %s/3\n' "$PROBE_FAILURES"
printf 'Probe files and logs retained at: %s\n' "$PROBE_ROOT"

printf '\n%s\n' '== Full remote install with diagnostic output =='
set +e
(
  cd remote
  PNPM_CONFIG_FROZEN_LOCKFILE=true corepack pnpm install --reporter=append-only --loglevel=debug
) 2>&1 | tee "$LOG"
INSTALL_STATUS=$PIPESTATUS
set -e

printf '\nRemote install exit code: %s\nLog: %s\n' "$INSTALL_STATUS" "$LOG"
printf 'Worker probes: %s failure(s); files: %s\n' "$PROBE_FAILURES" "$PROBE_ROOT"
if [[ "$INSTALL_STATUS" -ne 0 ]]; then exit "$INSTALL_STATUS"; fi
if [[ "$PROBE_FAILURES" -ne 0 ]]; then exit 1; fi
