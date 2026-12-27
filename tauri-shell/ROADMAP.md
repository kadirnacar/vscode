# Tauri Shell — Production Release Roadmap

**Authoritative plan:** this file defines the only active development phases and their acceptance gates. Historical implementation and operator evidence are retained in the linked architecture, changelog, validation and acceptance documents; they are not an active pre-release backlog.

**Roadmap revision:** 0.0.124  
**Branch:** `feat/tauri-shell-clean-start`  
**Repository:** https://github.com/kadirnacar/vscode  
**Target sequence:** macOS Apple Silicon production release → Linux/Windows ports → GitHub Release publication  
**Last plan review:** 2026-12-28

---

## Active development sequence

Only Phases 5, 6 and 7 are active.

| Order | Phase | Objective |
|---|---|---|
| 1 | **Phase 5 — Production packaging and release** | Produce, sign, notarize and verify a self-contained macOS Apple Silicon application and DMG; accept installation and data-preserving lifecycle on clean machines. |
| 2 | **Phase 6 — Linux and Windows ports** | Add platform-native packaging and lifecycle implementations with platform-specific acceptance evidence. |
| 3 | **Phase 7 — GitHub Release publication** | Publish only verified artifacts, checksums, manifests and supported-platform claims. |

**Phase 4 security/privacy review is cancelled and removed.** It is not a prerequisite, deferred task, hidden subtask or release gate. No Phase 4 review backlog is retained in this roadmap. Existing Tauri permissions, localhost/token handling, process ownership, Keychain usage and user-data boundaries remain implementation invariants of the running product; maintaining those invariants is not a revived security/privacy audit.

Phases 0–3 describe completed implementation history and accepted product behavior. They are not active development phases and are not to be reopened as a general backlog. Historical acceptance evidence remains available in `docs/PHASE-2-ACCEPTANCE.md`, `docs/VALIDATION.md`, `docs/DECISIONS.md` and `docs/CHANGELOG-OVERLAY.md`.

---

## Phase 5 — Production packaging and release

**Current phase.** The operator confirms that, after updating the checkout, `build-web-runtime-macos-arm64.sh` and `copy-server-bundle.sh` were run again and both completed successfully (2026-12-28). The exact checkout SHA, staged `product.json` identity and complete build log were not included in that confirmation; preserve that evidence limitation.

**Immediate packaging request: local Ad-Hoc artifacts.** The operator explicitly chose to produce a local macOS `.app` and `.dmg` without an Apple Developer account, Developer ID certificate, App Store Connect API key or notarization. This local path uses a one-command Tauri config override setting `bundle.macOS.signingIdentity` to `-`; it does not change the tracked Tauri configuration. Ad-Hoc artifacts are local/test outputs and are not Developer ID signed, notarized or accepted for broad Gatekeeper distribution. This local path does not complete the Phase 5 public-production release gate.

The first Ad-Hoc build attempt reached Rust compilation but failed because `commands/external_url.rs` calls `ServerProcess::current_workbench_url()` while that accessor was marked `#[cfg(test)]`. The accessor was made available to production builds in commit `11e4efd32a58d12aab49e48fc74346a954936cdb`.

**Local Ad-Hoc build result — operator PASS (2026-12-28).** The operator reran `cargo tauri build --target aarch64-apple-darwin --bundles app,dmg` with a one-command `signingIdentity: "-"` override. Tauri produced `Code - OSS (Tauri).app` (631.97 MiB) and `Code - OSS (Tauri)_0.1.0_aarch64.dmg` (213.47 MiB). The app bundle verifier passed: app executable and embedded Node are arm64; staged/embedded REH identity matches at commit `bb6ed63043820c08c9860949e8ee234c83681cec`, version `1.152.0`; required launcher, server entrypoint, directories and all 20 browser entrypoints plus both required TypeScript web assets passed. `codesign --verify --deep --strict` reported the app valid on disk and satisfying its Designated Requirement. `hdiutil verify` reported a valid DMG checksum. DMG SHA-256: `eb0ce4c3c5c1189563b682d08bad987a31dcb2c7944c404a3023086961d3bf21`.

The operator did not supply the exact source checkout SHA or app-bundle SHA-256. The output explicitly says app notarization was skipped because no Apple ID/API credentials were configured; this was expected for the chosen local Ad-Hoc route. No Developer ID, notarization or Gatekeeper distribution acceptance is claimed. **Local runtime acceptance — operator PASS (2026-12-28):** the operator confirms the app starts successfully, all three runtime checks passed (Workbench load/REH startup, use of embedded REH resources, folder/editor/terminal workflow), and runtime acceptance is PASS. Clean-machine installation, upgrade/rollback and uninstall/data-retention acceptance remain pending.

The separate notarized-production route remains optional for this immediate request and is required only if the project later targets notarized public distribution. The strict `validate-all-macos-no-skip.sh` runner intentionally enforces that production route and is not the command for the current Ad-Hoc build.
### 5.1 — Reproducible Web/REH inputs

- [x] Run the isolated CommonJS, minimal ESM and real `nativeBuildEnv.ts` NodeWorker probes; operator reports the diagnostic command completed successfully and the real remote frozen-lockfile install passed.
- [x] Re-run the real remote frozen-lockfile install successfully. The previous Broken pipe failure did not reproduce in this run; no hook/toolchain/lockfile workaround was introduced.
- [x] Record the initial root workspace `corepack pnpm install --frozen-lockfile` failure in `postinstall.ts` (parallel `build`/`remote` native installs; nested remote hook failed) as non-reproducing failure evidence.
- [x] Re-run `corepack pnpm install --frozen-lockfile`; operator reports **PASS** with pnpm `12.26.0`, all three project scripts completed, supply-chain lockfile checks passed, and resolution was skipped because the lockfile was up to date. The operator did not specify whether sequential mode was enabled; no root-cause or sequential-mode claim is made.
- [x] First operator build/staging run: 20 browser entrypoints and both required TypeScript web assets passed; 4,354 files were staged with matching source/destination identity `4c4de530fa87e6f7391c3e7e89d96ed4446bbfaa` / `1.152.0` and executable `bin/code-server-oss` launcher.
- [x] Operator subsequently confirms both Web/REH build and staging commands passed again after updating the checkout. Exact new commit/REH identity and the complete log were not included in the confirmation; the strict pipeline must revalidate them against its captured checkout HEAD.
- [ ] Inspect and record the Tauri Workbench patcher changes in `git diff`; retain full build logs and record Node/pnpm versions.
- [ ] Run the full strict pipeline; it rebuilds/restages and fails closed unless both staged and embedded REH `product.json.commit` values match the exact checkout HEAD.

### 5.2 — macOS Apple Silicon application and DMG

For the current local build, use the Ad-Hoc command in `docs/IMPLEMENTATION-PLAN.md`; do not run the Developer ID/notarization-only strict release runner. App structure, architecture, embedded REH identity and DMG integrity still require verification.

- [x] Build both `.app` and `.dmg` for `aarch64-apple-darwin` using local Ad-Hoc signing; operator reports both artifacts were produced successfully.
- [ ] Verify bundle identifier `com.kadirnacar.code-tauri`, product/build version, app executable, embedded resource layout and arm64 architecture for the app executable and embedded Node runtime.
- [x] Verify the embedded REH `product.json` commit/version equals the staged package: `bb6ed63043820c08c9860949e8ee234c83681cec`, version `1.152.0`. The exact source checkout SHA was not supplied, so source-HEAD equality is not asserted.
- [x] Verify required packaged resources, executable launcher/Node, server entrypoint, directories, 20 browser entrypoints and both required TypeScript web assets.
- [x] Record artifact paths, REH identity and DMG SHA-256. Exact source checkout SHA, build toolchain versions and app-bundle SHA-256 were not included in the operator output and remain unrecorded.

### 5.3 — Developer ID signing, notarization and Gatekeeper

The current local Ad-Hoc app signature verification and DMG integrity check passed. Tauri explicitly skipped app notarization because credentials were absent, as intended. This does not satisfy the production-distribution gate below.

**Production-distribution scope only.** These checks are intentionally skipped for the operator-selected local Ad-Hoc artifacts. They remain necessary before claiming a notarized public production release.

- [x] Run `security find-identity -v -p codesigning`; operator output contained only `Apple Development`, so the optional Developer ID production-distribution path is **BLOCKED**. This does not block the selected local Ad-Hoc build.
- [ ] Obtain/install a valid **Developer ID Application** identity and set `APPLE_SIGNING_IDENTITY` to its exact identity name.
- [ ] Confirm one complete notarization credential tuple is configured (API key or Apple ID); no credential values should be shared.
- [ ] Sign the application with the valid identity and hardened runtime.
- [ ] Submit the `.app` to Apple notarization and staple/validate its ticket.
- [ ] Sign the final `.dmg` with Developer ID, submit the DMG as a separate notarization submission, and staple/validate that ticket independently.
- [ ] Run strict signature verification, Gatekeeper assessment for the app and DMG, and `hdiutil verify` for the disk image.
- [ ] Generate a release manifest and SHA-256 checksum files for the DMG and manifest. Never place Apple credentials, API keys, passwords or private key material in the repository, logs, manifest or artifacts.

### 5.4 — Clean-machine install and lifecycle acceptance

- [x] Install/launch the local Ad-Hoc app on the development Mac and complete the reported runtime smoke test — operator PASS (2026-12-28).
- [SKIPPED — operator decision] Repeat installation and launch on a separate clean Apple Silicon Mac. This is intentionally omitted for the current local Ad-Hoc build; it is not a PASS. The waiver does not alter the public-production release gate.
- [x] Verify on the development Mac that the app uses the embedded `Contents/Resources/resources/vscode-server-web/` package — operator PASS. [SKIPPED — operator decision] Repeat the no-checkout/no-sibling-fallback proof on a separate clean Mac for this local Ad-Hoc build.
- [x] Verify folder opening and normal editor/terminal use on the development Mac — operator PASS. [ ] Separately verify Finder/Launch Services opening, native menus/dialogs, Dock/window behavior, notifications and Cmd+Q process cleanup as part of the broader lifecycle matrix.
- [x] Initial read-only lifecycle preflight — operator PASS (2026-12-28): app data/cache/preferences/WebKit paths existed; no app bundle was found in the initial standard Applications-location scan; no dedicated Keychain secret index was found. No files or Keychain items were changed.
- [x] Same-Mac baseline app-bundle installation — operator PASS (2026-12-28): the read-only dry run discovers `~/Applications/Code - OSS (Tauri).app` and the preserved `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app`. The former is the intended per-user installation; the latter is the archived backup copy, not a second active installation.
- [x] Non-empty app-specific Keychain SecretStorage baseline — operator PASS (2026-12-28): dry run reports **2 indexed entries plus the index item** under the app-specific Keychain service. This establishes a non-empty baseline inventory only; secret values were not inspected or shared, and post-reinstall continuity remains pending.
- [ ] **Next active step:** verify settings/theme, workspaces/recent projects, installed extensions, REH startup and in-app GitHub behavior on the installed baseline. Preserve the two indexed Keychain entries; do not export or print their values.
- [x] App-only bundle uninstall/reinstall — operator PASS (2026-12-28): the operator backed up Application Support to `~/Code-Tauri-app-only-20261228-020910`, confirmed the pre-removal Keychain inventory at 2 indexed entries plus the index item, removed only `~/Applications/Code - OSS (Tauri).app`, reinstalled the archived Ad-Hoc baseline with `ditto`, and passed strict `codesign --verify --deep --strict` verification (`valid on disk`; `satisfies its Designated Requirement`). The post-install dry run again discovers the installed app and reports 2 indexed entries plus the index item. This confirms bundle reinstall and unchanged Keychain inventory count; actual secret retrieval/authenticated feature behavior and UI-level profile continuity remain pending.
- [ ] **Next active step:** verify in the reinstalled app that settings/theme, workspaces/recent projects, extensions and REH work; check GitHub sign-in and an actual secret-backed feature. Do not expose secret values. Record those UI/runtime outcomes separately from the bundle and Keychain-count evidence.
- [ ] After a distinguishable later app build exists, run the true app-bundle upgrade and app-binary rollback checks. Keep full data purge separate and explicit. Follow `docs/MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md`.
- [ ] Record machine/OS versions, artifact hashes, package identities, signature/notarization/Gatekeeper output and runtime logs.

### 5.5 — Release readiness

- [ ] Include required third-party notices and licensing material for the distributed package.
- [ ] Document the update strategy and rollback procedure. Do not advertise an in-app updater unless it is implemented and accepted.
- [ ] Prepare release notes with exact supported OS/architecture, installation, upgrade, rollback and uninstall behavior.
- [ ] Confirm the release manifest, checksum files and published files are generated from the same verified artifacts.

**Phase 5 public-production exit gate:** reproducible frozen-lockfile install and Web/REH build; exact source/REH identity; Developer ID-signed and separately notarized `.app` and `.dmg`; strict codesign, stapler, Gatekeeper and DMG verification; clean-machine install; upgrade/rollback/uninstall data-preservation acceptance; manifest and checksums. The operator has explicitly waived the separate clean-Mac test for the current local Ad-Hoc build only; this waiver is not a PASS and does not qualify the artifacts for public production distribution.

---

## Phase 6 — Linux and Windows ports

Phase 6 begins only after Phase 5's macOS production release gate is accepted. Keep the current macOS implementation stable while adding platform-specific Rust adapters and packaging.

### 6.1 — Shared platform boundary

- [ ] Identify OS-specific code in process supervision, file permissions, locking, credentials, paths, dialogs, notifications and application lifecycle.
- [ ] Introduce only the narrow platform traits/adapters needed to support distinct native implementations; do not abstract stable macOS behavior without a concrete second implementation.
- [ ] Keep Web/REH package identity, token validation, shared-window semantics and user-data preservation consistent across platforms.

### 6.2 — Linux

- [ ] Build and test x86_64 Linux using the supported WebKitGTK/Tauri toolchain.
- [ ] Implement Linux process ownership/termination, file permissions, credential storage (Secret Service or documented fallback), native dialogs and notifications.
- [ ] Produce and verify AppImage and/or `.deb` packages with dependencies and third-party notices.
- [ ] Test installation, launch, multi-window/shared REH lifecycle, upgrade, rollback and uninstall on a clean supported Linux machine.

### 6.3 — Windows

- [ ] Build and test x86_64 Windows using the MSVC/Tauri toolchain and WebView2.
- [ ] Implement Windows process-tree ownership and shutdown (Job Objects), credential storage (Windows Credential Manager), native dialogs, notifications and filesystem permissions.
- [ ] Produce and verify a signed Windows installer (NSIS or the selected Tauri-supported format).
- [ ] Test installation, launch, multi-window/shared REH lifecycle, upgrade, rollback and uninstall on a clean supported Windows machine.

**Phase 6 exit gate:** independent Linux and Windows build, packaging, signing (where applicable), clean-machine install, lifecycle and data-preservation evidence. Do not advertise an OS/architecture before its own acceptance is complete.

---

## Phase 7 — GitHub Release publication

- [ ] Publish only Phase-5/Phase-6 artifacts whose platform acceptance gates are complete.
- [ ] Attach each platform's installer/archive, SHA-256 checksum and release manifest.
- [ ] Include source commit, REH commit/version, target architecture, toolchain and artifact verification status.
- [ ] Document supported platforms, installation, first launch, upgrade, rollback and uninstall.
- [ ] Verify uploaded asset names, sizes and SHA-256 values against the locally accepted manifest.
- [ ] Keep unsupported platforms explicitly marked as unavailable; do not imply universal support.
- [ ] Publish release notes and verify the public GitHub Release page and assets after upload.

**Phase 7 exit gate:** published assets and release notes match the verified manifests/checksums exactly, every advertised platform has completed acceptance, and installation/rollback guidance is available.

---

## Product and implementation invariants

These are continuing constraints on the existing implementation, not a separate review phase:

- Keep Tauri implementation under `tauri-shell/`; preserve upstream VS Code/Electron/build paths.
- Preserve the shared REH architecture: separate Tauri window processes/leases may attach to one verified REH runtime and stable Workbench origin; only the last lease triggers shared runtime shutdown.
- Bind the REH listener to loopback, require a random connection token, keep token values out of logs and keep application data isolated.
- Retain narrowly scoped Tauri IPC/plugin permissions and the existing macOS Keychain-backed extension secret storage; never replace these with broad permissions or plaintext fallbacks.
- Keep process recovery/shutdown tied to recorded PID/PGID, session and canonical executable identity; never use broad process-name kills.
- Preserve user settings, workspaces, extensions and Keychain data across ordinary upgrades.

For technical detail, see `docs/SECURITY-NOTES.md`, `docs/ARCHITECTURE-MODULAR-RUST.md`, `docs/RELEASE-BUNDLE-INTEGRITY.md` and `docs/STRICT-MACOS-VALIDATION.md`.
