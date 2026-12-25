# Remote pnpm hook failure

The fork currently pins `pnpm@12.26.0` in the root and `remote/package.json`; the version printed
by Corepack should match those manifests. Do not upgrade pnpm independently to silence an error.

The root `postinstall` launches a second install in `remote/`. Its `.pnpmfile.mjs` imports
`build/npm/pnpm/nativeBuildEnv.ts` and creates an `updateConfig` hook from the `nativeBuild` settings
in `remote/package.json`. A failure reported specifically as `ERR_PNPM_PNPMFILE_FAIL` means that
remote's hook initialization/configuration failed; it is not evidence that the root lockfile itself
is corrupt.

Run from repository root:

```bash
./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh
```

The diagnostic does two separate checks:

1. Imports `remote/.pnpmfile.mjs` directly under the pinned Node runtime and invokes
   `hooks.updateConfig({})`. This separates a JavaScript/Node error in the hook from pnpm's hook
   worker/IPC path.
2. Runs the remote install with append-only debug logging and
   `PNPM_CONFIG_FROZEN_LOCKFILE=true`, writing output to
   `.build/tauri-diagnostics/remote-pnpm-install.log` without allowing lockfile updates.

Interpretation:

- If the direct hook test fails, share the exception and stack trace. Do not edit
  `remote/.pnpmfile.mjs` or `nativeBuildEnv.ts` as a workaround before identifying the exact cause.
- If direct hook execution passes but pnpm still fails, share the full remote install log; that
  points to pnpm's hook runner or its process environment rather than the hook's core function.
- Do not run the VS Code Gulp packaging task until `corepack pnpm install --frozen-lockfile`
  completes successfully.

No pnpm version, workspace configuration, lockfile or upstream VS Code source file is changed by
this diagnostic script.
