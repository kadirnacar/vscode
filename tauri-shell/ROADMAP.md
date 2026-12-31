# Tauri Shell — Production Release Roadmap

**Authoritative plan:** this file defines the active development phases, technical scope and execution sequence. Historical implementation and operator evidence are retained in the linked architecture, changelog and validation documents; they are not an active pre-release backlog.

**Roadmap revision:** 0.0.144  
**Branch:** `feat/tauri-shell-clean-start`  
**Repository:** https://github.com/kadirnacar/vscode  
**Target sequence:** macOS local implementation → Linux/Windows ports (active now) → platform release packaging and GitHub publication  
**Last plan review:** 2026-12-31

---

## Active development sequence

Only Phases 5, 6 and 7 are active.

| Order | Phase | Objective |
|---|---|---|
| 1 | **Phase 5 — macOS production packaging** | Continue the separate public-distribution work for the existing Apple Silicon app and DMG. The unfinished notarized-public-release path does not block Phase 6 engineering. |
| 2 | **Phase 6 — Linux and Windows ports (active)** | Port the existing Tauri shell and shared REH lifecycle to native Linux and Windows implementations. |
| 3 | **Phase 7 — GitHub Release publication** | Prepare platform artifacts and release information after the corresponding implementation work is available. |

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
- [x] Non-empty app-specific Keychain SecretStorage baseline — operator PASS (2026-12-28): dry run reports **2 indexed entries plus the index item** under the app-specific Keychain service. This establishes the baseline inventory; secret values were not inspected or shared.
- [x] App-only bundle uninstall/reinstall and data/secret continuity — operator **FULL PASS** (2026-12-28): fresh Application Support snapshot created at `~/Code-Tauri-app-only-20261228-020910`; only `~/Applications/Code - OSS (Tauri).app` was removed; the archived Ad-Hoc baseline was restored with `ditto`; strict `codesign --verify --deep --strict` passed (`valid on disk`; `satisfies its Designated Requirement`); the post-reinstall dry run rediscovered the installed bundle and the same **2 indexed Keychain entries plus the index item**. The operator confirms the full acceptance step passed, including post-reinstall app/profile behavior and use of the existing secret-backed functionality. No destructive reset was run and no secret values were exposed.
- [ ] **Next active lifecycle step:** after a distinguishable later app build exists, run the true app-bundle upgrade and app-binary rollback checks. Keep full data purge separate and explicit. Follow `docs/MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md`.
- [ ] Record machine/OS versions, artifact hashes, package identities, signature/notarization/Gatekeeper output and runtime logs.

### 5.5 — Release readiness

- [ ] Include required third-party notices and licensing material for the distributed package.
- [ ] Document the update strategy and rollback procedure. Do not advertise an in-app updater unless it is implemented and accepted.
- [ ] Prepare release notes with exact supported OS/architecture, installation, upgrade, rollback and uninstall behavior.
- [ ] Confirm the release manifest, checksum files and published files are generated from the same verified artifacts.

**Phase 5 public-production exit gate:** reproducible frozen-lockfile install and Web/REH build; exact source/REH identity; Developer ID-signed and separately notarized `.app` and `.dmg`; strict codesign, stapler, Gatekeeper and DMG verification; clean-machine install; upgrade/rollback/uninstall data-preservation acceptance; manifest and checksums. The operator has explicitly waived the separate clean-Mac test for the current local Ad-Hoc build only; this waiver is not a PASS and does not qualify the artifacts for public production distribution.

---

## Phase 6 — Linux and Windows ports

**Active now by operator direction.** Phase 6 implementation proceeds independently of the unfinished macOS Developer ID/notarization route. The macOS Ad-Hoc application, local runtime and app-only uninstall/reinstall work remain the preserved reference implementation; remaining macOS public-distribution work continues separately.

### Shared platform architecture

The Rust shell keeps one platform-neutral application/runtime model and delegates operating-system behavior to small native adapters. The shared model retains the established product behavior: one loopback REH origin and random connection token, one shared REH process across independent Tauri window processes, per-window leases, last-window shutdown, stable user-data and extension locations, and preservation of credentials across ordinary app replacement.

Platform-specific services are separated around process-tree ownership and shutdown, inter-process locking, private profile/file permissions, credential storage, external URL launching, native menus and lifecycle events, notifications, filesystem associations, and application packaging. The shared file-lock implementation, target-specific native credential providers, Tauri opener integration and cross-platform New Window process launcher are now in place. Existing macOS behavior stays on its current implementation path rather than being replaced by broad abstractions.

### Linux port

The initial Linux target is x86_64 GNU/Linux using Tauri's Wry/WebKitGTK stack. The port uses the existing Unix process-group model where it is correct, with Linux-specific process inspection and shutdown details kept inside the runtime adapter. Inter-process lock and private-directory behavior use Linux-native file semantics. Credential storage integrates with the desktop Secret Service when available; absence of a credential service is surfaced explicitly rather than silently writing secrets in plaintext. External URL launching uses the desktop opener, and native dialogs/notifications follow the Linux desktop environment. The packaged REH/Node runtime is built for the Linux target rather than reusing the macOS arm64 bundle. Linux package formats remain AppImage and/or Debian package, selected during packaging work.

### Windows port

The initial Windows target is x86_64 MSVC with Tauri/Wry and WebView2. The process adapter owns the REH process tree through Windows Job Objects so descendants are supervised without broad process-name termination. Runtime/instance coordination uses Windows-native cross-process locking and safe abandoned-owner recovery. App-data and credential protections use Windows ACLs and Windows Credential Manager. External URL opening, file associations, native dialogs and notifications use Windows shell/platform integration. The packaged REH/Node runtime is built for Windows x64. The installer format is selected from Tauri-supported Windows packaging options during packaging work.

### Porting order

Shared locks, target-native credentials, the system opener, New Window and platform-specific native menu layouts are implemented. The Windows Job Object backend assigns the REH process before resume; attached Tauri windows retain handles and recovery verifies the launcher/Node image. Windows profile directories and private files receive current-user ACLs. Target-parameterized REH build/staging wrappers cover macOS ARM64, Linux x64 and Windows x64. Linux and Windows startup arguments route file/folder paths through the shared Workbench navigation builder; Windows drive-letter workspace/folder paths are normalized to `/C:/...`, while macOS Launch Services opening remains unchanged. Bundle overlays select Debian/AppImage on Linux and per-user NSIS on Windows. macOS-hosted build paths are now present: Linux uses an isolated Ubuntu 22.04 linux/amd64 Docker environment for both REH and Tauri packaging, with a persistent /work volume, Dockerfile-hash image reuse, retained pnpm/Cargo/Node/Playwright caches and dependency-fingerprint-based install skipping; Windows uses cargo-xwin, LLVM, the separate Homebrew LLD linker and NSIS for the MSVC target; the wrapper resolves Cargo-installed tools from CARGO_INSTALL_ROOT/CARGO_HOME automatically, and the REH builder installs against the exact packageManager pin, checks the installed Copilot SDK runtime identity, launches Gulp directly via the pinned Node runtime, and keeps the separate build dependency install on the host Node architecture by clearing inherited npm_config_arch overrides, prepending the active Node executable directory for nested pnpm hook workers, and avoiding a pnpmfile override of pnpm's own architecture variable; only the optional non-runtime PE VERSIONINFO rewrite is skipped on macOS, retaining original vendor resources and signatures. The Linux image includes libkrb5-dev for kerberos native headers. These are build implementations, not runtime validation; generated packages still need execution on their native operating systems. The non-macOS bootstrap menu avoids Tauri predefined roles that are unsupported on those hosts; remaining work is to resolve actual build errors and refine OS lifecycle/package integration as the new cross-build paths are exercised. Linux and Windows share the platform-neutral runtime contract but keep distinct native service implementations; unsupported OS behavior must fail explicitly rather than falling through to a weaker generic process-kill or plaintext-secret path.

## Phase 7 — GitHub Release publication

- [ ] Publish only Phase-5/Phase-6 artifacts whose platform acceptance gates are complete.
- [ ] Attach each platform's installer/archive, SHA-256 checksum and release manifest.
- [ ] Include source commit, REH commit/version, target architecture, toolchain and artifact verification status.
- [ ] Document supported platforms, installation, first launch, upgrade, rollback and uninstall.
- [ ] Verify uploaded asset names, sizes and SHA-256 values against the locally accepted manifest.
- [ ] Keep unsupported platforms explicitly marked as unavailable; do not imply universal support.
- [ ] Publish release notes and verify the public GitHub Release page and assets after upload.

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
