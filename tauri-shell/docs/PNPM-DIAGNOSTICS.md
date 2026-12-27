# Remote pnpm hook failure

The fork currently pins pnpm 12.26.0 in the root and remote/package.json; the version printed
by Corepack should match those manifests. Do not upgrade pnpm independently to silence an error.

The root postinstall launches a second install in remote/. Its .pnpmfile.mjs imports
build/npm/pnpm/nativeBuildEnv.ts and creates an updateConfig hook from the nativeBuild settings
in remote/package.json.

The operator's current evidence separates the ordinary hook function from pnpm's worker path:

- Directly importing remote/.pnpmfile.mjs under Node 24.23.0 and calling
  hooks.updateConfig({}) succeeds, returning the expected Node 24.23.0 native-build settings.
- The independent remote install still fails with ERR_PNPM_PNPMFILE_FAIL and
  Broken pipe (os error 32), even when the root's two native installs are serialized.
- In pnpm 12.26.0, HookError::Execution wraps failures writing a request to the Node worker's
  stdin. A broken pipe at this boundary means the worker process closed before accepting the
  request; it is not proof that updateConfig itself threw.

The strict runner therefore uses the upstream default install scheduling again. Serializing the
build and remote roots did not resolve the failure and is not retained as a workaround.

Run the expanded diagnostic from the repository root:

```bash
./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh
```

The script runs three minimal pnpm installs outside the VS Code workspace, but on the same volume:

1. A CommonJS pnpmfile with a tiny synchronous updateConfig hook.
2. A minimal ESM pnpmfile with the same hook.
3. An ESM pnpmfile that imports the repository's real nativeBuildEnv.ts and creates the same
   remote native-build hook.

Each probe uses pnpm 12.26.0, --lockfile-only, and --ignore-scripts; it tests pnpm's own
NodeWorker without installing project dependencies or running native build scripts. The probe
workspace and per-probe logs are retained beside the checkout under
.tauri-pnpmfile-worker-probes.*. The script then retries the actual remote install with
append-only debug output at .build/tauri-diagnostics/remote-pnpm-install.log.

Interpret the result matrix as follows:

- CommonJS fails: the pnpm NodeWorker process/IPC fails independently of this repository's
  ESM and TypeScript hook code.
- CommonJS passes, ESM fails: investigate pnpm's ESM pnpmfile loading path.
- CommonJS and ESM pass, native-build-ts fails: investigate Node 24 TypeScript module loading or
  the imported nativeBuildEnv.ts module.
- All three pass, actual remote install fails: the failure depends on the real remote workspace,
  its process environment, or the larger dependency/lockfile resolution path.

Do not remove or alter remote/.pnpmfile.mjs, bypass the hook, change Node/pnpm pins, or regenerate
lockfiles before the probe result identifies the failing boundary. Do not run the VS Code Gulp
packaging task until corepack pnpm install --frozen-lockfile completes successfully.

No package version, workspace configuration, lockfile, pnpm implementation, or upstream VS Code
source file is changed by this diagnostic script.