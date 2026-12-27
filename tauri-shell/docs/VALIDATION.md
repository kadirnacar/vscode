# Validation and operator evidence

This file distinguishes verified source checks from build, signing, notarization and runtime acceptance. A PASS is never inferred from a later phase or from a successful compile alone.

## App-only uninstall/reinstall — operator FULL PASS (2026-12-28)

The operator explicitly confirms the complete app-only uninstall/reinstall acceptance step passed, including post-reinstall profile/application behavior and use of the existing secret-backed functionality. Command-level evidence:

- Fresh Application Support snapshot: `~/Code-Tauri-app-only-20261228-020910`.
- Pre-removal dry run: installed baseline and archived backup discovered; Keychain reported **2 indexed entries plus the index item**.
- Removed only `~/Applications/Code - OSS (Tauri).app`; shell assertion confirmed the exact bundle path no longer existed.
- Reinstalled from `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app` using `ditto`.
- `codesign --verify --deep --strict --verbose=2` PASS: app valid on disk and satisfies its Designated Requirement.
- Post-reinstall dry run: installed app and backup remained discoverable; Keychain again reported **2 indexed entries plus the index item**.

No destructive reset was run and no secret values were exposed. App-only uninstall/reinstall, signature verification, Keychain inventory continuity and operator-confirmed post-reinstall application/profile/secret-backed behavior are accepted as FULL PASS. A distinguishable later app build is still required for true version upgrade/rollback.

## Same-Mac baseline app-bundle installation — operator PASS (2026-12-28)

After the current Ad-Hoc app bundle and Application Support data were backed up, the operator reran the read-only command:

```bash
bash ./tauri-shell/scripts/reset-macos-first-run.sh
```

The dry run reports these app bundle paths:

- `~/Applications/Code - OSS (Tauri).app` — intended per-user baseline installation.
- `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app` — preserved backup copy. The helper also discovers this `.app` inside the backup directory; it is not a second active installation.

The first baseline dry run found no index. A later read-only dry run now reports **2 app-specific indexed Keychain entries plus the index item**. The installed bundle and backup paths remain discoverable. This establishes a non-empty SecretStorage baseline but does not establish post-removal continuity or the app's ability to use the entries after reinstall. Verify settings/theme, workspaces/recent projects, extensions, REH startup and in-app GitHub/secret-backed behavior separately. The dry run made no changes and no secret values were exposed.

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

**Subsequent root-install result — operator PASS (2026-12-28):** the operator re-ran `corepack pnpm install --frozen-lockfile` and reported successful completion using pnpm `12.26.0`. Output confirms the supply-chain lockfile check passed, three project scripts completed (`. postinstall`, `. preinstall` and `extensions/copilot postinstall`), and the lockfile was up to date with resolution skipped. The earlier root postinstall failure did not reproduce. The output does not say whether `VSCODE_SEQUENTIAL_NATIVE_INSTALLS` was set; no claim is made about that. It also does not include `git status`/`git diff`, so a separate working-tree lockfile diff is not asserted.

**Next dependency/build step:** run the ordered macOS Web/REH build and staging commands from the exact checkout:

```bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
```

The first script applies the Tauri Workbench patchers, runs `compile-web`, packages the macOS ARM64 REH server, verifies browser entrypoints and runs the launcher smoke test. Inspect `git diff` after the patcher stage as the script requests. The second script copies the package into Tauri resources and validates source/staged product identity.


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

## macOS Web/REH package verification and staging — operator PASS (2026-12-28)

The operator reports running both commands:

```bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
```

The supplied output confirms:

- 20 browser extension entrypoints passed verification.
- Both required TypeScript web assets passed: `extensions/typescript-language-features/dist/browser/extension.js` and `extensions/typescript-language-features/dist/browser/typescript/tsserver.web.js`.
- The complete REH package was copied to `tauri-shell/src-tauri/resources/vscode-server-web`; the staging command reported 4,354 files.
- Source and staged `product.json` identity matched: commit `4c4de530fa87e6f7391c3e7e89d96ed4446bbfaa`, version `1.152.0`.
- The staged launcher is `bin/code-server-oss` and is present/executable.

The supplied excerpt does not include the full `compile-web` and REH Gulp completion output or the build script's explicit `[PASS] Server launcher smoke check` line. Those individual assertions are not inferred from the staging result; retain/check the complete build log. The operator has also not supplied the Workbench patcher `git diff`, Node/pnpm versions for this build, or a local `git status`/lockfile diff.

**Source identity alignment before release:** the REH product commit is `4c4de530...`, while the remote branch at the time of evidence review was `e4f9edc...`. GitHub comparison confirms the seven intervening commits changed only `tauri-shell` roadmap, plan, validation, changelog, README and overlay-version documentation; no runtime/build source files changed. Nevertheless, the final release gate requires exact checkout/REH identity. Pull the latest overlay documentation commit and rebuild/restage from that exact checkout before producing the `.app` and `.dmg`.

## Repeat Web/REH build and staging — operator PASS (2026-12-28)

The operator confirms both commands completed successfully again after updating the checkout:

```bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
```

The confirmation did not include the new checkout SHA, staged REH `product.json` commit/version, file count, or full build log. Therefore the latest exact identity and individual build-step summaries are not inferred. The production pipeline reruns both commands and checks source, staged and embedded REH identity against the exact checkout HEAD it captures before creating release artifacts.

## Production `.app`/`.dmg` pipeline — ready to run, no artifact PASS yet

Run on Apple Silicon macOS with the exact expected branch, pinned Node/pnpm, a valid Developer ID Application certificate selected through `APPLE_SIGNING_IDENTITY`, and one complete notarization tuple:

- API key: `APPLE_API_KEY`, `APPLE_API_ISSUER`, readable `APPLE_API_KEY_PATH`; or
- Apple ID: `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`.

Then run:

```bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
```

The script installs frozen-lockfile dependencies; validates and rebuilds/stages Web/REH; checks exact checkout/package identity; runs the configured Rust, TypeScript, browser, desktop, remote, web and Agent Host test gates without skip flags; builds `.app` and `.dmg` for `aarch64-apple-darwin`; verifies the embedded REH bundle; signs/notarizes the app through Tauri; separately signs, submits, staples and validates the DMG; then checks codesign, Gatekeeper, stapler, `hdiutil` integrity and writes the release manifest plus SHA-256 files. It stops at the first failure and records logs under `.build/tauri-full-validation/<timestamp>/`.

Do not paste credential values into chat or logs. Never report production artifacts as accepted until the full pipeline ends with `[PASS] STRICT NO-SKIP VALIDATION COMPLETE` and prints the artifact/manifest paths.

## macOS production signing preflight — operator BLOCKED (2026-12-28)

The operator verified the checkout before release preparation:

- `git status --short` and `git diff` produced no output (clean worktree at that check).
- `git pull --ff-only` returned `Already up to date`.
- Checkout HEAD was `0847c30e213ec3cb3fd624f3ab0e33ffbfdb7661`.

The operator ran:

```bash
security find-identity -v -p codesigning
```

The only valid identity listed was `Apple Development: ... (3LV8HNZYMF)`. No `Developer ID Application` identity was present, so the production signing preflight is **BLOCKED**. Do not run `validate-all-macos-no-skip.sh` until a valid Developer ID Application identity is installed and selected via `APPLE_SIGNING_IDENTITY`.

The existence of a complete Apple notarization credential tuple was not checked/reported in this output. The runner also requires either `APPLE_API_KEY`, `APPLE_API_ISSUER`, readable `APPLE_API_KEY_PATH`, or the complete `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` tuple. Check presence locally through the runner; never print or share the values.

To create the required certificate, an authorized Apple Developer account member must use Certificates, Identifiers & Profiles → Certificates → + → Developer ID → Developer ID Application, create the CSR, download the issued `.cer`, and install it into the Mac's Keychain. Apple's current account help says this action requires the Account Holder role; cloud-managed Developer ID access has a separate admin-role route. See the [Apple Developer ID certificate instructions](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/).

After installation, verify that `security find-identity -v -p codesigning` lists a valid `Developer ID Application: ...` identity, then set `APPLE_SIGNING_IDENTITY` to the exact displayed identity and run the strict pipeline.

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

## Local Ad-Hoc app/DMG build attempt — Rust compile FAIL and source correction (2026-12-28)

The operator selected a local Tauri Ad-Hoc build, explicitly skipping Apple Developer account registration, Developer ID, App Store Connect API credentials and notarization. The attempted command used `cargo tauri build --target aarch64-apple-darwin --bundles app,dmg --config '{"bundle":{"macOS":{"signingIdentity":"-"}}}'` with Apple credential environment variables unset.

The command reached Rust crate compilation but stopped before producing either artifact. Compiler output:

```text
error[E0599]: no method named `current_workbench_url` found for struct `State<'_, ServerProcess>`
  --> src/commands/external_url.rs:29:14
```

Root cause: `ServerProcess::current_workbench_url()` existed in `src/server/runtime/process.rs` but was guarded by `#[cfg(test)]`, while the production `open_external_url` command calls it. This made the accessor available to unit tests but absent from normal application builds.

**Correction committed:** removed the `#[cfg(test)]` guard from the existing read-only accessor in commit `11e4efd32a58d12aab49e48fc74346a954936cdb`. Its mutex-protected clone/error behavior is unchanged. At the time of that correction, a local compile was still pending; the operator subsequently reran the build successfully and completed app/DMG integrity verification, as recorded in the following PASS section. The initial compile failure is retained here as historical evidence and is no longer the current build status.

Ad-Hoc signing deliberately does not satisfy the separate Developer ID/notarized public-production release gate. The strict `validate-all-macos-no-skip.sh` runner remains for that optional future distribution path and must not be used for the current no-Apple-credentials request.
## Local Ad-Hoc macOS `.app` and `.dmg` — operator PASS (2026-12-28)

After pulling the source correction that made `ServerProcess::current_workbench_url()` available to normal application builds, the operator reran the Ad-Hoc Tauri packaging command for `aarch64-apple-darwin` with `signingIdentity: "-"` and all Apple signing/notarization environment variables unset. The Rust release build completed and Tauri produced both bundles:

- App: `tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app` — 631.97 MiB.
- DMG: `tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/Code - OSS (Tauri)_0.1.0_aarch64.dmg` — 213.47 MiB.

The app bundle verifier reported **PASS** for:

- Tauri app executable architecture `arm64`.
- Embedded REH Node runtime architecture `arm64`.
- Packaged REH identity matching the staged source: commit `bb6ed63043820c08c9860949e8ee234c83681cec`, version `1.152.0`.
- Required executable launcher `bin/code-server-oss` and `node`, server file `out/server-main.js`, and `node_modules`/`extensions` directories.
- All 20 declared browser extension entrypoints and both required TypeScript browser assets.

The operator then reported:

- `codesign --verify --deep --strict --verbose=2 "$APP"`: **PASS**, app valid on disk and satisfies its Designated Requirement.
- `hdiutil verify "$DMG"`: **PASS**, checksum VALID.
- DMG SHA-256: `eb0ce4c3c5c1189563b682d08bad987a31dcb2c7944c404a3023086961d3bf21`.

Tauri printed `Warn skipping app notarization` because no Apple ID/API notarization variables were configured. This is expected and consistent with the operator's explicit request. The result is accepted as a local Ad-Hoc app/DMG build and bundle-integrity PASS only; no Developer ID signing, notarization, Gatekeeper distribution acceptance, or public production-release PASS is claimed.

The operator did not provide the exact source checkout SHA, app-bundle SHA-256, Node/pnpm/Rust/Tauri version details, or a launch/runtime smoke-test result. Those values and the remaining runtime/clean-machine lifecycle checks are not inferred.
## Local macOS Ad-Hoc runtime acceptance — operator PASS (2026-12-28)

After generating and verifying the local Ad-Hoc `.app` and `.dmg`, the operator opened the `.app` on macOS and confirmed PASS for all three runtime checks:

1. The Workbench loaded normally and the REH server started.
2. The application used the embedded `Contents/Resources/resources/vscode-server-web/` package.
3. Folder opening and ordinary editor/terminal use succeeded.

The operator explicitly reports: **macOS application runtime acceptance PASS**. This closes the local development-Mac runtime smoke test for the generated Ad-Hoc build. The supplied confirmation does not include OS version, app launch logs, or a new app/source hash; those are not inferred.

This runtime PASS does not establish clean-machine installation, update/upgrade, downgrade/rollback, uninstall/data-retention behavior, Developer ID distribution signing, notarization or Gatekeeper acceptance. Those remain separate acceptance gates.
## Phase 5.4 scope decision — clean-Mac test skipped (2026-12-28)

The operator explicitly directed that the separate clean Apple Silicon Mac installation test be skipped for the current local Ad-Hoc package. It is recorded as **SKIPPED by operator decision**, not PASS. This does not change the development-Mac runtime PASS already recorded and does not waive clean-machine acceptance for a future notarized public-production release.

The next active acceptance task is same-Mac upgrade, app-binary rollback and app-only uninstall/reinstall while preserving app-owned user data and Keychain-backed extension secrets. Verified data locations:

- `~/Library/Application Support/com.kadirnacar.code-tauri/` contains `user-data`, `extensions`, `server-data`, logs, persistent connection token/port and runtime/window lease state.
- macOS Keychain service `com.kadirnacar.code-tauri.vscode-secrets` stores extension secrets outside Application Support; account `__vscode_secret_storage_index_v1__` indexes the service's entries.

A dedicated safe runbook was added at `docs/MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md`. Its first action is the read-only `bash ./tauri-shell/scripts/reset-macos-first-run.sh` dry run after Cmd+Q; do not use `--execute`. Upgrade/rollback/app-only uninstall must preserve the Application Support directory and dedicated Keychain entries. Full purge is a separate destructive operation, not part of this acceptance.
## Phase 5.4 lifecycle dry-run preflight — operator PASS (2026-12-28)

The operator ran `bash ./tauri-shell/scripts/reset-macos-first-run.sh` in its default dry-run mode. The script explicitly reported that no files, app bundles or Keychain items were changed.

Observed paths:

- Existing app-owned profile: `~/Library/Application Support/com.kadirnacar.code-tauri/`.
- Existing app cache: `~/Library/Caches/com.kadirnacar.code-tauri/`.
- Existing app preferences: `~/Library/Preferences/com.kadirnacar.code-tauri.plist`.
- Existing WebKit state: `~/Library/WebKit/com.kadirnacar.code-tauri/`.
- Installed app bundles: none found in the script's standard application-bundle discovery roots.
- Dedicated extension secret index under `com.kadirnacar.code-tauri.vscode-secrets`: not found.

The dry run did not find an installed `.app` in its standard discovery locations; the exact path used for the earlier runtime PASS was not supplied, so that launch path is left unspecified. A genuine upgrade-from-installed-app test cannot begin because no prior installed bundle was discovered. The current artifact must first be installed into `~/Applications` as a baseline after a private backup of the existing Application Support tree and current bundle. This first install is not an upgrade.

No app-specific Keychain index means there are no indexed entries in that dedicated SecretStorage service to use as a preservation baseline. It does not prove GitHub authentication is absent or that all auth state is absent; test in-app sign-in separately. If a real secret is created through the app and the index appears, verify it remains accessible after a subsequent app replacement without ever displaying the secret value.

The safe installation procedure is in `docs/MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md`. True upgrade/rollback requires a distinguishable later app build; app-only uninstall/reinstall and profile-preservation checks remain pending.

## Non-empty app-specific Keychain baseline — operator PASS (2026-12-28)

The operator reran `bash ./tauri-shell/scripts/reset-macos-first-run.sh` in read-only dry-run mode. Output: **2 indexed entries plus the index item** under the app-specific Keychain service `com.kadirnacar.code-tauri.vscode-secrets`. It continues to discover the intended `~/Applications/Code - OSS (Tauri).app` and the archived `AdHoc-Baseline.app` backup. No files, bundles or Keychain items were changed. No secret values were shared. This is a non-empty Keychain inventory baseline, not yet continuity PASS: app-only uninstall/reinstall and successful use by the reinstalled app remain to be tested.
