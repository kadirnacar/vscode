## v0.0.146 — use the active Node runtime for nested pnpm hooks

- Prepend the Node binary directory of the running postinstall process to the environment passed to separate pnpm install roots.
- Ensure pnpm's NodeWorker resolves the same host Node.js runtime as the parent postinstall, ahead of project-local `.bin` entries.
- Apply the PATH handling to both build and remote native install roots, retaining platform-correct PATH spelling and delimiters.
- Keep the existing per-root nativeBuild settings and frozen-lockfile behavior unchanged.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.145 — keep pnpm build-root native dependencies on the host architecture

- Remove the build-root pnpmfile's explicit `npm_config_arch` extraEnv override; pnpm already resolves the architecture of the Node.js process running the install.
- Clear inherited lower- and upper-case `npm_config_arch` variables before the separate build-root install, preventing a parent cross-target setting from leaking into native build-tool dependencies.
- Refresh the build lockfile's pnpmfile checksum after the hook update.
- Preserve host-native Node.js build tools while the REH and Tauri application are cross-compiled for Windows x64.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.144 — fix Windows Job Object access constant and platform imports

- Replace the unavailable windows-sys 0.61.2 JOB_OBJECT_QUERY import with the Win32-defined 0x0004 access mask as a local u32 constant.
- Keep the named Job Object recovery handle limited to query access.
- Gate the macOS-only PathBuf import and Unix-only shutdown polling imports with target cfg attributes.
- Remove Windows cross-build unused-import warnings without changing macOS or Unix lifecycle behavior.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.143 — synchronize the pinned workspace before REH build

- Run the frozen-lockfile workspace install using the exact pnpm version declared by the root packageManager field.
- Avoid the ambient Corepack pnpm binary when selecting the install version.
- Verify the installed @microsoft/copilot-sdk copilotCliVersion equals package.json copilotRuntimeVersion before browser compilation.
- Report the installed SDK package version/runtime on mismatch instead of entering Gulp with stale node_modules.
- Preserve Copilot and Agent packaging and the manifest/lockfile version pins.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.142 — bypass Corepack for Gulp build tasks

- Read and report the root packageManager pin without invoking Corepack during REH build execution.
- Invoke the repository Gulp CLI directly with the same Node flags as the root `gulp` package script.
- Run browser-extension compilation and target-specific REH packaging without nested `pnpm run gulp` calls.
- Preserve the repository's exact pnpm pin and workspace `pmOnFail: download` dependency-install behavior.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.141 — resolve Cargo-installed tools without shell PATH setup

- Add Cargo's install-root bin directory to PATH before checking and invoking cargo-xwin.
- Respect CARGO_INSTALL_ROOT and CARGO_HOME, defaulting to $HOME/.cargo/bin.
- Keep the LLVM, LLD, NSIS and cargo-xwin checks tied to their expected tool locations.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.140 — use the separately packaged Homebrew LLD linker

- Account for Homebrew separating the LLVM compiler/resource tools from the LLD linker formula.
- Check `lld-link` under `brew --prefix lld`, while keeping `llvm-rc` under `brew --prefix llvm`.
- Add both formula binary directories to PATH for the Windows MSVC cross-build.
- Document `brew install lld` alongside LLVM and NSIS.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.139 — remove Wine from macOS Windows cross-build

- Stop requiring Homebrew Wine, which is disabled due to its Gatekeeper check.
- Skip only upstream Windows dependency PE VERSIONINFO rewriting on macOS cross-builds; retain original vendor PE resources and signatures.
- Keep native Windows Gulp packaging behavior unchanged.
- Verify the foreign Windows Node executable by parsing its PE32+/x86-64 headers instead of executing it.
- Use cargo-xwin, LLVM and NSIS without Wine/Rosetta/osslsigncode.
- Cache the cargo-xwin Windows SDK under the user's Library/Caches directory.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.138 — persist Linux cross-build dependencies and fix Kerberos headers

- Persist the Linux cross-build workspace, node_modules, REH output and Tauri target in a Docker named volume.
- Persist pnpm, Cargo, node-gyp and Playwright caches across script invocations.
- Reuse the Linux builder image by Dockerfile SHA-256 label and skip pnpm install when its dependency fingerprint is unchanged.
- Add libkrb5-dev for the missing gssapi/gssapi.h header required by kerberos@2.1.1.
- Keep Linux package output exported under .build/tauri-cross/linux-x64.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.137 — keep Windows REH packaging checks non-launching

- Make Windows Web/REH build and existing-package staging inspect `node.exe --version` rather than executing `server-main.js --help`.
- Keep server startup owned exclusively by the Tauri runtime path, which assigns the suspended process to its Job Object before resume.
- Update the platform notes and README to reflect the non-launching packaging behavior.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.136 — restrict Windows Job Object attachment handles

- Open the shared Windows REH Job Object with query-only rights for attached Tauri windows and runtime verification.
- Keep the owner-created handle for process assignment/termination; attached windows retain independent query-only handles for shared Job lifetime.
- Refresh platform notes to distinguish implemented Linux/Windows staging and ACL paths from native-host build work that has not yet been run.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.135 — use Linux/Windows-compatible native menu roles

- Remove Tauri predefined Undo/Redo roles unsupported on Windows/Linux and Minimize/Maximize/Close Window roles unsupported on Linux.
- Use ordinary Close Window and Quit menu items routed through Tauri window/application lifecycle handling.
- Keep Cut/Copy/Paste/Select All as supported menu items and retain Workbench dynamic menu synchronization.
- Update the platform port notes; no acceptance-criteria steps or gates are added.

## v0.0.134 — refine Windows remote workspace paths and port documentation

- Normalize Windows drive-letter workspace/folder arguments to `/C:/...`, the simplified remote path form recognized by the Workbench `WorkspaceProvider`.
- Document Linux/Windows startup path routing, while preserving macOS Launch Services file-open handling.
- Refresh Phase 6 technical status and distinguish source implementation from native-host builds that have not yet been run.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.133 — route Linux and Windows startup file paths into Workbench

- Collect existing file/folder paths from Linux and Windows process startup arguments, while ignoring command-line switches.
- Merge platform-open paths with existing Tauri startup metadata into one Workbench payload parameter.
- Preserve workspace-file, folder and multi-file navigation through the shared Workbench open-target builder.
- Keep macOS Launch Services Finder-open handling unchanged.
- Refresh the Phase 6 source-state documentation; no formal acceptance-criteria checklist or gate is added.

## v0.0.132 — add platform Tauri bundle overlays and private Windows ACLs

- Add Linux Tauri bundle configuration for Debian and AppImage.
- Add Windows Tauri bundle configuration for a per-user NSIS installer.
- Add native build-server wrappers for Linux x64 and Windows x64.
- Apply current-user ACLs to Windows app-data directories and private files.
- Document native build environments and platform-target package commands.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.131 — parameterize REH web runtime build and staging

- Add one target-parameterized REH web build script for `darwin-arm64`, `linux-x64` and `win32-x64`.
- Keep the existing macOS ARM64 build entry point as a thin wrapper; add Linux and Windows x64 target wrappers.
- Make package copy/staging target-aware and preserve the REH product commit/version identity using a cross-platform Python copy operation.
- Resolve the Windows `.cmd` launcher separately from the bundled `node.exe` process used by the Rust supervisor.
- No formal acceptance-criteria checklist or gate is added.

## v0.0.130 — Windows Job Object ownership and desktop menu separation

- Add a named per-profile Windows Job Object backend with kill-on-final-handle-close behavior.
- Create the Windows REH launcher suspended, assign it to the shared job before resume, and hold a separate non-inheritable job handle for each attached Tauri window.
- Verify job process membership against the recorded REH launcher/bundled Node path during runtime recovery.
- Separate the macOS Application/Services/Hide menu conventions from the Linux/Windows File/Edit/View/Window/Help bootstrap and dynamic Workbench menu paths.
- Update platform port notes and Phase 6 technical implementation state; no formal acceptance-criteria checklist or gate is introduced.

## v0.0.129 — cross-platform opener and New Window integration

- Route validated external HTTP/HTTPS/mailto URLs through Tauri's system opener on macOS, Linux and Windows.
- Enable New Window to launch an independent Tauri process on all three desktop targets, carrying a per-window instance ID and validated startup payload.
- Update platform notes, roadmap and README to reflect the actual shared command implementations.
- Keep Windows REH Job Object supervision and safe runtime recovery separate from the now-portable window-launch command.
- Do not add new formal acceptance-criteria steps.

## v0.0.128 — add native credential providers for Linux and Windows

- Configure keyring 3.6.3 with Windows Credential Manager and Linux Secret Service providers while retaining the macOS Keychain provider.
- Reuse the existing SecretStorage service name, index account, per-secret account prefix and shared get/set/delete/index logic.
- Keep provider failures explicit; do not add a plaintext secret-storage fallback.
- Record that Cargo.lock must be regenerated for the newly activated target-specific dependencies before locked platform builds.
- Update the platform port notes and Phase 6 source outline.

## v0.0.127 — shared cross-platform file-lock primitive

- Add `server/file_lock.rs` around Rust's standard `File::lock`, `File::try_lock` and `File::unlock` APIs.
- Move instance registry, per-window lease and profile migration locking to the shared primitive so Windows no longer silently skips these inter-process locks.
- Reuse the same lock helper in the existing Unix runtime-owner lock without changing its process-group recovery behavior.
- Keep Windows REH startup disabled until its Job Object process ownership and runtime recovery are implemented; the file-lock change alone is not a complete Windows port.
- Update platform port notes and Rust module architecture to reflect the new boundary.

## v0.0.126 — activate Linux and Windows porting

- Move Phase 6 implementation into active work by operator direction; remaining macOS public-distribution tasks continue separately and do not block platform engineering.
- Replace Phase 6 acceptance checklists/exit gate with a concise technical porting scope and implementation order.
- Document current OS-specific Rust boundaries in process supervision, locking, profile permissions, credentials, URL launching and native lifecycle/menu integration.
- Preserve the macOS implementation as the reference path; do not reuse the macOS arm64 REH package for Linux or Windows.
- Continue without adding formal acceptance-criteria checklists to subsequent porting tasks.

## v0.0.125 — app-only uninstall/reinstall full PASS

- Record the operator's explicit FULL PASS for the entire app-only uninstall/reinstall acceptance step.
- Confirm fresh Application Support backup, removal of only the app bundle, restore from the preserved Ad-Hoc baseline, strict signature verification and post-install dry-run rediscovery.
- Record the unchanged app-specific Keychain inventory: 2 indexed entries plus the index item before and after reinstall.
- Close post-reinstall app/profile continuity and actual secret-backed functionality based on the operator's explicit acceptance report.
- Keep true app-version upgrade/binary rollback pending until a distinguishable later app build exists; keep the clean-Mac test marked skipped, not passed.

## v0.0.124 — app-only uninstall/reinstall accepted at bundle layer

- Record the fresh Application Support snapshot at `~/Code-Tauri-app-only-20261228-020910`.
- Record safe removal of only the installed `.app` bundle and restoration from the preserved Ad-Hoc baseline archive.
- Record strict signature verification PASS after reinstall (valid on disk; satisfies Designated Requirement).
- Record Keychain inventory as 2 indexed entries plus index item both before removal and after reinstall.
- Separate accepted bundle/inventory evidence from pending UI-level profile continuity and actual Keychain secret retrieval.
- No destructive first-run reset was run; no secret values were recorded.

## v0.0.123 — app-specific Keychain baseline populated

- Record the latest read-only dry run: 2 app-specific indexed Keychain entries plus the index item.
- Record that the installed baseline app and archived backup bundle remain discoverable at their expected paths.
- Treat Keychain storage as having a non-empty baseline; do not claim post-uninstall continuity or secret retrieval until the app-only reinstall test passes.
- Preserve the distinction between Keychain inventory/count verification and actual authentication/secret-backed functionality.
- No files, bundles or Keychain entries were changed by the dry run; no secret values are recorded.

## v0.0.122 — same-Mac baseline app bundle installed

- Record operator-reported read-only dry-run evidence that `~/Applications/Code - OSS (Tauri).app` is now present as the intended same-Mac baseline installation.
- Record the preserved `AdHoc-Baseline.app` inside the private lifecycle backup; clarify that helper discovery of this backup copy is not a second active installation.
- Keep the app launch/profile-continuity checks pending; bundle discovery alone does not prove settings, workspace, extension or GitHub state is usable.
- Retain Keychain secret continuity as not exercised because the dedicated app-specific secret index is still absent; the dry run made no changes.
- Keep true upgrade/rollback gated on a distinguishable later app build; app-only uninstall/reinstall can be tested independently after baseline profile verification.

## v0.0.121 — lifecycle preflight: no installed app or Keychain baseline

- Record operator-reported read-only dry-run PASS: app-owned Application Support/cache/preferences/WebKit data exists; no app bundle was found in standard Applications locations; the app-specific Keychain index was not found; no files or Keychain items were modified.
- Clarify that a genuine upgrade-from-installed-app test cannot start until the current app is installed as a same-Mac baseline.
- Advance the immediate task to backed-up first installation into `~/Applications`; reserve true upgrade/rollback for a distinguishable later build.
- Record Keychain secret continuity as not exercised until a real app-specific secret index exists; do not infer absence of GitHub auth solely from the missing index.

## v0.0.120 — skip clean-Mac test and advance lifecycle acceptance

- Record the operator's explicit decision to skip separate clean-Apple-Silicon-Mac installation testing for the current local Ad-Hoc package; it is skipped, not passed.
- Advance the active Phase 5.4 task to same-Mac upgrade, app-binary rollback and app-only uninstall/reinstall with preservation of Application Support and the app-specific Keychain service.
- Add `MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md` with verified data locations, safe backup/preflight steps, upgrade checks, rollback steps and uninstall semantics.
- Explicitly keep the destructive first-run reset (`reset-macos-first-run.sh --execute`) outside upgrade/rollback/app-only uninstall testing.

## v0.0.119 — local macOS Ad-Hoc runtime acceptance passed

- Record operator-confirmed successful launch of the generated macOS Ad-Hoc app.
- Record PASS for Workbench load and REH startup, use of the embedded REH resource package, and folder/editor/terminal workflow.
- Mark local development-Mac runtime acceptance complete while retaining clean-machine installation, upgrade/rollback, uninstall/data retention, Developer ID distribution and notarization as separate pending gates.

## v0.0.118 — local Ad-Hoc macOS app and DMG verified

- Record operator-reported successful Apple Silicon `.app` and `.dmg` production using the temporary Tauri Ad-Hoc signing identity (`-`), with Apple notarization credentials unset.
- Record app bundle integrity PASS: arm64 app/Node, staged/embedded REH identity `bb6ed63043820c08c9860949e8ee234c83681cec` / `1.152.0`, required launcher/server resources, 20 browser entrypoints and two required TypeScript browser assets.
- Record app `codesign --verify --deep --strict` PASS and DMG `hdiutil verify` checksum PASS.
- Record DMG SHA-256 `eb0ce4c3c5c1189563b682d08bad987a31dcb2c7944c404a3023086961d3bf21` and artifact sizes/paths in validation evidence.
- Explicitly retain notarization, Developer ID distribution, Gatekeeper distribution and runtime/clean-machine acceptance as uncompleted; Tauri reported notarization skipped as expected.

## v0.0.117 — enable local Ad-Hoc app/DMG build path

- Record the operator's explicit choice to produce local macOS `.app` and `.dmg` artifacts without an Apple Developer account, Developer ID certificate, App Store Connect API key or notarization.
- Document the temporary Tauri Ad-Hoc signing override (`signingIdentity: "-"`) and distinguish local/test artifacts from a notarized public-production release.
- Fix the Rust production-build error by removing the `#[cfg(test)]` guard from `ServerProcess::current_workbench_url()`, which is called by the production `open_external_url` command.
- Record the operator's first Ad-Hoc build attempt as compile FAIL before artifact generation; the corrected source has not yet been compiled on the operator's Mac.
- No `.app`/`.dmg` artifact, signature verification or notarization PASS is claimed.

## v0.0.116 — record Developer ID signing preflight blocker

- Record that the operator's Git worktree was clean, `git pull --ff-only` was already up to date, and checkout HEAD was `0847c30e213ec3cb3fd624f3ab0e33ffbfdb7661`.
- Record the local code-signing identity check as BLOCKED: only an `Apple Development` identity was listed; no `Developer ID Application` identity was present.
- Keep `.app`/`.dmg` production pipeline unstarted until Developer ID Application is installed and selected; notarization credential tuple has not yet been confirmed.
- Document the Apple Developer certificate creation path and the Account Holder requirement, without storing credentials or private key material.
- No production build/signing/notarization result is claimed.

## v0.0.115 — record repeat Web/REH build and prepare strict macOS release pipeline

- Record the operator's confirmation that Web/REH build and staging both passed again after updating the checkout.
- Note that the new checkout SHA, exact staged REH identity and complete build log were not supplied; the full strict runner will revalidate these values against its captured HEAD.
- Define `validate-all-macos-no-skip.sh` as the production `.app`/`.dmg` entrypoint: full no-skip validation, fresh build/staging, exact identity gate, Apple Silicon app/DMG generation, app notarization through Tauri, separate DMG signing/notarization/stapling, Gatekeeper and artifact verification.
- State the required Developer ID Application identity and complete Apple notarization credential tuple; no credentials are recorded.
- No production app/DMG or notarization PASS is claimed by this documentation update.

## v0.0.114 — record Web/REH browser verification and staging PASS

- Record operator-reported Web/REH build and staging commands; 20 browser extension entrypoints and both required TypeScript browser assets passed verification.
- Record successful staging of 4,354 files into `tauri-shell/src-tauri/resources/vscode-server-web`, with matching source/destination REH identity `4c4de530fa87e6f7391c3e7e89d96ed4446bbfaa` / `1.152.0` and the executable `bin/code-server-oss` launcher.
- Keep the explicit `compile-web`/Gulp completion summaries and launcher `--help` smoke PASS line unclaimed because they were not present in the supplied excerpt; require full-log review.
- Record that the REH package commit predates seven documentation-only overlay commits now on the remote branch; require a rebuild/restage from the latest checkout so the final release package identity matches HEAD.
- No `.app`/`.dmg` build, distribution signing, notarization or clean-machine acceptance is claimed.

## v0.0.113 — record root frozen-lockfile install PASS and advance to Web/REH build

- Record the successful subsequent root `corepack pnpm install --frozen-lockfile` run on pinned pnpm `12.26.0`; three project scripts completed, supply-chain lockfile checks passed and resolution was skipped because the lockfile was current.
- Preserve the earlier parallel native-install `ERR_PNPM_PNPMFILE_FAIL` as a non-reproducing failure; do not infer its root cause or claim that sequential mode was used.
- Keep package-manager/runtime pins unchanged and advance Phase 5.1 to the exact-source Web/REH build and staging gate.
- Document `build-web-runtime-macos-arm64.sh` followed by `copy-server-bundle.sh`, including Workbench patcher diff inspection, browser-extension verification, REH launcher smoke and staged source-identity checks.
- No Web/REH build or staging PASS is claimed by this documentation update.

## v0.0.112 — record root frozen-install failure and isolate parallel native installs

- Record the operator's root `corepack pnpm install --frozen-lockfile` attempt as FAIL; `postinstall.ts` started two native installs in parallel, the `build` install completed, and the nested `remote/.pnpmfile.mjs` hook failed with `ERR_PNPM_PNPMFILE_FAIL`.
- Distinguish the successful standalone remote diagnostic from the root postinstall execution path; do not infer a root-cause fix from the isolated pass.
- Identify the existing `VSCODE_SEQUENTIAL_NATIVE_INSTALLS` mode and define a controlled sequential retry with `PNPM_CONFIG_FROZEN_LOCKFILE=true` so nested installs are also frozen.
- Keep the project-pinned pnpm version at 12.26.0; do not change hooks, lockfiles or toolchain pins before the sequential experiment.
- Update the Phase 5 roadmap, implementation checklist, validation evidence and README; no source-code workaround or successful root install is claimed.

## v0.0.111 — record successful remote pnpm NodeWorker diagnostics

- Record the operator-reported successful `diagnose-remote-pnpm-hook.sh` run, covering direct hook smoke, CommonJS/ESM/real `nativeBuildEnv.ts` worker probes and the remote frozen-lockfile install.
- Record that the previous `ERR_PNPM_PNPMFILE_FAIL / Broken pipe (os error 32)` did not reproduce; no package-manager, pinned runtime, hook or lockfile workaround was applied.
- Keep the root workspace frozen-lockfile install and Web/REH build as separate pending gates.
- Update the Phase 5 roadmap, implementation checklist, validation evidence and README current status.

## v0.0.110 — reset the active plan to production release phases

- Replace the legacy multi-phase implementation backlog with the active Phase 5 production packaging/release, Phase 6 Linux/Windows ports and Phase 7 GitHub Release sequence.
- Explicitly cancel and remove the Phase 4 security/privacy review; it is neither deferred nor a release prerequisite.
- Retain current permission, token, process ownership, Keychain and profile rules as existing implementation invariants.
- Retire the old M0–M6 prototype checklist and align validation, historical acceptance, README and release documents.
- Define separate app and DMG signing/notarization/stapling, Gatekeeper, DMG integrity, manifest/checksum and clean-machine/data-preservation acceptance.
- Add fail-closed Developer ID/notarization preflight and production app+DMG verification automation; operator Mac build/sign/notarization/runtime results are not inferred by this source update.

## v0.0.109 — make production/test visibility assertions attribute-tolerant

- Fix false-negative static checks for the `ServerBundleIdentity` and `RuntimeRecord` test-only crate facades when Rust attributes such as `#[derive(...)]` appear between `#[cfg(test)]` and the struct declaration.
- Match the test-only facade structurally while retaining the requirement that `#[cfg(test)]` guards the crate-visible struct.
- Add positive and negative matcher fixtures: derived test-only facade accepted; unguarded production struct rejected.
- Record operator evidence for v0.0.108: the two visibility assertions failed, while `cargo fmt --check` and 55/55 Rust tests passed.
- The v0.0.109 static validator and full operator command sequence remain pending rerun; no static PASS or new Rust test result is claimed.
- No Rust runtime behavior, process ownership, locking or lifecycle semantics change.

## v0.0.108 — narrow production and test-helper visibility

- Keep server-bundle identity and validation implementation scoped to the server module; expose a small crate-level adapter only under cfg(test).
- Keep the initial Workbench payload parser within server and route unit tests through a test-only facade.
- Scope RuntimeRecord, runtime-record parsing, process identity matching, shutdown helpers and process-group coordination to the runtime module.
- Move the crate-level runtime test hooks behind explicit cfg(test) adapters; the test representation of RuntimeRecord is not present in production builds.
- Restrict private-file-permission implementation to server descendants and compile the Workbench URL observation accessor only for tests.
- Extend validate-overlay.sh with structural visibility assertions for the production/test boundary.
- Preserve runtime behavior and existing regression cases; no shared-state ownership or lifecycle semantics are changed.
- Operator validation of parent source commit 4c0754d02478e30fd12d7a04a1bc8a284ed99b2e was supplied as PASS: overlay static validation, cargo fmt --check, and 55/55 unit tests. The v0.0.108 source itself still requires a fresh run before acceptance.
- Continue the Phase 1 shared-state audit after this visibility slice is validated.

## v0.0.107 — add typed package/process boundary errors

- Add `ServerBoundaryError` with stable categories for package resolution, package validation, REH process spawn and listener readiness.
- Preserve the underlying source error, operation and optional resource path.
- Emit structured `[Code - OSS Tauri][boundary]` diagnostics and sanitized user-facing status messages.
- Add unit tests for error-source/context preservation and non-disclosure of internal details in user messages.
- Keep runtime supervision, lock ownership and package-validation internals within their existing modules.
- Operator `cargo fmt --check`, `cargo test` and `validate-overlay.sh` remain pending; no local test/build result is claimed.
- Advance the Phase 1 focus to production visibility and shared-state boundary audit.
## v0.0.106 — accept cross-window Workbench state and Reload Window

- Record operator-confirmed §2.19 FULL PASS for empty New Window behavior, shared settings/theme/extensions/GitHub authentication and independent folder workflows.
- Record operator-confirmed §2.21 FULL PASS for Command Palette and extension API reload paths, workspace restoration, same-REH/origin reconnection and normal storage flush without timeout warning.
- Update the multi-instance runtime acceptance record, validation evidence, Phase 2 acceptance, README and roadmap.
- Align the Phase 1 module inventory with existing `app/startup.rs`, `server/instance.rs`, `server/runtime/*` and `commands/*` modules.
- Mark startup orchestration extraction, module separation and state-owning APIs complete based on current source.
- Advance the next implementation focus to typed domain errors and structured process/package boundary diagnostics.
- Documentation-only update; no Rust, Workbench, REH or runtime source changes and no new build/test result.
## v0.0.105 — accept stable macOS Keychain identity after Rust relink

- Record operator-confirmed stable Apple Development signing after a forced Rust source relink.
- Record subsequent signature reuse, strict `codesign --verify`, bundle identifier and accepted binary CDHash.
- Record that GitHub authentication remained active and no application Keychain permission/password prompt appeared.
- Close §2.17 and advance the execution queue to §2.19 cross-window settings/theme/extensions/authentication visibility and independent folder workflows.
- Preserve the per-application Keychain ACL; no broad access or plaintext secret storage is introduced.
- Documentation-only update; no Rust, Workbench, signing-runner or runtime source change.

## v0.0.104 — accept native macOS menubar interaction and current source checks

- Record the operator's explicit confirmation that all native macOS menu tests passed; close §2.16 and accept every menu section/action in `MENUBAR-ACCEPTANCE.md`.
- Record operator PASS for `./tauri-shell/scripts/validate-overlay.sh`, `cargo fmt --check` and `cargo test`; no test count was supplied.
- Keep the separate Web/REH build gate distinct; no new package compilation is inferred.
- Advance the immediate roadmap focus to §2.17 stable macOS Keychain application identity after a Rust source relink.
- Preserve §2.19 shared-origin multi-instance lifecycle and §2.20 repeated primary/secondary workspace navigation as USER-VERIFIED FULL PASS.
- Documentation-only update; no Rust, Workbench, native-menu or runtime source changes.

## v0.0.103 — record repeated primary/secondary workspace navigation PASS

- Record the operator-confirmed repeated File → Close Folder → empty Workbench → open-folder cycles in both primary and secondary Tauri windows.
- Record the runtime source identity supplied by the operator: repository HEAD `b5a9eada7fe4240399ca17558a43b10b18f997f5`, overlay `0.0.102`, staged REH commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23`, version `1.152.0`.
- Close §2.20 runtime navigation acceptance and move the immediate roadmap priority to §2.16 native macOS menubar item-by-item interaction.
- Update the navigation contract, current validation record, Phase 2 acceptance, menubar acceptance matrix and Tauri shell overview.
- Keep current-source Cargo checks, full fresh static validation, cross-window profile/settings visibility and the complete interactive menubar matrix as distinct gates.
- Documentation-only update; no Rust, Workbench or runtime source changes and no new compile/test result are claimed.

## v0.0.102 — record full shared-origin multi-instance lifecycle runtime PASS

- Record operator-supplied read-only runtime snapshots proving two distinct Tauri processes hold independent window leases while sharing one REH owner, localhost origin/listener and stable connection-token fingerprint.
- Record both shutdown orderings: closing the secondary first leaves the primary and shared REH alive; closing the REH-owner/primary first leaves the secondary and the same REH process/listener alive after owner detachment.
- Record last-window cleanup: all window leases released, REH process group stopped, `runtime.lock` free and no listener or Tauri/REH process remaining.
- Update §2.19, the multi-instance operator procedure, current validation evidence, Phase 2 acceptance status and the Tauri shell overview.
- Keep cross-window settings/theme/extensions/authentication visibility, independent folder workflows, repeated empty-workspace navigation, current Cargo checks and exact Web/REH package identity as separate pending acceptance items.
- Documentation-only update; no Rust, Workbench or runtime source changes and no new compile/test result are claimed.

## v0.0.101 — record Reload Window runtime and full static-validation passes

- Record operator-reported Reload Window runtime PASS after the Tauri-only five-second storage-flush bound.
- Record the operator's complete `./tauri-shell/scripts/validate-overlay.sh` result: `[PASS] Overlay static validation complete`.
- Record that the static validator covered multi-instance inspector fixtures, Workbench navigation/reload integration, native-menubar contracts, extension packaging checks and patcher idempotence.
- Keep separate acceptance pending for Command Palette versus extension invocation, REH reconnection/storage durability, Cargo formatting/tests, exact Web/REH package identity, and shared-origin multi-window process lifecycle.
- Do not infer Cargo or TypeScript compilation from the static validator output.

## v0.0.100 — unblock Tauri Reload Window and repair runtime inspector expansion

- Correct escaped shell variable expansions in the read-only multi-instance inspector so the configured app-data path, runtime owner metadata and process-group checks are evaluated by Bash.
- Extend the isolated inspector fixture to assert the resolved app-data path and persisted runtime metadata fields, catching literal variable-expression output.
- Extend the Tauri Workbench navigation patcher to bound the standard `BrowserHostService.reload()` storage flush to five seconds; on flush rejection or timeout, log the condition and continue with `mainWindow.location.reload()`.
- Preserve the original awaited-flush path for non-Tauri browser sessions and retain the upstream `workbench.action.reloadWindow` action used by the Command Palette and extensions.
- Extend clean-checkout integration fixtures to cover the Tauri reload branch, timeout/failure fallback, non-Tauri path and patcher idempotence.
- Document that a forced reload after a five-second flush timeout may lose changes that had not yet reached the storage backend; no storage reset or persistence semantics change is introduced.
- Runtime Reload Window acceptance, full overlay validation, Web/REH rebuild and macOS multi-instance lifecycle acceptance remain operator-pending.

## v0.0.99 — add read-only multi-instance runtime acceptance diagnostics

- Record the operator-confirmed File → Close Folder pass after rebuilding and relaunching; mark the earlier white-screen/storage trace as pre-rebuild evidence, not a current failure.
- Record the operator-confirmed second native-window launch while keeping shared-origin/process lifecycle acceptance open.
- Add `inspect-multi-instance-runtime.sh` to report primary/secondary kernel window leases, the shared runtime lock, persisted port/listener, REH process group, visible Tauri processes and a SHA-256 token-file fingerprint without printing the token.
- Extend `validate-overlay.sh` with an isolated two-window lock fixture that checks active leases, common origin, token redaction and that the inspector does not modify lock or identity files.
- Update §2.19/§2.20, multi-instance acceptance, runtime validation and current acceptance records; explicitly distinguish the red close button (hide) from Cmd+Q (process exit) on macOS.
- Do not add new runtime behavior or IndexedDB workarounds; next acceptance is operator-side shared-origin and last-window lifecycle verification.

## v0.0.98 — identify the pending browser storage bootstrap operation

- Record the operator's latest empty-workspace trace: workspace service initialization completes, while the outer storage service initialization remains pending.
- Extend the Tauri-only startup diagnostics patcher to time application, application-shared, profile and workspace storage initialization independently.
- Record each scope's IndexedDB database-open and key/value cache-load stage, including the default-profile wait on application storage.
- Extend the clean-checkout integration fixture to verify all stages and patcher idempotence.
- Preserve normal non-Tauri behavior and VS Code storage semantics; do not add timeouts, in-memory fallbacks or storage resets.

## v0.0.97 — isolate pnpm NodeWorker broken-pipe failures

- Expand the remote pnpm diagnostic with three isolated pnpm 12.26.0 worker probes: CommonJS, minimal ESM, and ESM importing the real nativeBuildEnv.ts module.
- Run probes outside the VS Code workspace but on the checkout's filesystem, using lockfile-only installs with lifecycle scripts disabled.
- Preserve probe logs and the full remote-install log so worker startup/IPC failure can be separated from repository-specific resolution behavior.
- Record that direct Node invocation of hooks.updateConfig({}) passes while the pnpm worker path fails with a broken pipe.
- Remove the serialized-native-install workaround from the strict runner because it did not change the failure; restore the upstream postinstall scheduling behavior.
- Do not alter Node/pnpm versions, hooks, native-build environment values, or lockfiles before the worker probe identifies the failing boundary.

## v0.0.96 — serialize native dependency installs in strict macOS validation

- Run the locked workspace install with the existing `VSCODE_SEQUENTIAL_NATIVE_INSTALLS=1` postinstall option.
- Install the `build` and `remote` native dependency roots one at a time, avoiding simultaneous pnpmfile hook workers after the operator observed `ERR_PNPM_PNPMFILE_FAIL` with a broken pipe during the parallel install.
- Keep the normal upstream postinstall default unchanged; serialization is scoped to the strict Tauri validation runner.
- Document the exact manual serialized-install command and the diagnostic decision path.
- Do not change pnpm versions, lockfiles, native build settings, or the remote pnpmfile hook.

## v0.0.95 — restore strict VS Code client TypeScript typecheck

- Make both Tauri-intercepted external URL paths return `true`, satisfying the `IExternalOpener.openExternal(): Promise<boolean>` contract without changing ordinary browser fallback behavior.
- Update the Remote Agent Host Marketplace provider creation call to pass `undefined` for the optional authentication-change event, which is supplied only by the local Agent Host server-distro auth-refresh integration.
- Update the Marketplace provider constructor test for the same parameter order.
- Extend the Workbench integration validator to assert the boolean opener contract and both constructor call-site arguments.
- Keep the external URL patcher able to normalize an already-patched checkout, so a rebuild repairs sources that contain the earlier bare returns.

## v0.0.94 — make Rust documentation-test validation target-aware

- Inspect `cargo metadata` before invoking `cargo test --doc`.
- Run documentation tests, including ignored tests, when the package declares a library or proc-macro doctest target.
- Report the documentation-test stage as not applicable for the current binary-only Tauri crate instead of failing with Cargo's "no library targets found" error.
- Keep the stage fail-closed when Cargo metadata is unavailable or the package cannot be identified.

## v0.0.93 — remove needless borrows from single-path test slices

- Pass `std::slice::from_ref(...)` directly to `build_open_target_url`; do not add a second reference around its slice result.
- Keep the multi-path Finder tests unchanged because they intentionally construct slices from multiple owned paths.

## v0.0.92 — apply rustfmt layout to process-group shutdown

- Match rustfmt's single-line layout for the final process-group wait after SIGKILL.
- Keep the shutdown timeout, process-group identity and launcher-reaping behavior unchanged.

## v0.0.91 — align startup architecture validation with boxed preparation state

- Update the startup coordinator's structural contract to require `Ready(Box<StartupContext>)`.
- Verify that preparation constructs the boxed context and the coordinator unwraps it only when dispatching to `launch`.
- Preserve the explicit `Handled` state and the zero-launch path.

## v0.0.90 — strict Clippy and macOS reset portability

- Box the large startup preparation payload so the enum does not carry a 1 KiB inline variant.
- Make non-truncating behavior explicit for runtime, instance-lease and profile-migration lock files; their existing contents must remain intact while acquiring locks.
- Resolve strict Clippy findings in server path selection, runtime ownership, readiness parsing and single-path regression tests.
- Replace the reset script's parenthesized AWK pattern with portable BSD awk conditional logic.
- Add the existing `server/instance.rs` module to the package inventory.

## v0.0.89 — read workspace-navigation tests from the overlay source

- Point the final route-coverage check at `tauri-shell/workbench/tests/tauriWorkspaceNavigation.test.ts`, which exists in a clean checkout.
- Do not read the generated `src/vs/workbench/services/host/test/browser/tauriWorkspaceNavigation.test.ts` from the real repository during static validation; that path is created only inside the isolated patcher fixture and later by the actual build adapter.
- Keep fixture validation responsible for proving that the patcher installs the source test at the correct Workbench test destination.

## v0.0.88 — validate the installed workspace-navigation test

- Point the final workspace-route coverage check at the Tauri-specific test file installed by the preceding Workbench integration validator.
- Stop reading the unrelated upstream `browserHostService.test.ts`, which does not contain the empty/folder/workspace route cases.
- Keep the source test and the installed test identical; the validator now checks the file that enters the VS Code test tree.

## v0.0.87 — align workspace route test names with coverage validator

- Name the empty-workspace, folder and workspace route regression tests with the exact contract labels used by the overlay validator.
- Preserve all existing assertions and URL-navigation behavior; this is a test-discovery/coverage-contract correction only.

## v0.0.86 — make workspace-navigation fixture directory setup idempotent

- Create the BrowserHostService fixture parent with `exist_ok=True`; the shared Workbench navigation-helper setup has already created the same directory.
- Keep the validator focused on checking the navigation patcher and its idempotence instead of failing during fixture setup.

## v0.0.85 — align workspace-navigation validation with tracked sources

- Update the navigation patcher and integration fixture to use the helper already tracked under `src/vs/workbench/services/host/browser/`.
- Stop looking for a duplicate helper under the removed `tauri-shell/workbench/` path.
- Correct the workspace-navigation idempotence check to hash the helper and generated test files actually used by the patcher.

## v0.0.84 — strict full validation and clean first-run reset scripts

- Add a fail-fast macOS Apple Silicon validation pipeline covering overlay checks, Web/REH build and staging, package identity, Rust/TypeScript checks, all configured VS Code test suites, and production app-bundle integrity.
- Run Cargo ignored tests explicitly and fail test stages on non-zero pending/skipped/ignored/todo summaries.
- Clear inherited VSCODE_SKIP_* flags before upstream tests.
- Add a dry-run-first reset utility for only the Code - OSS (Tauri) bundle identifier, app profile/cache/WebKit data, installed app bundles and app-owned indexed Keychain secrets.
- Keep source checkouts, adjacent REH build outputs, other VS Code applications and unrelated Keychain items intact.

## v0.0.83 — consolidate workspace navigation and diagnose Workbench bootstrap

- Replace the four versioned route/tracing patchers with one idempotent workspace-navigation patcher.
- Keep empty-workspace navigation in the active WKWebView and New Window as a separate Tauri application process.
- Remove action-specific native-menu tracing; preserve standard Workbench action callback execution.
- Add Tauri-only BrowserMain startup-stage timing for DOM readiness, IndexedDB, profiles, workspace/storage and user-data initialization.
- Add focused URL-navigation and startup-stage helper tests.
- Add a current behavior and runtime acceptance document. Operator validation, Web/REH build, Cargo checks and runtime acceptance remain pending.

## v0.0.76 — shared-origin New Window and multi-process lifecycle

- Keep upstream `workbench.action.newWindow` and launch a separate Tauri process through the scoped native command.
- Give each Tauri process its own window lease while sharing one REH server, stable localhost origin, token, user-data and extensions.
- Verify server attachment against recorded process identity before reusing the shared endpoint.
- Add owner/attached startup and last-window shutdown coordination.
- Workspace navigation now has a separate current contract and acceptance record.

## v0.0.75 — deterministic runtime lock release and validator correction

- Explicitly issue `flock(LOCK_UN)` when a `RuntimeLock` is dropped, so inherited/duplicated descriptor references cannot extend an instance lock beyond its owner object's lifetime.
- Keep `parse_initial_payload` as a test-only re-export to remove the unused production import warning.
- Apply the exact rustfmt changes reported by the first macOS Cargo check.
- Mark `build-web-runtime-macos-arm64.sh` executable so the overlay validator and documented direct invocation agree with the Git file mode.
- Operator must rerun the overlay validator, `cargo fmt --check` and the complete Cargo test suite. This source correction does not claim those checks have passed.

## v0.0.74 — restore normal New Window behavior with independent Tauri application instances

- Route the upstream New Window action through a Tauri-only BrowserHostService adapter that invokes the scoped `open_new_window` command.
- Launch the current Tauri executable as a separate application process with a fresh UUID instance ID and allowlisted Workbench profile/debug payload.
- Keep the primary runtime data layout stable while giving each secondary instance a separate runtime lock, REH port, server-data directory, log sessions, connection-token file and managed process group.
- Share durable user settings and installed extensions across application windows; preserve the stable Keychain application identity and never copy tokens into per-instance data.
- Scan sibling instance runtime locks at startup; skip live siblings and use the existing executable/session verification before recovering an inactive orphan.
- Keep New Window as a separate Tauri process; workspace navigation has a separate current contract.
- Add Rust regression tests, Workbench patcher fixtures, idempotence checks, least-privilege command permission and multi-instance operator acceptance documentation.
- Operator must run the complete overlay validator, Cargo format/tests, rebuild/restage Web/REH and accept the multi-window behavior on macOS. No compile or runtime PASS is claimed by this source update.

## v0.0.73 — canonical native File menu and New Window command dispatch

- Preserve one canonical upstream File menu contribution for each action.
- Keep New Window as a separate Tauri application process rather than a same-WebView route.
- Preserve standard Workbench action callback execution and native action-token dispatch.

## v0.0.72 — record Open VSX runtime acceptance

- Record the operator's 2026-12-27 validation of the generated Tauri REH package: all four Open VSX gallery endpoints were present.
- Record the runtime package identity reported by the operator: commit `d22db4b3aa14dc079071a0b3847bfa55db737eb2`, version `1.152.0`.
- Record successful Extensions listing, search, extension details and extension installation in the live Tauri application.
- Keep installed-extension browser/workspace target compatibility and activation as separate pending evidence; installation alone does not prove activation.
- Move the next interactive acceptance focus to the native macOS menubar checklist. This documentation-only increment does not change Rust, Tauri or Workbench runtime code.

## v0.0.71 — align debug REH selection with staged package precedence

- Correct the Rust debug server resolver to use the same candidate order as `copy-server-bundle.sh`: current adjacent Gulp output first, CI-renamed sibling next, then checkout-local fallbacks.
- Add a Rust regression test that pins the resolver candidate order, preventing a stale renamed package from shadowing a freshly built REH package and its Tauri-only Open VSX metadata.
- Update the roadmap and operator documentation with the 2026-12-27 evidence: the full overlay validator passed, `cargo fmt --check` passed after the reported rustfmt correction, `cargo test` passed 43/43, and the GitHub session survived a full app restart without a Keychain access/password dialog.
- The Open VSX static fixture is operator-verified; rebuilding/staging the REH package and testing Extensions list/search/details/install in the actual WKWebView remain pending.
- The v0.0.71 resolver-order regression test has not yet been run by the operator; rerun `cargo fmt --check` and `cargo test` after pulling.

## v0.0.70 — stable macOS development identity for Keychain access

- Add a macOS-only Tauri configuration that routes the `cargo tauri dev` Cargo runner through a wrapper without changing Windows/Linux runner behavior.
- Set Cargo's target runner only for `cargo run`; sign the just-built Tauri executable with a stable Apple Development, Developer ID Application or local self-signed code-signing identity before launch.
- Keep the stable bundle identifier `com.kadirnacar.code-tauri` in the designated code signature. Verify and reuse an existing valid signature rather than invoking `codesign` again on ordinary restarts.
- Leave `cargo build` and distributable Tauri bundling delegated to Cargo/Tauri's normal build and signing paths.
- Add isolated fixture checks for wrapper argument forwarding, target-runner injection, release-build isolation, initial signing and signature reuse.
- Document the one-time local identity setup and the one-time authorization required for legacy ad-hoc Keychain items. Do not weaken Keychain ACLs, allow all applications, or fall back to plaintext storage.
- macOS operator must verify that Keychain prompts stop across repeated restarts and later Rust rebuilds; runtime acceptance remains pending.

## v0.0.69 — native menubar coverage and item-by-item acceptance matrix

- Add a dedicated source-contract verifier for all nine native top-level menu sections and their exact Workbench MenuId mapping.
- Verify Preferences, recursive submenus, Workbench command execution, context/checked-state propagation, keybinding updates, accelerator handling, serialized menu replacement and action-token relay.
- Verify macOS application roles, Window roles, native open-file/folder/workspace bootstrap handlers, test notification, reload/debug-inspector actions, external GitHub release links and Quit-to-server-cleanup wiring.
- Add Rust DTO tests for disabled/checked state, accelerator retention, snake_case action-token alias and missing action-token rejection.
- Add `docs/MENUBAR-ACCEPTANCE.md` with the real macOS item-by-item test matrix.
- No upstream Workbench/Extension Management implementation is modified. Static coverage is implemented; real menu clicks and macOS behavior remain pending operator acceptance.

## v0.0.68 — configure the public Open VSX gallery for Tauri REH

- Add the four official Open VSX VS Code Gallery API endpoints to the generated Tauri REH package's `product.json`: search service, extension detail page, resource download template and latest-version template.
- Add `configure-open-vsx-gallery.py`, an atomic and idempotent package configurator that preserves unrelated product metadata and existing non-endpoint gallery fields.
- Apply the configurator after the Tauri-specific REH package build and again at the server-staging boundary, so both the development package and bundled Tauri resource use the same gallery configuration.
- Leave the repository root `product.json`, upstream Gulp/Workbench/Extension Management sources and normal VS Code build targets unchanged.
- Add an isolated overlay fixture for endpoint values, metadata preservation and idempotence.
- Operator must rebuild/restage the REH package and verify real extension browsing, search, details and installation in the Tauri WKWebView; no runtime acceptance is claimed by this source change.

## v0.0.67 — Rust startup formatting correction and scope clarification

- Apply the exact `rustfmt` layout reported in `app/startup.rs`; this is a Rust formatting-only correction and does not change startup behavior.
- Keep the startup coordinator on Tauri's default Wry types. This increment does not add Workbench, TypeScript extension, Copilot, Agent Host, Skills/MCP or other upstream VS Code bug fixes.
- Record operator acceptance evidence from v0.0.66: the full static overlay validator passed, `cargo test` passed 41/41, and `cargo tauri dev` resolved the connection token and connected Workbench management, Extension Host and Remote Agent Host.
- GitHub Authentication is user-confirmed successful and remains available after a full application quit/relaunch through the existing Keychain-backed secret-storage integration.
- Duplicate TypeScript registration, missing Copilot `source-map-support`, Agent/Skills/MCP catalog messages, `vsda` asset 404s and source-map 404s are outside the selected Rust/Tauri integration scope. They are not blockers or active work items.
- A clean `cargo fmt --check`, repeat `cargo test`, runtime lifecycle checks and native Tauri integration regressions remain the next engineering acceptance items.

## v0.0.66 — remove the final unresolved Wry runtime parameter

- Fix the remaining Rust compile error reported after v0.0.65: `StartupContext.window` still declared `WebviewWindow<R>` after the coordinator's unnecessary `Runtime` generics had been removed. The field now uses Tauri's default-Wry `WebviewWindow` type.
- Extend `validate-overlay.sh` to reject `WebviewWindow<R>`, `AppHandle<R>` and `<R: Runtime>` anywhere in `app/startup.rs`, preventing this incomplete generic removal from recurring.
- Keep the change inside the Tauri startup coordinator; the REH/Workbench package and upstream VS Code sources are unchanged.
- The operator's latest `cargo test` still failed at compile time with E0425 before this correction. Fresh `cargo fmt --check`, `cargo test`, full overlay validation and runtime acceptance remain pending.

## v0.0.65 — align startup coordinator with Tauri's default Wry runtime

- Fix the four E0308 compile errors reported by the operator: the new StartupContext had been generic over Runtime, but the existing server package resolver, readiness and shutdown APIs accept Tauri's default Wry AppHandle.
- Use the default Wry App and WebviewWindow types throughout StartupPreparation, StartupContext, initialize, prepare and launch.
- Apply the rustfmt layout corrections reported by cargo fmt --check.
- Extend the overlay validator to guard the default-Wry coordinator type contract.
- Record the successful REH packaging identity and preserve it as usable input because the compared changes since that build only touched Rust startup code and its validator.
- Cargo formatting, tests and macOS runtime regression checks remain pending operator rerun.

## v0.0.64 — extract Tauri server startup coordinator

- Move REH package resolution, profile and runtime-lock preparation, port/token/log setup, process launch and readiness-driven Workbench navigation from app.rs into app/startup.rs.
- Introduce StartupContext with explicit prepare and launch stages plus a StartupPreparation result that distinguishes a ready server from handled setup exits.
- Keep app.rs as the Tauri builder/composition root; keep Tauri event routing in app/lifecycle.rs and server/process ownership in server::runtime.
- Extend static validation to enforce the startup context boundary and thin app composition root; update the architecture note, roadmap and package inventory.
- Structural refactor only. Operator must run the overlay validator, Rust formatting/tests and macOS runtime regression checks before acceptance.

## v0.0.63 — accept persisted GitHub authentication at runtime

- The operator confirmed GitHub authentication survives a full Tauri application quit/relaunch through the Keychain-backed secret-storage path.
- This is a Keychain runtime result only; it does not imply workspace-navigation acceptance.

## v0.0.62 — accept complete operator overlay validation

- Record the operator's successful v0.0.61 macOS run of `./tauri-shell/scripts/validate-overlay.sh`, ending with `[PASS] Overlay static validation complete`.
- Confirm all 20 packaged browser extension entrypoints, both required TypeScript browser assets, native dialog/external URL, REH CSP, GitHub activation, Marketplace inventory refresh, Keychain, native-menu/IPC, Rust source-boundary and release-bundle static checks passed.
- The Marketplace auth-refresh fixture correction from v0.0.61 is now operator-verified.
- Keep Web/REH compilation, fresh server staging, version-matched Cargo checks and runtime acceptance as separate pending gates; static validation does not compile the Workbench or the Tauri executable.

## v0.0.61 — make Marketplace auth-refresh validation fixture idempotent

- Fix the isolated Workbench integration fixture: the Agent Host chat and Marketplace provider source files share one parent directory, so the second `Path.mkdir(parents=True)` raised `FileExistsError`. Both fixture directory setup calls now use `exist_ok=True`.
- Keep fixture source anchors, patcher behavior and idempotence assertions unchanged; only the test setup is corrected.
- Operator v0.0.60 run: staged REH resource validation passed, 20 browser extension entrypoints passed, `cargo fmt --check` completed without diagnostics, and `cargo test` passed 41/41. The overall overlay validator stopped at this fixture setup exception; full validation after this fix remains pending.

## v0.0.60 — branch README, platform compatibility roadmap and staged-resource validation

- Publish a branch-specific root README that explains the Tauri product, three-layer architecture, current feature scope, measured advantages/trade-offs, macOS Apple Silicon build workflow, release status and platform support matrix while retaining the upstream Code - OSS project information below it.
- Expand the authoritative roadmap with a source-based Windows/Linux compatibility audit, concrete porting dependencies, per-platform engineering stages and acceptance gates. Neither platform is represented as currently supported.
- Correct the resource-placeholder validator: `copy-server-bundle.sh` uses `rsync --delete`, which intentionally removes `README-placeholder.txt` after a complete REH package is staged. Fresh checkouts must retain the tracked placeholder; staged checkouts must instead prove the required Node/REH files and packaged browser assets exist.
- The operator's v0.0.59 validation output failed at the unconditional placeholder check. This correction has been committed, but the operator must rerun the validator; no post-fix PASS is claimed.

## v0.0.59 — macOS Keychain secret-storage bridge

- Add a narrow Workbench secret-storage provider backed by four scoped native Keychain commands.
- Keep secret values out of WebView localStorage, user-data files and logs.
- Select the bridge only when the Tauri invoke API exists; preserve ordinary browser and non-Tauri REH behavior.

## v0.0.58 — refresh Agent Host Marketplace inventory after authentication

- Trace the post-login path from Workbench IAuthenticationService session changes through authenticateProtectedResources to the Agent Host Copilot runtime and its credential-verified SDK policy session.
- Add an idempotent Tauri-only Workbench patcher that emits a no-secret invalidation event after Agent Host authentication completes, including the initial authentication round and subsequent account/provider/session changes.
- Subscribe the existing Marketplace installation provider to that event. Its existing onDidChange signal triggers the current CustomizationInventoryLoader to retry installed Skills/MCP receipt listing; no parallel inventory or custom retry loop is introduced.
- Preserve all upstream token resolution and verification, the SDK hidden policy session, authentication timeout and non-Tauri runtime behavior.
- Add fixture/idempotence validation and invoke the patcher before compile-web; include it in the overlay inventory and authoritative roadmap.
- Operator confirms installed Skills, MCP servers and installation receipts are visible in the Tauri Workbench. The overlay validator and Web/REH rebuild remain to be rerun for v0.0.58.

## v0.0.57 — defer Web server-distro GitHub provider activation until the remote host is ready

- Add an idempotent Workbench patcher for `DefaultAccountProvider.whenDefaultAccountAuthenticationProviderAvailable()`.
- In the Web `server-distro` runtime only, request normal extension activation instead of `ActivationKind.Immediate`. This lets the Remote Extension Host receive the authentication activation event after it is ready, avoiding an early deferred event racing the AuthenticationService provider-registration wait.
- Preserve the existing Immediate activation path for desktop remote connections and all non-server-distro environments. Do not increase the upstream five-second timeout and do not disable GitHub Authentication, Chat, Agents, Agent Host or MCP.
- Apply the patch before `compile-web`; validate the source anchor, conditional behavior and idempotence with an isolated fixture.
- The operator confirmed the v0.0.56 Tauri notification test now works. The v0.0.57 runtime confirmed that GitHub Authentication activates, sign-in succeeds and the Agent Host agent runs.
- Follow-up operator confirmation: the session-bound Skills list appears after GitHub sign-in. The separate MCP server/installation-receipt listing remains unverified.

## v0.0.56 — scope REH IPC CSP to the Tauri-managed server

- Add an idempotent patcher for `src/vs/server/node/webClientServer.ts` so the actual Workbench HTTP response can allow Tauri's `ipc://localhost` custom-protocol transport.
- The patcher appends `ipc:` and `http://ipc.localhost` only when the Tauri launcher sets `VSCODE_TAURI_ENABLE_IPC_CSP=1`; ordinary browser/REH sessions retain the upstream `connect-src` policy.
- Apply the adapter before the REH build, set the flag on the Rust-launched server process, and validate fixture application plus idempotence.
- Restore the tracked `README-placeholder.txt` resource marker removed while the operator staged the real server package; keep generated server assets ignored.
- Record the first runtime diagnostics: REH token resolution and renderer/Extension Host/Remote Agent Host connections succeeded; the notification IPC CSP block requires retesting after rebuild. GitHub authentication provider registration remains a separate activation diagnostic. OSS `vsda` and source-map 404s are not treated as blocking failures.
- Operator subsequently rebuilt/restaged the identity-verified server package and confirmed the native notification send test succeeds. GitHub authentication, Agent Host session behavior and remaining macOS acceptance are separate pending gates.

## v0.0.55 — validate release runtime in its owning Rust module

- Correct the five release-runtime static assertions to inspect `src/server/bundle.rs`, where package identity comparison, executable validation, production environment-override rejection, Tauri resource resolution and path-containment protection are implemented.
- Stop passing the intentionally thin `src/main.rs` composition root to those assertions. The checks were false negatives caused by looking in the wrong module, not missing runtime behavior.
- The operator's latest run independently passed all 20 real packaged browser extension entrypoints and both required TypeScript browser assets.
- Operator reported `cargo test` PASS: **39 passed, 0 failed, 0 ignored** (2026-12-26). The `cargo fmt --check` result and v0.0.55 full overlay-validator rerun remain unconfirmed.

## v0.0.54 — repair packaged browser-extension manifest validation

- Import Python's standard-library `json` module before parsing packaged extension `package.json` files. The operator's build completed both REH Gulp targets, but the verifier reported `name 'json' is not defined` for each manifest; those reports were verifier exceptions, not evidence of malformed extension manifests.
- Add a small isolated package fixture to `validate-overlay.sh`. It exercises manifest parsing, browser entrypoint resolution and both required TypeScript web assets through the real verifier script.
- Make the modular Rust architecture note explicitly map `commands.rs`, `server/runtime.rs` and `workspace.rs`; when this documentation check fails, the validator now prints the exact missing paths.
- The operator log confirmed the two required TypeScript browser assets existed. Full packaged extension-entrypoint acceptance remains pending the corrected verifier rerun.

## v0.0.53 — create native menubar output directory in patcher

- Fix the MenuRegistry patcher so it creates the destination `src/vs/workbench/browser/` directory before writing `tauriNativeMenu.ts`. The v0.0.52 fixture exposed that the isolated checkout creates only `src/vs/workbench/`, causing a `FileNotFoundError` during the first patch application.
- Improve Workbench integration validation diagnostics: subprocess stdout/stderr is now printed when a patcher exits unsuccessfully, rather than surfacing only a generic `CalledProcessError`.
- Keep the generated native menu source and runtime behavior unchanged.
- Operator rerun of full validation, dependency installation, Web/REH compilation and runtime acceptance remain pending.

## v0.0.52 — fix MenuRegistry patcher indentation

- Correct the MenuRegistry Workbench import insertion statement's indentation. The v0.0.51 line had one extra indentation level and raised `IndentationError` during Python AST validation.
- The insertion remains inside the `if IMPORT not in entry_text` block and aligned with the anchor validation; no Workbench behavior or source payload changes.
- Record that the operator's v0.0.51 validator reached the Workbench patcher syntax check after all prior static checks passed.
- Full operator validation, Web/REH dependency installation/build and runtime acceptance remain pending.

## v0.0.51 — repair MenuRegistry patcher newline literal

- Fix the MenuRegistry integration patcher's import insertion to use a valid escaped newline string, resolving the Python SyntaxError reported by the operator's v0.0.50 validation run.
- Keep the native menu source, patcher behavior, build sequence and validation contracts unchanged.
- Record the operator's build attempt stopping before compilation because root dependencies (`node_modules/gulp`) are not installed; this is an environment prerequisite, not a Web/REH build result.
- Operator rerun of the full overlay validator and dependency installation remain pending.

## v0.0.50 — restore clean-start Workbench integration pipeline

- Restore the native file/folder/workspace/save dialog and validated external-URL Workbench patcher under `tauri-shell/scripts/`.
- Restore the MenuRegistry-driven native macOS menubar TypeScript contribution under `tauri-shell/workbench/` and its idempotent Workbench entry-point patcher.
- Run both patchers automatically before `compile-web` in the Tauri Web/REH build script, ensuring the generated REH package includes the native Workbench integrations.
- Replace stale dependencies on a nonexistent repository-root `patches/` directory and its historical v0.0.20–v0.0.25 validators with current-fork anchor checks, isolated idempotence fixtures, native-menu IPC/ACL checks, accelerator checks and debug-only Web Inspector checks.
- Keep `build/gulpfile.reh.ts`, root `product.json`, root `README.md`, and upstream Copilot/Chat/Agents behavior unchanged.
- Operator validation, Web/REH compilation, Rust build and runtime acceptance remain pending; this commit does not claim those checks passed.

## v0.0.49 — align native invoke-handler check with modular command registration

- Correct the static validator to verify the fully qualified command paths registered by `app.rs`: `crate::commands::external_url::open_external_url` and `crate::commands::native_menu::sync_native_menubar`.
- Keep this as a validation-only correction; no Rust application code or runtime behavior changes.
- Record that operator validation reached this stale assertion after all preceding shell, startup, configuration and icon checks passed. Full overlay validation rerun remains pending.

## v0.0.48 — fix overlay validator scope for Copilot compatibility checks

- Move the upstream Copilot package-policy assertions into the Python validation block that actually loads the build, Gulp, package-verifier and staging-script inputs.
- Remove undefined-variable references from the Rust source inventory block; preserve its Cargo.toml/Rust-only scope.
- Keep the Tauri-only Copilot opt-out removed. No changes to `build/gulpfile.reh.ts`, root `product.json` or root `README.md`.
- Local operator rerun of `validate-overlay.sh` remains pending.

## v0.0.47 — clean-start integration and restore upstream Copilot behavior

- Import the v0.0.46 Tauri shell snapshot and the three Tauri workspace-navigation source files onto a clean upstream `main` baseline.
- Remove the Tauri-only Copilot Chat opt-out flag and package/staging/runtime checks that required the extension or its upstream product metadata to be absent. Copilot Chat now follows the fork's normal REH packaging and product behavior.
- Keep `build/gulpfile.reh.ts`, the root `product.json` and the root `README.md` untouched.
- Update the authoritative roadmap, architecture, validation and package inventory to reflect the clean-start baseline and upstream compatibility decision.
- Set every Tauri shell `scripts/*.sh` entry to executable Git mode (100755), matching the validator and documented direct-invocation workflow.
- Preserve the single-WebView workspace URL adapter and its empty/folder/workspace regression tests. Runtime acceptance remains an operator task.

## v0.0.46 — remove orphan Copilot auth metadata and preserve Tauri workspace navigation

- Remove `GitHub.copilot-chat` from `trustedExtensionAuthAccess` in the Tauri-only REH product transform, alongside the existing default-agent and auto-update removals. Leave root product metadata and non-Tauri build targets unchanged.
- Extend packaged REH verification, source staging checks, Rust build-time validation and runtime bundle validation to reject residual Copilot Chat auth grants and auto-update registrations. Add Rust regression tests for both metadata cases.
- Add the Tauri Workbench origin-preservation helper for folder/workspace URL transitions. Normal browser URL behavior remains unchanged.
- Add pure URL-builder regression tests for empty, folder and workspace transitions, plus static overlay validation contracts.
- Operator must rebuild `compile-web` + REH, stage the new package, run overlay validation and rerun Rust tests. The historical route experiment is superseded by the current workspace-navigation contract.

## v0.0.45 — record live REH readiness and managed process ownership

- Record operator diagnostics for current managed session `d57ff865a8f54cc082ad6d55162646d7`: runtime lock is running under PID/PGID `83715`.
- Record REH readiness on loopback port `61939`, Workbench management connection, Extension Host launch and Agent Host listener on port `54357`.
- Record that launcher, server-main, file watcher, Extension Host and Agent Host descendants share the same managed process group.
- Mark current REH startup/readiness as accepted while keeping visual Workbench, end-to-end Agent workflow and post-Cmd+Q descendant cleanup pending.
- Documentation/evidence update only; no Rust or Workbench source behavior changed. Connection token intentionally omitted.

## v0.0.44 — record operator validation of Rust shell v0.0.43

- Record the operator's clean fast-forward synchronization to branch HEAD `be0d8a001e5ededb1a2bac98c115835baf1ec40e`.
- Record successful `cargo fmt --check`, `cargo test` (41/41) and `cargo tauri dev` compilation/launch for the v0.0.43 Rust shell.
- Record that the lifecycle path inference correction and production re-export cleanup no longer produce the reported compiler error/warnings.
- Record the selected REH package identity and the partial orphan-recovery startup evidence without claiming Workbench readiness or lifecycle acceptance.
- Documentation/evidence update only; no Rust or Workbench source behavior changed.

## v0.0.43 — correct lifecycle path inference and test API visibility

- Explicitly type Finder-open path collection as `Vec<PathBuf>` in the extracted native lifecycle module, resolving the operator-reported Rust E0282 inference error.
- Move runtime record/readiness parsing and child-handle shutdown test helpers behind `cfg(test)` re-exports in `server/runtime.rs`, eliminating production-only unused re-export warnings while retaining unit-test access.
- Preserve native event routing, process supervision semantics, package identity and VS Code upstream sources.
- Operator must pull the branch and rerun `cargo fmt --check`, `cargo test` and `cargo tauri dev`; this source correction has not been compiled in the operator environment yet.

## v0.0.42 — narrow Rust production API surfaces

- Remove unused imports from runtime shutdown, ownership and readiness modules.
- Keep process-group waiting internal to runtime ownership rather than re-exporting it through the runtime module.
- Restrict package validators, runtime-record parsers and process test helpers to `cfg(test)` re-exports.
- Keep native menu DTOs owned by the native-menu feature; unit tests import them from that module directly.
- Preserve runtime behavior and the existing tests. Operator rerun of `cargo fmt --check` and `cargo test` is required before acceptance.

## v0.0.41 — isolate native application lifecycle events

- Extract Tauri RunEvent and WindowEvent dispatch from the application composition module into `src-tauri/src/app/lifecycle.rs`.
- Keep Finder file opens, Dock reopen, drag/drop routing, macOS close-to-hide behavior and managed-server shutdown behavior unchanged.
- Keep `main.rs` as the thin composition root; the app module now delegates the event callback to its lifecycle submodule.
- Document the inward dependency direction and explain why no generic runtime trait was introduced for a single concrete backend.
- Rust formatting, unit tests and macOS lifecycle acceptance are pending operator execution; this change is not yet marked accepted.

## v0.0.40 — remove stale Copilot Chat auto-update registration

- Keep the default Tauri REH package free of the GitHub Copilot Chat extension, and remove its `builtInExtensionsEnabledWithAutoUpdates` entry from package-local `product.json` so the Workbench does not try to resolve an intentionally omitted extension from the gallery.
- Extend package verification and staging guards to reject a packaged product that still requests Copilot Chat auto-updates.
- Keep the fork-root `product.json` and upstream Workbench Chat/Agents source behavior unchanged.

## v0.0.39 — restore upstream Chat/Agents behavior and cancel suppression

- Restore root VS Code source files to the fork's pre-opt-out snapshot at `6a52c8127d2a99c245d9c2963f6c37120dd7ab40`: REH gulp packaging, product configuration, Chat setup contribution and common/web Workbench entry points.
- Remove the temporary Workbench feature-policy helper, split AI entry modules and their unit test.
- Remove the Tauri-only `tauriDisableBuiltInChat` package flag and all build, staging, release and runtime requirements for it.
- Remove persistent profile opt-out enforcement. For existing Tauri profiles previously forced to `chat.disableAIFeatures: true`, perform a one-time migration to `false`, then leave future changes to the user.
- Remove Chat/Agents suppression and Agent Host shutdown from the active roadmap. Keep the separate default Copilot Chat extension exclusion and retain the Tauri shell, its README and all unrelated Rust/macOS functionality.

## v0.0.38 — correct Rust build errors surfaced by operator validation

- Register Tauri commands using their full crate::commands::<feature>::<command> module paths so generate_handler! resolves the generated command glue instead of relying on imported aliases.
- Import the workspace path-opening router in the native menu module and import Unix PermissionsExt for executable-bit validation.
- Change workbench_url_or_queue to borrow paths and clone only when retaining a request in the pending-open queue, avoiding a moved-value error.
- Apply the rustfmt changes reported in workspace.rs and remove its unused Runtime import.
- Record the operator's successful REH package identity/metadata checks separately from the failed Rust compile. No successful Cargo test or Tauri runtime result is claimed by this commit.

## v0.0.37 — gate the Chat/Agents/Agent Host Workbench module graph

- Move common Chat, Agents, MCP, Remote Agent Host, Agent Plugin, session and remote-coding-agent contributions into a dedicated lazily loaded module.
- Move web-specific Agent Host, MCP and Agents Mode service registrations—including the eager Agent Host enablement service—into a separate lazily loaded module.
- Await both module imports only when `tauriDisableBuiltInChat` is absent or false; a Tauri product skips evaluation and registration entirely while normal VS Code products preserve the existing feature graph.
- Add a pure product-policy unit test and a source-graph verifier used by overlay validation and the REH build.
- Update the authoritative roadmap and explicitly leave REH build/package identity and macOS runtime acceptance pending; no local build or runtime test is claimed by this commit.

## v0.0.36 — master roadmap and Chat/Agents acceptance correction

- Add `tauri-shell/ROADMAP.md` as the authoritative end-to-end development plan, combining project history, current status, architecture, phase gates and the required evidence workflow.
- Audit the actual `workbench.common.main.ts` import graph and Agent Host registration path after the operator reported no visible UI change despite a successful build and launch.
- Correct the v0.0.35 documentation overstatement: Chat setup actions are suppressed, but all Chat/Agents entry points and Agent Host registrations are not yet gated. Full removal remains Phase 1 IN PROGRESS.
- Record the verified branch baseline `680a06e12053e048e97e6e030d88e80ae08510d3`; this documentation-only update does not claim a Workbench code fix or runtime acceptance.

## v0.0.35 — disable built-in Chat setup for Tauri REH

- Add the Tauri-only `tauriDisableBuiltInChat` product metadata flag and prevent `ChatSetupContribution` from registering setup agents, sign-in surfaces or the opt-in command.
- Enforce `chat.disableAIFeatures: true` in the isolated Tauri user profile so built-in Chat/Agents views are hidden and Agent Host does not start.
- Require the Tauri Chat flag in package verification, server staging, Rust build/runtime package validation and release-bundle verification.
- Keep Copilot Chat extension exclusion as a separate package policy; other VS Code build targets remain unchanged.

## v0.0.34 — feature-first Rust shell architecture and Tauri AI profile policy

- Reduce `main.rs` to a thin Tauri composition root and split application lifecycle, native commands, workspace routing, server bundle/profile and runtime subdomains into feature-owned modules.
- Encapsulate the managed server child, Workbench URL, pending Finder requests and runtime lock behind the `ServerProcess` API.
- Enforce the built-in AI opt-out in the Tauri-owned profile while preserving other user settings and JSONC comments.
- Document module boundaries and extend static architecture/regression checks.

## v0.0.33 — track the Tauri server resource directory

- Add the Git-allowed `README-placeholder.txt` under `src-tauri/resources/vscode-server-web/`, which is a configured Tauri bundle resource directory.
- Keep fresh-checkout debug `cargo test` from failing inside `tauri_build::build()` when the optional Web/REH payload has not yet been created.
- Extend the static validator to require the placeholder and its Git ignore exception.
- The placeholder is replaced by `copy-server-bundle.sh` when a complete server package is staged; runtime behavior is unchanged.

## v0.0.32 — server resolver regression validator correction

- Replace the obsolete `if let Ok(resource_dir) = ...` source-text assumption with a whitespace-tolerant check for the actual `let resource_dir = handle.path().resource_dir()` binding.
- Scope the development-before-packaged-resource ordering assertion to `resolve_server_directory`.
- Treat missing or changed source expressions as a failed regression check instead of an uncaught `ValueError`; runtime resolution behavior is unchanged.

## v0.0.31 — forward-compatible historical regression validation

- Parse the Rust test module's imported native menu model and enum symbols independent of line wrapping.
- Update v0.0.21 through v0.0.25 validators to accept the corresponding historical release or any newer v0.0.x successor while retaining their original feature assertions.
- Make apply-overlay.sh read its success version from OVERLAY-VERSION instead of reporting the historical v0.0.25 string.
- Keep historical tests useful as regression checks without requiring a validator rewrite at every overlay release.

## v0.0.30 — restore executable shell-script modes

- Mark every `tauri-shell/scripts/*.sh` file executable in the Git tree, including the Web/REH build, bundle copy and packaged browser-extension verifier scripts.
- Extend `validate-overlay.sh` to assert executable permissions for every operator shell script before checking syntax.
- Correct doubled newline escapes in icon preparation and validation messages so macOS Bash prints clean, separate output lines.

## v0.0.29 — Tauri icon generation and tracking

- Remove .gitignore rules that silently excluded the five Tauri bundle icon assets, leaving src-tauri/icons absent in fresh checkouts.
- Add prepare-icons.sh to invoke `cargo tauri icon ui/icon.svg` from the shell root only when a required output is missing.
- Keep validate-icons.sh read-only and give it an actionable missing-directory diagnostic.
- Make validate-overlay.sh prepare and validate PNG, ICNS and ICO assets before continuing.
- Add a static check that icon assets remain Git-trackable and the generator covers every configured output.

## v0.0.28 — release bundle validation correction

- Fix the v0.0.20 native-menu static validator to inspect the Rust test module's imported symbol names rather than one exact formatted import string. The reported 36-test Rust result confirms the native menu model is available to the test module.
- Separate executable bundle inputs from ordinary files: only `bin/code-server-oss` and `node` require executable permissions; `out/server-main.js` must exist as a regular file and is loaded by Node.
- Extend `validate-overlay.sh` to guard both rules against regression.
- Document the clean uninstall/profile-reset workflow. It backs up the app-specific profile before removing it and does not touch the VS Code source checkout or project folders.

## v0.0.21 — Native menu action-token casing correction

- Explicitly map the TypeScript Workbench payload field `actionToken` to the Rust `action_token` member; accept `action_token` as a compatibility alias.
- Extend the native menu deserialization test to assert top-level, nested submenu and Preferences action-token values, not merely successful model construction.
- Add a focused static regression validator and run it as part of `validate-overlay.sh`.
- The latest operator test report shows the runtime-lock release test passing; this release does not modify runtime-lock ownership behavior.

Rust compilation and all 28 tests must be rerun on the operator's macOS host. The static validator does not claim a Rust build or Workbench TypeScript bundle build.


## v0.0.10 — macOS Bash 3.2 diagnostics compatibility

- Replace Bash 4-only `${stream^^}` with portable `case` mapping in `diagnose-server-startup.sh`.
- Add an explicit macOS Bash 3.2 compatibility check to `validate-overlay.sh`.
- Add an isolated runtime smoke test for the startup diagnostics script so shell errors not detected by `bash -n` are caught.
- No Rust or VS Code upstream source changes; existing staged server files and user data remain untouched.

# Overlay change log

## v0.0.23 — grant scoped native-menu event listener permissions

- Add `core:event:allow-listen` and `core:event:allow-unlisten` to the existing `main-capability`, which is restricted to the local Workbench window and `http://127.0.0.1:*` remote origin.
- Keep the event ACL least-privilege; do not enable the broader `core:default` permission set.
- This permits `tauriNativeMenu.ts` to subscribe to `tauri-native-menu-command` and dispose its listener so native menu selections can be dispatched to the original Workbench actions.
- Extend static validation to assert both event permissions are present exactly in the local capability alongside the existing `sync_native_menubar` permission.
- Note: listener permission is required for menu action dispatch; it does not itself perform native menu synchronization, which is a separate `sync_native_menubar` invoke tested independently.


## v0.0.22 — native Web Inspector access

- Enable the Tauri Web Inspector explicitly for the main macOS WebView.
- Add **View → Toggle Developer Tools** and the `Cmd+Option+I` shortcut to the bootstrap native menu and retain it when the Workbench MenuRegistry replaces the menu tree.
- Toggle the Tauri `WebviewWindow` inspector only in debug builds; release builds do not expose the command or enable the private macOS inspector API.
- Document that the Rust terminal running `cargo tauri dev` remains the source for native-side logs and errors.
- Add static regression checks for config, menu retention, shortcut, and debug-only invocation.

## v0.0.3 — 2026-12-24

- Include working 32x32/128x128 PNG, 256px @2x PNG, multi-resolution ICNS and ICO assets so `generate_context!()` can compile during Tauri development.
- Remove an unused `Instant` import from the Rust process supervisor.
- Add `inspect-server-output.sh` to inspect candidate server directories and launchers without modifying VS Code source files.
- Improve build failure diagnostics and auto-detect a unique alternate `code-server-oss` package directory when copying server resources.

- Fix Tauri resource declaration to include a directory path and add a non-hidden placeholder file.
- Prevent the server build helper from repeating a failed package installation.
- Add direct remote pnpmfile hook diagnostics and full remote install log capture.
- Allow the Tauri dev splash screen to start before the remote server package is staged.
- Harden server copy helper and support an explicit source directory.

Validation is static only; Cargo build, VS Code Gulp build and WKWebView runtime acceptance remain pending on the development Mac.


## v0.0.4 — local REH package path correction

- Corrected the local Gulp package output: `build/gulpfile.reh.ts` writes to the checkout's parent directory as `vscode-reh-web-darwin-arm64`.
- Documented that `vscode-server-darwin-arm64-web` is the Azure pipeline's post-Gulp rename, not the local Gulp output path.
- Updated build, inspection and copy scripts to search both the local Gulp directory and the CI-renamed directory, preferring the local output.
- Build script reuses a valid existing package and does not rerun the successful Gulp build unnecessarily.
- Launcher name is read from `product.json#serverApplicationName`.
- Rust development-time server resolution now also checks the actual local Gulp sibling output and the optional CI-renamed sibling directory.


## v0.0.5 — Tauri RGBA icon correction

- Re-encoded all Tauri PNG bundle icons as 8-bit RGBA PNGs (color type 6). In v0.0.4, `32x32.png` was palette-indexed even though the other PNG sizes were RGBA; Tauri rejected it during `generate_context!()`.
- Added `scripts/validate-icons.sh`, a Python-standard-library validator for icon presence, PNG signature, dimensions, bit depth and RGBA color type.
- Updated the icon documentation to explain why a valid palette PNG is not accepted as a Tauri RGBA icon.

Validation performed: all three PNG icons decode as RGBA and their IHDR metadata matches the expected dimensions. A native macOS Cargo/Tauri build still needs to be rerun in the user's checkout.


## v0.0.6 — native macOS menu and workspace picker

- Add the native macOS app menu plus File, Edit, View and Window submenus using Tauri v2 menu builders.
- Restore standard Edit commands and macOS app/window actions after setting a custom menu.
- Add `tauri-plugin-dialog` and implement `File → Open Folder…` using the native folder picker.
- Convert selected local directories to `file://` URIs and append the VS Code Workbench `folder` query parameter while preserving the connection token.
- Add `View → Reload Workbench`.
- Add `diagnose-typescript-web-extension.sh` to inspect the TypeScript extension's browser entry and locate Extension Host logs.
- Record user-reported Phase 2 evidence and the remaining TypeScript activation failure.

Static source validation only; this environment does not contain Cargo/Rust, so the updated Tauri code has not been compiled here. The user must run `cargo tauri dev` on macOS and verify native menu behavior.


## v0.0.7 — build and package browser Extension Host bundles

- Root-caused the missing TypeScript browser entry against the fork's pinned commit `1e006e43`.
- Documented that root Gulp task `compile-web` is separate from `vscode-reh-web-darwin-arm64-min`; the REH target builds/packages the Node/main extension path but does not invoke browser bundle builds.
- Added `build-web-runtime-macos-arm64.sh` to run `pnpm run compile-web` before the REH web packaging target, then validate the resulting browser bundles.
- Kept `build-server-macos-arm64.sh` as a backward-compatible alias to the new ordered build.
- Added `verify-packaged-web-extensions.sh` to validate every packaged extension manifest's browser entry plus TypeScript's `extension.js` and `typescript/tsserver.web.js` assets.
- Updated server resource staging to fail if browser entrypoints are missing, preventing another incomplete Tauri bundle.
- Updated TypeScript diagnostics and Phase 2 evidence documentation; no upstream VS Code source files are modified by the overlay.

Static validation is performed in the packaging environment. The `compile-web` and REH Gulp build sequence must still be run on the user's Mac to verify the produced bundle for their exact checkout.


## v0.0.8 — post-build script fix and existing-build staging

- Fixed `build-web-runtime-macos-arm64.sh`: define `SCRIPT_DIR` from the script's own path before invoking the packaged-web-extension verifier.
- Added `stage-existing-server-bundle.sh` to reuse an already completed Gulp package without rerunning browser compilation or REH packaging.
- The stage-only flow locates the local Gulp or CI-renamed package, verifies all declared browser entries and TypeScript web assets, runs the launcher `--help` smoke test, and copies the full server tree into Tauri resources.
- Updated operator documentation to distinguish full rebuild from post-build staging.

Validation: all overlay shell scripts pass `bash -n`; overlay configuration/icon/static checks pass in the packaging environment. This does not claim that the user's local Rust or Tauri app has been rebuilt.


## v0.0.9 — server startup handshake and process supervision

- Read readiness messages from both stdout and stderr; do not assume the launcher/server version emits them on only one stream.
- Parse all observed VS Code startup forms: `Web UI available at http://...`, `Server bound to ...`, and `Extension host agent listening on ...`.
- Create a unique, private log directory for each process launch; remove append-mode ambiguity from previous startup attempts and record `logs/latest-session.txt`.
- Poll the launcher exit status while waiting for startup, distinguish early process exit, closed output pipes and timeout, and show more useful diagnostics.
- Verify that the reported port accepts a loopback TCP connection before navigating the WebView.
- On startup failure, stop the managed server rather than leaving its process group running.
- On app exit request and final exit, send SIGTERM to the dedicated process group, poll for shutdown, escalate to SIGKILL, then reap the launcher.
- Add `diagnose-server-startup.sh` for latest-session logs and process inspection.
- Retain random port allocation and the existing server bundle. No VS Code upstream source files are modified.

Static validation in the package environment is not a substitute for `cargo test`, `cargo tauri dev`, or a macOS process-lifecycle test. Cargo was unavailable in the packaging environment; the user must run native validation on the target Mac.


## v0.0.11 — single-instance runtime ownership and crash recovery

- Acquire an exclusive kernel-managed `flock` on the application runtime profile before mutating the shared token, user-data, server-data or extensions directories.
- Mark the runtime lock descriptor close-on-exec so server descendants cannot inherit and retain it after the Tauri parent exits.
- Persist a `starting` session UUID/executable record before spawn, then the launcher PID, PGID, session UUID and canonical server executable immediately after spawn; this also covers the spawn-to-PID-record crash window.
- Detect an unclean previous exit after the OS lock becomes available; verify the exact launcher/server-main command and session before signaling a stale process group.
- Use SIGTERM, bounded polling and SIGKILL escalation for verified stale groups; normal shutdown reaps the owned launcher while polling so its zombie entry cannot falsely keep the process group alive.
- Mark the ownership record stopped only after complete process-group shutdown is confirmed.
- Add Rust unit tests for record validation and exclusive lock behavior.
- Add `inspect-runtime-ownership.sh` and include the lock metadata in startup diagnostics.
- No upstream VS Code source files are changed.

Validation scope: shell/static checks are performed in the packaging environment. Native `cargo test`, double-start exclusion, graceful shutdown, and crash-recovery acceptance must be run on the user's macOS machine.


## v0.0.12 — process identity and shutdown ownership hardening

- Read and verify the recorded launcher PID when recovering a `running` session; require the matching PID/PGID row to be the recorded `code-server-oss` launcher with the session UUID.
- Continue to allow recovery through a verified `server-main.js` or Agent Host descendant when the recorded launcher has already exited, while requiring the same process group, exact server installation path and session UUID.
- Keep the `Child` handle in `ServerProcess` when process-group termination or launcher reaping is not confirmed. Do not clear the child slot or mark the runtime stopped on a failed shutdown attempt.
- Add regression tests for recorded PID matching, descendant recovery, PID-reuse rejection, startup-window recovery and Child-handle retention after simulated shutdown failure.
- Fixes the production `RuntimeRecord.pid` dead-code warning by using the recorded PID in recovery identity checks.
- No upstream VS Code source changes. Native Cargo tests and crash-recovery acceptance must be rerun on the user's Mac.


## v0.0.13 — Native Workbench dialogs and external URLs

Based on v0.0.12. Adds `withGlobalTauri`, a localhost-only remote Dialog capability, and a validated Rust `open_external_url` command using macOS LaunchServices via `/usr/bin/open`. Adds a guarded Workbench patch for native Open File, Open Folder, Open Workspace, multi-file selection, Save As, and external HTTP/HTTPS/mailto links. Native paths are converted through `pathService.defaultUriScheme` and the active remote authority. No supervisor or Copilot/authentication source changes. Actual macOS runtime and VS Code TypeScript build remain operator acceptance tests.


## v0.0.14 — persistent Workbench origin

- Replace per-launch `--port 0` with a loopback port allocated once and persisted in the Tauri app-data directory.
- Reuse the same scheme/host/port origin so browser-side theme and extension enablement state is not partitioned into a new origin on every launch.
- Fail closed when the persisted port is malformed or occupied rather than silently switching origins.
- Add Rust regression tests for stable port reuse, invalid metadata, and occupied-port handling.
- Preserve the existing connection-token query, user-data/extensions directories, single-instance lock, and crash recovery.


## v0.0.15 — macOS System Integration

- Added Finder Launch Services associations for `.code-workspace`, common source/text/image resources, and `public.folder` Open With support.
- Added macOS `RunEvent::Opened` handling for Finder and Dock file/folder opens, including queuing requests during server startup.
- Added native WebView drag/drop handling for Finder files and folders.
- Added single- and multi-file opening through the documented VS Code Web `payload/openFile` URI contract; file batches from different directories remain separate open-file entries, while folder/workspace opens retain their dedicated query parameters.
- Added Dock reopen and close-window-to-hide lifecycle behavior while preserving Cmd+Q process cleanup.
- Added native app menu entries and Cmd-based accelerators for Open File, Open Folder, Open Workspace, Reload, Close, and Quit.
- Registered the Tauri notification plugin and used its built-in Web Notification API adapter; added a native test-notification menu item without overriding `window.Notification`.
- Raised Rust MSRV to 1.94 for the Tauri notification plugin.


## v0.0.16 — Tauri WindowEvent compile compatibility

- Add `..` to the `RunEvent::WindowEvent` pattern to account for Tauri 2.13's non-exhaustive event variant while preserving the existing `main` window DragDrop and CloseRequested handling.
- Remove the unused `use uuid::Uuid;` import; UUID call sites remain fully qualified.
- Extend static validation with regression checks for both changes.
- No behavior changes to Finder routing, file associations, drag/drop, Dock lifecycle, notifications, menus, Workbench origin persistence, or runtime process ownership.


## v0.0.17 — Finder remote URI construction and macOS canonical-path test fixes

- Construct `vscode-remote://` file URIs from the percent-encoded path of a `file://` URL instead of mutating the special `file` scheme; the `url` crate rejects that scheme transition by design.
- Preserve the Workbench host and port, including bracketed IPv6 authorities, while retaining percent-encoded spaces and UTF-8 path characters.
- Update Finder folder, workspace and common-parent tests to compare against filesystem-canonical paths. macOS resolves `/var/...` temporary paths to `/private/var/...`; both identify the same filesystem location, but URL expectations must use the canonical path used by the implementation.
- Add static regression checks for safe remote URI construction, IPv6 authority formatting, canonical path assertions and UTF-8 percent encoding.
- Preserve v0.0.16 Finder, Launch Services, drag/drop, Dock, notifications, menus, stable Workbench origin, native dialogs and external URL handling.
- Native `cargo test` and macOS Finder acceptance must be rerun on the target Mac.


## v0.0.18

- Correct Finder `folder` and `workspace` query serialization to use absolute paths on the remote Workbench authority instead of `file://` URIs.
- Correct common-parent folder context for Finder-opened files.
- Add tests that reject `file://` values in remote folder/workspace query parameters.

## v0.0.19 — MenuRegistry-driven native macOS menubar

- Replaced the fixed, reduced File/Edit/View menu with a live native menu tree resolved from VS Code `IMenuService` and `MenuRegistry`.
- Added the original top-level File, Edit, Selection, View, Go, Run, Terminal, Window and Help menus, plus the Code - OSS application menu and Preferences submenu.
- Preserves menu visibility (`when`), enabled state (`precondition`), checked/toggled state, nested submenus, group separators, localized labels and single-stroke native accelerators.
- Sends native selections back to the Workbench and invokes the original `MenuItemAction.run()` so command arguments and command semantics remain in VS Code.
- Re-synchronizes when `MenuRegistry` contributions or resolved menu state changes, including extension-provided menubar contributions.
- Added GitHub fork latest-release/download links to Preferences and Help.
- Updated README and prepared a GitHub Release description for the fork.

The bridge mirrors VS Code's registered native-menubar menu contributions. It does not add features omitted from the Web/REH target and cannot make Electron-only services available in a Tauri/Web runtime.

Overlay v0.0.19:
- Add a live native macOS menubar sourced from VS Code Web Workbench `MenuRegistry`/`IMenuService` contributions.
- Mirror File, Edit, Selection, View, Go, Debug/Run, Terminal and Help menu actions, nested submenus, separators, enabled/toggled state, localized labels and native-compatible keybinding accelerators.
- Preserve original Workbench command semantics by dispatching native selections to each resolved `MenuItemAction.run()`.
- Refresh the native menu on menu registry, resolved menu and keybinding changes; serialize updates and use unique action tokens to avoid stale callback races.
- Include macOS application/Preferences and Window menus, GitHub fork release links, an idempotent fork README download/update section, and a GitHub Release draft.
- Live GitHub publication remains an operator action; attach a tested macOS DMG to the prepared v0.0.19 release draft.


## v0.0.20 — Native menubar acceptance corrections

- Import `NativeMenuModel` into the Rust test module so the nested-menu and unknown-variant deserialization tests resolve the type in scope.
- Explicitly copy the recommended commit message to the target checkout root and verify the copied file is non-empty.
- Update the static validator to check the Rust test import and commit-message copy contract.
- Keep the v0.0.19 GitHub Release text as a publication draft; no live GitHub publication or binary release is performed.
- Preserve all existing project files during overlay application by using additive `cp -R` copies, not a destructive directory mirror.

The v0.0.19 apply and validation scripts do not contain a deletion step for `Cargo.lock` or `gen/schemas`. Any such deletions should be reviewed as pre-existing or externally introduced worktree changes and restored only when unintentional.


## v0.0.24 — correct VS Code native keybinding accelerator API

- Replace the nonexistent `ResolvedKeybinding.getElectronAccelerator()` call with the fork's actual `getElectronMenuAccelerator()` API.
- Omit multi-stroke chords from native menu accelerators; the focused Workbench continues to process its normal chord sequences.
- Isolate accelerator resolution so an unsupported shortcut cannot abort serialization of the entire native menubar.
- Correct the v0.0.20 historical static validator and menubar integration documentation to assert the real API name.
- Rebuild the VS Code Web/REH runtime and restage its bundle after applying this patch; the changed TypeScript bridge is compiled into Workbench JavaScript.

- Run historical regression validators once from the ordered validation runner instead of recursively re-running earlier validators, avoiding exponential duplicate validation output.


## v0.0.25 — server bundle identity and debug resolution

- Use rsync checksum comparison when staging the Web/REH package so files are refreshed even when size and modification time are unchanged.
- Read source and destination `product.json` commit/version values and fail the staging operation if the copied package identity differs.
- In debug builds, prefer the current adjacent Web/REH build output before the Tauri `target/debug/resources` snapshot; keep packaged resources as the release path and debug fallback.
- Log the canonical server package path selected at application startup to make future package selection diagnosable.
- Preserve the stable Workbench origin, app-data profile, extensions, runtime locks, and existing process lifecycle behavior.

## v0.0.26 — Copilot Chat omitted from the default Tauri runtime

- Add the opt-in build flag `VSCODE_TAURI_DISABLE_COPILOT=1` to the macOS Tauri Web/REH build script.
- Exclude only `extensions/copilot` from the `reh-web` package when that flag is enabled; normal Code - OSS builds and the source extension remain unchanged.
- Remove `defaultChatAgent` from the Tauri-packaged `product.json` so the default Copilot chat integration is not selected.
- Make the packaged-web verifier and server staging script fail closed if the Copilot extension or default-agent metadata is present.
- Update the root README as the default Tauri desktop introduction and correct the previous contradictory DMG instructions.
- Preserve existing per-user extensions, settings, and application data.

Validation in this change is limited to source-level regression checks and shell syntax checks. The operator must rebuild the Web/REH package and run the Tauri Rust and macOS application acceptance tests.

## v0.0.27 — production release bundle integrity

- Add a build-time release gate for the staged Web/REH server package, including product commit/version metadata, required runtime files, executable permissions, Copilot exclusion, and arm64 Node architecture.
- Embed the staged Web/REH commit/version into the Rust binary.
- Validate the selected server package's metadata, launcher, Node runtime, server entrypoint, extension roots, and Copilot policy before process launch.
- Restrict production server resolution to the packaged Tauri app resources; reject VSCODE_TAURI_SERVER_DIR and all source-checkout fallbacks in release builds.
- Add verify-release-bundle.sh to verify the produced .app's resource layout, source/package identity, executable architectures, required files, and browser extension entrypoints.
- Add Rust tests for identity matching and incomplete/mismatched package rejection.
- Add production packaging and operator acceptance documentation.

Static source validation has been added. Native Cargo tests, the Apple Silicon release build, and verification of the resulting .app must be run on the operator's Mac.
