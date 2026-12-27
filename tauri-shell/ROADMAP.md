# Tauri Shell — Production Release Roadmap

**Authoritative plan:** this file defines the only active development phases and their acceptance gates. Historical implementation and operator evidence are retained in the linked architecture, changelog, validation and acceptance documents; they are not an active pre-release backlog.

**Roadmap revision:** 0.0.112  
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

**Current phase.** The isolated remote pnpm NodeWorker diagnostic and standalone remote frozen-lockfile install passed according to the operator. However, the subsequent root `corepack pnpm install --frozen-lockfile` attempt **failed** in the root `postinstall.ts`: it started the two native installs in parallel, the `build` install completed, and the nested `remote` install failed while running `remote/.pnpmfile.mjs` (`ERR_PNPM_PNPMFILE_FAIL`). The supplied output does not include the full inner hook exception, so the failure's root cause is not yet established. A standalone remote install does not cover this root-postinstall/parallel execution path.

`postinstall.ts` already supports `VSCODE_SEQUENTIAL_NATIVE_INSTALLS` to run native installs one at a time. The next controlled test is to retry the root install sequentially while explicitly exporting the frozen-lockfile setting to nested installs. Keep the pinned pnpm version at `12.26.0`; do not bypass hooks, change toolchain pins, or rewrite lockfiles.

### 5.1 — Reproducible Web/REH inputs

- [x] Run the isolated CommonJS, minimal ESM and real `nativeBuildEnv.ts` NodeWorker probes; operator reports the diagnostic command completed successfully and the real remote frozen-lockfile install passed.
- [x] Re-run the real remote frozen-lockfile install successfully. The previous Broken pipe failure did not reproduce in this run; no hook/toolchain/lockfile workaround was introduced.
- [x] Attempt the root workspace `corepack pnpm install --frozen-lockfile`; operator result: **FAIL** in `postinstall.ts` during the parallel native-install path (`build` finished, nested `remote` pnpmfile hook failed). This is failure evidence, not gate acceptance.
- [ ] Retry root installation with `VSCODE_SEQUENTIAL_NATIVE_INSTALLS=1` and `PNPM_CONFIG_FROZEN_LOCKFILE=true`; require both nested roots and the root command to exit zero without changing committed lockfiles.
- [ ] Apply the Tauri Workbench integrations using the repository-owned patchers and inspect the resulting source diff.
- [ ] Run `pnpm run compile-web` before the macOS Web/REH package task; confirm the TypeScript browser entry and `typescript/tsserver.web.js` are included.
- [ ] Build the Web/REH server from the exact checkout commit, stage it with `copy-server-bundle.sh`, and verify staged identity, launcher, Node runtime, server entrypoint, browser extensions and executable permissions.
- [ ] Record source commit, REH commit/version, Node/pnpm versions and build logs. The staged REH `product.json.commit` must match the source checkout commit.

### 5.2 — macOS Apple Silicon application and DMG

- [ ] Build both `.app` and `.dmg` from the same source checkout and staged REH package for `aarch64-apple-darwin`.
- [ ] Verify bundle identifier `com.kadirnacar.code-tauri`, product/build version, app executable, embedded resource layout and arm64 architecture for the app executable and embedded Node runtime.
- [ ] Verify the embedded REH `product.json` commit/version equals the staged package and the source checkout identity.
- [ ] Confirm required resource files, browser extension assets and Unix executable bits survive packaging.
- [ ] Record exact source commit, REH identity, build toolchain, artifact paths and SHA-256 values.

### 5.3 — Developer ID signing, notarization and Gatekeeper

- [ ] Sign the application with a valid **Developer ID Application** identity and hardened runtime.
- [ ] Submit the `.app` to Apple notarization and staple/validate its ticket.
- [ ] Sign the final `.dmg` with Developer ID, submit the DMG as a separate notarization submission, and staple/validate that ticket independently.
- [ ] Run strict signature verification, Gatekeeper assessment for the app and DMG, and `hdiutil verify` for the disk image.
- [ ] Generate a release manifest and SHA-256 checksum files for the DMG and manifest. Never place Apple credentials, API keys, passwords or private key material in the repository, logs, manifest or artifacts.

### 5.4 — Clean-machine install and lifecycle acceptance

- [ ] Install and launch the signed/notarized app on the development Mac and a clean Apple Silicon Mac that has no VS Code checkout or sibling REH build directory.
- [ ] Prove the running app uses only `Contents/Resources/resources/vscode-server-web/`; no source checkout or adjacent REH fallback may be required.
- [ ] Verify Finder/Launch Services opening, native menus/dialogs, Dock/window behavior, notifications, normal editing/terminal smoke tests and Cmd+Q process cleanup.
- [ ] Upgrade from the previous accepted build and confirm settings, workspaces, installed extensions, GitHub session/Keychain items and user data survive.
- [ ] Test downgrade/rollback and uninstall. Explicitly document which app-owned data is retained or removed; unrelated projects and other VS Code profiles must remain untouched.
- [ ] Record machine/OS versions, artifact hashes, package identities, signature/notarization/Gatekeeper output and runtime logs.

### 5.5 — Release readiness

- [ ] Include required third-party notices and licensing material for the distributed package.
- [ ] Document the update strategy and rollback procedure. Do not advertise an in-app updater unless it is implemented and accepted.
- [ ] Prepare release notes with exact supported OS/architecture, installation, upgrade, rollback and uninstall behavior.
- [ ] Confirm the release manifest, checksum files and published files are generated from the same verified artifacts.

**Phase 5 exit gate:** reproducible frozen-lockfile install and Web/REH build; exact source/REH identity; signed and separately notarized `.app` and `.dmg`; strict codesign, stapler, Gatekeeper and DMG verification; clean-machine install; upgrade/rollback/uninstall data-preservation acceptance; manifest and checksums. A compile or developer-machine launch alone is not a release PASS.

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
