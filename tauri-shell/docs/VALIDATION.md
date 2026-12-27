# Validation and operator evidence

This file distinguishes verified source checks from build, signing, notarization and runtime acceptance. A PASS is never inferred from a later phase or from a successful compile alone.

## v0.0.109 source validation — 2026-12-28

The operator confirmed the following results against remote commit `c0099375b6f5b0013f5184a012f83149b018b8d0` on `feat/tauri-shell-clean-start`:

- `bash ./tauri-shell/scripts/validate-overlay.sh`: **PASS** — full static overlay validation, including the attribute-tolerant Rust test-facade visibility checks.
- `cargo fmt --check`: **PASS**.
- `cargo test`: **55 passed, 0 failed, 0 ignored**.

These results validate the v0.0.109 source/static and Rust unit-test baseline only. They do not establish that the full Web/REH build, production app/DMG build, Developer ID distribution signing, notarization, Gatekeeper assessment, clean-machine install or upgrade/rollback/uninstall acceptance has passed.

Last separately reported staged REH identity: commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23`, version `1.152.0`. Treat it as a reported staging snapshot, not proof that it matches a future Phase 5 source commit.

## Remote pnpm NodeWorker diagnostic — operator PASS (2026-12-28)

The operator reports that the following command completed successfully:

```bash
bash ./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh
```

The diagnostic script's successful exit requires the direct remote hook smoke test, all three isolated pnpm NodeWorker probes (CommonJS, minimal ESM and the ESM worker importing the real `build/npm/pnpm/nativeBuildEnv.ts` module), and the actual remote frozen-lockfile install to complete without error. The earlier `ERR_PNPM_PNPMFILE_FAIL / Broken pipe (os error 32)` did not reproduce in this run.

No pnpmfile hook, package-manager version, pinned Node version or lockfile workaround was introduced. The operator did not include the exact local `git rev-parse HEAD`, Node/pnpm output or probe log paths, so those identities are not inferred.

**Next dependency step:** run the root workspace install separately:

```bash
corepack pnpm install --frozen-lockfile
```

A successful remote install alone does not establish that root workspace install or Web/REH generation has passed.


## Root workspace frozen-lockfile install attempt — operator FAIL (2026-12-28)

The operator ran:

```bash
corepack pnpm install --frozen-lockfile
```

The root install entered `build/npm/postinstall.ts`, which reported `Running 2 native pnpm installs in parallel`. The `[build]` nested install completed (`Already up to date`); the `[remote]` nested install failed while executing `remote/.pnpmfile.mjs`, reporting `ERR_PNPM_PNPMFILE_FAIL`. The root command then exited through `ERR_PNPM_EXECUTOR_LIFECYCLE_SCRIPT_FAILED`. The supplied console excerpt truncates the inner pnpmfile exception, so it does not establish the underlying cause.

This result is **FAIL**, not a frozen-install acceptance pass. It does not contradict the earlier standalone remote diagnostic PASS: that diagnostic exercises the remote install outside the root `postinstall.ts` parallel native-install flow. The output identifies pinned pnpm `12.26.0`; the displayed `12.31.0` notice is only an update notification and does not authorize changing the repository pin. No hook or lockfile workaround is recorded.

**Next controlled experiment:** rerun the root install sequentially and explicitly pass frozen-lockfile mode to the nested installs:

```bash
VSCODE_SEQUENTIAL_NATIVE_INSTALLS=1 PNPM_CONFIG_FROZEN_LOCKFILE=true corepack pnpm install --frozen-lockfile
```

If it fails again, retain the complete output so the underlying hook exception can be inspected. Do not proceed to Web/REH compilation until the root install passes.

## Phase 5 production acceptance — not yet claimed

The following are implementation gates, not recorded PASS results:

- Frozen-lockfile root and remote installs.
- `compile-web`, Web/REH package generation and exact source/REH identity.
- Apple Silicon `.app` and `.dmg` build.
- Developer ID Application signing and hardened runtime.
- Separate app and DMG notarization/stapling validation.
- Strict codesign and Gatekeeper assessment for both artifacts.
- `hdiutil verify`, release manifest and SHA-256 checksums.
- Clean-machine installation without a checkout/sibling REH package.
- Upgrade, downgrade/rollback, uninstall and user-data preservation.

Run the complete strict pipeline on the operator's Apple Silicon Mac:

```bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
```

The pipeline intentionally fails early when Developer ID signing identity or a complete Apple notarization credential set is absent. Credentials must never be committed or printed.

## Evidence policy

Each new result must include the exact source commit, overlay version, staged REH commit/version, command, exit status and relevant log/artifact path. Runtime acceptance must identify the machine and OS version. Redact tokens, passwords, API-key values and other secrets from all pasted output.
