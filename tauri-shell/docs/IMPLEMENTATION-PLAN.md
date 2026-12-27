# Phase 5 implementation plan and release acceptance

This document is the detailed execution checklist for the active production-release phase. The only active roadmap sequence is Phase 5 → Phase 6 → Phase 7; Phase 4 security/privacy review is cancelled and removed, not pending or deferred. See `../ROADMAP.md` for authoritative phase sequencing.

## Phase 5 — Production packaging and release

### P5.1 — Resolve the frozen-lockfile pnpm NodeWorker blocker

- [ ] Record `node --version`, Corepack pnpm version, root/remote packageManager fields and the exact checkout commit.
- [x] Run `./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh`; operator reports successful completion.
- [x] Exercise the isolated CommonJS worker, minimal ESM worker and ESM worker importing the real `build/npm/pnpm/nativeBuildEnv.ts` module; the diagnostic script returned success.
- [x] The diagnostic's real remote frozen-lockfile install completed successfully. The earlier Broken pipe failure did not reproduce in that isolated run; no pnpm hook, pinned version or lockfile workaround was applied.
- [x] Record the first root `corepack pnpm install --frozen-lockfile` attempt as **FAIL** in the parallel `postinstall.ts` native-install path (`build` completed; nested `remote/.pnpmfile.mjs` hook failed). The full inner exception was not available.
- [x] Re-run `corepack pnpm install --frozen-lockfile`; operator reports **PASS** with pnpm `12.26.0`, all three project scripts completed, supply-chain lockfile checks passed and lockfile resolution skipped as up to date. The operator did not specify whether sequential mode was enabled; do not infer why the earlier failure did not recur.

**Current state:** isolated remote diagnostic matrix, standalone remote frozen-lockfile install and subsequent root `corepack pnpm install --frozen-lockfile` all report PASS (operator-reported, 2026-12-28). The earlier root `postinstall.ts`/remote hook failure did not recur. The latest root output reports all three project scripts completed and the lockfile was already up to date; the operator did not specify sequential mode and no root cause is inferred. **Next:** build the exact Web/REH runtime and stage it. **Acceptance:** root and remote installs exit zero, lockfiles remain unchanged, and the built/staged REH identity matches the exact source checkout.

### P5.2 — Build and stage the exact Web/REH runtime

- [ ] Run overlay/static validation and the Rust format/unit-test checks.
- [x] Operator ran `./tauri-shell/scripts/build-web-runtime-macos-arm64.sh`; supplied output verifies 20 browser entrypoints and both required TypeScript web assets. The excerpt omits the `compile-web`/Gulp completion summaries and explicit launcher `--help` PASS line; retain the complete log to close those individual assertions.
- [x] Operator ran `./tauri-shell/scripts/copy-server-bundle.sh`; 4,354 files were staged into Tauri resources and source/destination `product.json` identity matched at commit `4c4de530fa87e6f7391c3e7e89d96ed4446bbfaa`, version `1.152.0`. The staged `bin/code-server-oss` launcher is present and executable.
- [ ] Inspect and record the Tauri Workbench patcher changes in `git diff`.
- [x] Operator confirms a second Web/REH build and staging run passed after updating the checkout; exact checkout SHA, new REH commit/version and complete logs were not included.
- [ ] Run `./tauri-shell/scripts/validate-all-macos-no-skip.sh`; it repeats build/staging and asserts the staged and embedded REH commit matches its captured checkout HEAD before producing release bundles.
- [ ] Retain exact repository commit, REH commit/version, Node/pnpm versions and full strict-pipeline logs.

**Acceptance:** the staged REH server is built from the exact checkout commit, complete and identity-matched; no stale sibling package is selected.

### P5.3 — Build the Apple Silicon app and DMG

**Immediate local artifact mode (operator-selected, 2026-12-28): Ad-Hoc signing.** The operator explicitly does not want Apple Developer account registration, a Developer ID certificate, App Store Connect API credentials or notarization for this build. Use a temporary Tauri CLI config override with `signingIdentity: "-"`; no tracked configuration file is changed. This creates local/test artifacts only. Ad-Hoc signing does not establish Developer ID distribution trust, notarization or broad Gatekeeper acceptance, and it does not satisfy the Phase 5 public-release exit gate.

From the repository root, run:

```bash
cd tauri-shell/src-tauri

env \
  -u APPLE_SIGNING_IDENTITY \
  -u APPLE_CERTIFICATE \
  -u APPLE_CERTIFICATE_PASSWORD \
  -u APPLE_ID \
  -u APPLE_PASSWORD \
  -u APPLE_TEAM_ID \
  -u APPLE_API_KEY \
  -u APPLE_API_ISSUER \
  -u APPLE_API_KEY_PATH \
  -u APPLE_PROVIDER_SHORT_NAME \
  cargo tauri build \
    --target aarch64-apple-darwin \
    --bundles app,dmg \
    --config '{"bundle":{"macOS":{"signingIdentity":"-"}}}'
```

The first operator attempt reached Rust compilation but failed with E0599 because `open_external_url` called `ServerProcess::current_workbench_url()`, while that accessor was hidden behind `#[cfg(test)]`. The accessor is now available in production builds in commit `11e4efd32a58d12aab49e48fc74346a954936cdb`. The operator subsequently reran the Ad-Hoc build successfully: both bundles were produced and the app/DMG integrity checks passed; see the operator PASS entry below.

After the build succeeds, verify the generated app and DMG from `tauri-shell/src-tauri`:

```bash
APP_DIR="target/aarch64-apple-darwin/release/bundle/macos"
DMG_DIR="target/aarch64-apple-darwin/release/bundle/dmg"

APP="$(find "$APP_DIR" -maxdepth 1 -type d -name '*.app' -print -quit)"
DMG="$(find "$DMG_DIR" -maxdepth 1 -type f -name '*.dmg' -print -quit)"

test -n "$APP" || { echo "[FAIL] APP missing"; exit 1; }
test -n "$DMG" || { echo "[FAIL] DMG missing"; exit 1; }

../scripts/verify-release-bundle.sh "$APP" resources/vscode-server-web
codesign --verify --deep --strict --verbose=2 "$APP"
hdiutil verify "$DMG"
shasum -a 256 "$DMG"
printf 'APP: %s\nDMG: %s\n' "$APP" "$DMG"
```

- [x] Re-run the Ad-Hoc `cargo tauri build` command; operator reports successful `.app` and `.dmg` creation.
- [x] Verify app bundle resources, embedded REH identity (`bb6ed63043820c08c9860949e8ee234c83681cec`, `1.152.0`) and app/Node arm64 architecture. The supplied verifier output does not independently report bundle ID/version values.
- [x] Verify the Ad-Hoc app signature with `codesign --verify --deep --strict` (valid on disk; Designated Requirement satisfied) and the DMG with `hdiutil verify` (checksum VALID).
- [x] Record REH commit/version, artifact paths and DMG SHA-256. Operator output did not include exact source checkout SHA or app-bundle SHA-256.
- [x] Local runtime acceptance — operator PASS (2026-12-28): app launch, Workbench/REH startup, embedded REH package use and folder/editor/terminal workflow all confirmed successful.

 **Operator result (2026-12-28): PASS.**

- App: `target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app` — 631.97 MiB.
- DMG: `target/aarch64-apple-darwin/release/bundle/dmg/Code - OSS (Tauri)_0.1.0_aarch64.dmg` — 213.47 MiB.
- REH identity: `bb6ed63043820c08c9860949e8ee234c83681cec`, version `1.152.0`.
- DMG SHA-256: `eb0ce4c3c5c1189563b682d08bad987a31dcb2c7944c404a3023086961d3bf21`.
- App notarization was intentionally skipped by Tauri because Apple notarization credentials were unset. This is not a Developer ID/notarized public-release PASS.

**Local Ad-Hoc acceptance:** both artifacts exist; the app bundle verifier passes; the embedded REH identity and architectures match; the app's Ad-Hoc signature verifies; the DMG verifies; and artifact hashes/paths are recorded. This is not a notarized production-release PASS.

**Optional future public-distribution route:** the strict entrypoint remains `./tauri-shell/scripts/validate-all-macos-no-skip.sh`. It performs no-skip source/test gates and requires a valid `Developer ID Application:` identity in `APPLE_SIGNING_IDENTITY` plus a complete API-key or Apple-ID notarization credential tuple. It signs/notarizes the app, separately signs/notarizes/staples the DMG, checks Gatekeeper and writes the final manifest/checksums. It is not required for the current local Ad-Hoc request.

- [x] Check installed signing identities; the operator has only an `Apple Development` identity, so the optional Developer ID production-distribution path is blocked.
- [ ] For future notarized distribution only, obtain/install a Developer ID Application identity and configure notarization credentials.
- [ ] For future notarized distribution only, run `./tauri-shell/scripts/validate-all-macos-no-skip.sh` and complete its signature, notarization, Gatekeeper and release-manifest checks.

**Acceptance:** local Ad-Hoc artifacts pass the checks above for the immediate request. A separate notarized public release remains unaccepted until its optional production-distribution gates are completed.
### P5.4 — Clean-machine and data-preservation acceptance

- [x] Install/launch and exercise the app on the development Mac — operator runtime PASS (2026-12-28). [SKIPPED — operator decision] Repeat installation and launch on a clean Apple Silicon Mac for this local Ad-Hoc build; this is not a PASS.
- [x] Verify the app starts from the embedded `Contents/Resources/resources/vscode-server-web/` package on the development Mac — operator PASS. [SKIPPED — operator decision] Repeat this check on a separate clean Mac for this local build.
- [ ] Exercise Finder/Launch Services, native menu/dialog actions, normal editor/terminal workflow, Dock/window behavior and Cmd+Q cleanup.
- [x] Read-only lifecycle preflight — operator PASS: app data/cache/preferences/WebKit paths exist; no installed bundle and no app-specific Keychain index were found. No data was changed.
- [ ] **Next active step:** install the current Ad-Hoc artifact into `~/Applications` as a same-Mac baseline after backing up Application Support and the current `.app`. This is a first install, not an upgrade. Verify settings/workspaces/extensions and in-app GitHub state; mark Keychain continuity not exercised if no secret index exists.
- [ ] After a distinguishable subsequent build exists, test real app-bundle upgrade/rollback and app-only uninstall/reinstall. Follow `MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md`.
- [ ] Retain OS version, hardware, artifact SHA-256, source/REH identity, logs and acceptance result.

**Acceptance:** development-Mac runtime acceptance is PASS. Clean-Mac installation is explicitly skipped for the current local Ad-Hoc build and is not marked PASS. A prior installed binary and indexed Keychain secret baseline were not found. Install the current bundle as a baseline first; true upgrade/rollback remains pending until a distinguishable subsequent build exists. App-only uninstall/reinstall remains pending.

### P5.5 — Release notes and maintenance handoff

- [ ] Verify distributed third-party notices and license materials.
- [ ] Document the update and rollback strategy; do not claim an in-app updater unless it exists and is accepted.
- [ ] Prepare release notes and supported platform claims from completed acceptance evidence only.
- [ ] Confirm release manifest, checksum files and final artifact filenames match.

**Phase 5 exit:** P5.1–P5.5 acceptance evidence is complete. A successful compile or a development-machine launch alone is insufficient.

---

## Lifecycle test scope decision (2026-12-28)

The operator explicitly skips the separate clean-Mac installation test for the current local Ad-Hoc package. Record it as waived/skipped, not PASS. The current Ad-Hoc app has now been copied into `~/Applications` as the same-Mac baseline; the read-only dry run confirms that bundle path and the preserved backup copy. The next step is to verify the installed app's profile/runtime behavior, not to perform a same-binary upgrade. The app's durable data lives under `~/Library/Application Support/com.kadirnacar.code-tauri/`; extension secrets live separately in the `com.kadirnacar.code-tauri.vscode-secrets` Keychain service. Never remove either during upgrade/rollback or app-only uninstall.

## Local runtime acceptance — operator PASS (2026-12-28)

The operator confirms successful macOS app launch and PASS for all three requested checks: the Workbench loaded and REH started; the app used the embedded `Contents/Resources/resources/vscode-server-web/` package; and folder opening plus editor/terminal use succeeded. This closes local runtime acceptance for the Ad-Hoc app on the development Mac only. Clean-machine installation and upgrade/rollback/uninstall data-preservation acceptance remain open.

## Not active in this plan

- Phases 0–3 are implementation history, not a reopened backlog.
- Phase 4 security/privacy review is **cancelled and removed**. It is not a deferred or release-prerequisite item.
- Linux/Windows porting is Phase 6 work.
- GitHub Release publication is Phase 7 work.


## Same-Mac baseline bundle installation — operator PASS (2026-12-28)

After backing up Application Support and the generated app bundle, the operator reran the read-only `reset-macos-first-run.sh` preflight. It now discovers `~/Applications/Code - OSS (Tauri).app` and `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app`. The first path is the intended per-user baseline installation; the second is the preserved backup copy, not another active installation. This confirms the app bundle is present at its intended location. At that point the dry run still reported no dedicated app-specific Keychain secret index; a later launch populated the Keychain baseline as recorded below. Bundle presence alone did not prove UI/runtime profile continuity.


## Non-empty Keychain SecretStorage baseline — operator PASS (2026-12-28)

After the baseline app had been launched, the operator reran the read-only `reset-macos-first-run.sh` dry run. It reported **2 app-specific indexed Keychain entries plus the index item** for `com.kadirnacar.code-tauri.vscode-secrets`. This establishes a non-empty secret-store baseline. The dry run changed no files, bundles or Keychain items, and no secret values were revealed. Do not mark continuity PASS yet: the entries must remain present after app-only uninstall/reinstall, and the app must demonstrate that it can still use the relevant secret-backed feature.


## App-only uninstall/reinstall — bundle and Keychain inventory PASS (2026-12-28)

The operator created a fresh Application Support snapshot at `~/Code-Tauri-app-only-20261228-020910`, confirmed the pre-removal dry run showed **2 indexed app-specific Keychain entries plus the index item**, and removed only `~/Applications/Code - OSS (Tauri).app`. The removal command verified that this exact app bundle was absent afterward. The operator then restored the preserved `AdHoc-Baseline.app` copy with `ditto`; `codesign --verify --deep --strict --verbose=2` reported the app valid on disk and satisfying its Designated Requirement. The subsequent read-only dry run again discovered the installed bundle and reported **2 indexed entries plus the index item**. No reset/cleanup execution was performed and no Keychain secret values were exposed.

**Accepted:** app-only bundle removal/reinstallation; strict signature verification; unchanged Keychain inventory count across the operation. **Still pending:** prove the reinstalled app can actually read/use the existing secrets, and operator confirmation that settings/theme, workspaces, extensions, REH and GitHub sign-in work in the reinstalled UI. Equal inventory counts alone do not prove byte-for-byte identity or successful secret decryption.
