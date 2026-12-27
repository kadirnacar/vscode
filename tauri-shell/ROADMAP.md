# Tauri Shell — Master Development Roadmap

**Authoritative project plan:** this document is the source of truth for sequencing, implementation status and acceptance. Detailed historical notes remain in CHANGELOG-OVERLAY.md, implementation gates in docs/IMPLEMENTATION-PLAN.md, operator evidence in docs/VALIDATION.md and docs/PHASE-2-ACCEPTANCE.md, and architectural decisions in docs/DECISIONS.md.

**Roadmap revision:** 0.0.107  
**Baseline branch:** feat/tauri-shell-clean-start  
**Latest operator-verified source baseline before v0.0.65:** 767205387302580d0c20d8ec740b91298736f197  
**Audit date:** 2026-12-27  
**Current target:** macOS Apple Silicon (aarch64), Tauri v2, Rust native shell, VS Code Web/Remote Extension Host (REH) runtime.

---

## Current focus — Rust module visibility and shared-state audit (Phase 1) (v0.0.107)

The shared-origin multi-instance process lifecycle in §2.19 is now **USER-VERIFIED PASS (2026-12-27)**. Operator snapshots proved two distinct Tauri processes holding separate window leases against one REH process, one localhost origin/listener and one stable connection-token fingerprint. Both shutdown orders were exercised: closing the secondary while the primary remained, and closing the REH-owner/primary first while the secondary remained. In both cases the shared REH stayed available to the surviving window; quitting the final window released all leases, stopped the REH process group and removed the listener. See [MULTI-INSTANCE-RUNTIME-V0.0.76.md](docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md) and [VALIDATION.md](docs/VALIDATION.md).

The operator now reports **§2.20 repeated empty-workspace navigation FULL PASS (2026-12-27)**: Close Folder → empty Workbench → open another folder works repeatedly in both primary and secondary Tauri windows. The runtime used repository HEAD `b5a9eada7fe4240399ca17558a43b10b18f997f5`, overlay `0.0.102`, and staged REH package commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23` / version `1.152.0`. §2.19 shared-origin multi-instance process lifecycle is also USER-VERIFIED PASS. The operator also confirms **§2.16 native macOS menubar interaction FULL PASS (2026-12-27)**: all menu sections and menu-test actions are accepted, including the Code - OSS application menu. The operator reports `validate-overlay.sh`, `cargo fmt --check` and `cargo test` all PASS. The menu matrix is closed; do not repeat this acceptance step. §2.17 stable macOS Keychain identity is now **USER-VERIFIED FULL PASS (2026-12-27)**. After a Rust source relink the executable was signed with the stable Apple Development identity; the next launch reused the signature; strict codesign verification passed for `com.kadirnacar.code-tauri`; GitHub authentication remained active and no application Keychain access/password prompt appeared. The accepted binary CDHash is `d06dd6bc4d1e7eac8552dcd6abe730d4e134cf85`. The operator confirms **§2.19 cross-window Workbench acceptance FULL PASS (2026-12-27)**: New Window starts with an empty Workbench while leaving the originating project unchanged; settings, theme, installed extensions and GitHub authentication are visible and usable in both windows; and separate folders can be opened and closed independently while the shared REH/origin remains usable. The operator also confirms **§2.21 Reload Window acceptance FULL PASS (2026-12-27)** through both the Command Palette and extension command API, with the current project restored and the same REH process/origin reconnected. These close the current cross-window and reload runtime gates. The next implementation priority is Phase 1 typed domain errors and consistent structured diagnostics at process/package boundaries.


The strict macOS dependency-install failure persists after serializing the build and remote native pnpm roots. The direct Node smoke test of remote/.pnpmfile.mjs and hooks.updateConfig({}) passes, but the actual pnpm install still fails with ERR_PNPM_PNPMFILE_FAIL / Broken pipe (os error 32). pnpm 12.26.0 source shows that a broken pipe may arise while the CLI writes a request to its NodeWorker stdin; this indicates that the worker closed before accepting the request, rather than proving the hook body threw. v0.0.97 restores normal postinstall scheduling and adds minimal CommonJS, ESM, and real-TypeScript-import NodeWorker probes to diagnose-remote-pnpm-hook.sh. The operator must run the expanded diagnostic and share its probe matrix before a hook bypass or environment change is considered. The v0.0.95 STEP 18 source corrections remain in place and await operator validation.

- [x] Remove the superseded versioned workspace-route and action/menu tracing patchers.
- [x] Preserve same-WebView empty-workspace navigation and separate-process New Window semantics in one patcher.
- [x] Add focused URL-state and startup-stage helper tests.
- [x] Instrument BrowserMain, IndexedDB, profile, workspace/storage and user-data startup stages only in Tauri.
- [x] Operator static overlay/native-menubar contract validation was included in the v0.0.101 full static validator (`[PASS] Overlay static validation complete`); a fresh current-source run remains a separate preflight for §2.16.
- [x] Operator rebuilt/restaged Web/REH and confirmed the package commit/version used for §2.20 (1.152.0; exact commit recorded in `docs/VALIDATION.md`).
- [x] Repeated runtime navigation now passes; no storage workaround, IndexedDB edit or user-data reset was needed. Startup-stage log lines were not separately supplied.
- [x] Runtime-accept repeated empty-workspace/open-folder transitions in both primary and secondary Tauri windows (operator-reported PASS, 2026-12-27).

**Acceptance state:** §2.20 runtime navigation is USER-VERIFIED PASS. Current-source Cargo checks and a fresh static/Web build remain separate gates; §2.16 interactive native-menubar acceptance is the next runtime task.

## 1. Product vision and non-negotiable constraints

Build a native-feeling macOS application around the existing VS Code Workbench without turning the upstream VS Code project into a long-lived fork of the Electron desktop shell.

The application has three main runtime layers:

1. **Tauri/Rust shell:** native window and menus, macOS integration, application data ownership, secure local server startup, process supervision and shutdown.
2. **WKWebView Workbench:** the VS Code web Workbench, editor, panels, integrated terminal UI and browser-side extension experience.
3. **Local REH server:** the Node-based VS Code server, Extension Host, PTY Host, file access, language/debug services and server-side extension runtime.

The first production target is macOS arm64. Other architectures and operating systems remain future targets until they have their own build and acceptance evidence.

### Source and compatibility rules

- Keep the Tauri implementation under the top-level **tauri-shell/** directory.
- Do not remove or repurpose upstream Electron, CLI, browser, extension or build-system code to make the Tauri target work.
- Tauri-specific behavior must be selected by an explicit Tauri-only build or product capability. A normal VS Code build must retain its existing behavior.
- Prefer narrow adapters and composition over broad upstream rewrites.
- Do not introduce abstraction layers without a real substitution, testing or ownership boundary.
- Keep built-in VS Code Chat, Agents, Agent Host, Remote Agent Host, MCP and the Copilot Chat extension/product behavior aligned with the fork's upstream defaults. Do not add Tauri-specific feature suppression, extension exclusion or product-metadata rewriting.
- Rust modules own cohesive state and behavior. Keep the entry point thin; use encapsulation, composition and traits only at meaningful boundaries.
- Preserve user settings, workspaces, installed extensions and application data unless a migration or destructive operation is explicitly requested and backed up.
- Never infer successful functionality from a successful compile alone.
- Every acceptance claim must identify its evidence source: automated test, static validator, user-supplied runtime result or release artifact inspection.

### User data and privacy rules

Tauri uses its own application-data directory and does not reuse a normal VS Code profile. The application must preserve unrelated settings and user content while enforcing only the product policies that are explicitly part of this Tauri target. Feature disablement must not be implemented by indiscriminately deleting profile databases or workspace content.

---

## 2. Repository and build baseline

### Repository

- GitHub repository: https://github.com/kadirnacar/vscode
- Working branch: **feat/tauri-shell-clean-start**
- Local checkout reported by the operator: **/Volumes/Veri/github/vscode-tauri-port-clean-start**
- Local REH package reported by the operator: **../vscode-reh-web-darwin-arm64**
- Tauri project root: **tauri-shell/**
- Rust crate: **tauri-shell/src-tauri/**

### Pinned build inputs observed in this fork

- Node.js: **24.23.0** from the repository .nvmrc.
- pnpm: **12.26.0** from the root packageManager field.
- REH target: **vscode-reh-web-darwin-arm64-min**.
- Local package output: **../vscode-reh-web-darwin-arm64/**.
- Server launcher: **bin/code-server-oss**.
- Tauri application identifier: **com.kadirnacar.code-tauri**.

Always read the current checkout's .nvmrc and packageManager before building. These values are the audited baseline, not permission to ignore future upstream changes.

### Required build sequence

From the VS Code repository root:

~~~bash
nvm install
nvm use
corepack enable
corepack pnpm install --frozen-lockfile

./tauri-shell/scripts/validate-overlay.sh
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh

cd tauri-shell/src-tauri
cargo fmt --check
cargo test
cd ..
cargo tauri dev
~~~

The Tauri Web/REH build script first runs the idempotent Workbench patchers in `tauri-shell/scripts/`. They add the native file dialog and external URL bridges and register `tauri-shell/workbench/tauriNativeMenu.ts` before `compile-web`. The first run changes tracked VS Code Workbench source files; inspect `git diff` before committing. These adapters require the Tauri WebView API and leave standard non-Tauri runtime behavior on its existing path.

The Web/REH build and the Tauri Rust build are separate deliverables. If Workbench TypeScript sources or the product metadata change, rebuild the Web/REH runtime and restage it. If Rust sources or Tauri configuration change, rebuild the Tauri application. A Tauri rebuild alone does not compile changed Workbench TypeScript.

During development, verify which server directory the Rust resolver actually selected. Do not assume that the staged resource copy is active when a sibling development package is present.

---

## 2.1 Clean-start Workbench integration pipeline (v0.0.50)

The clean-start archive retained the Rust native command layer and its documentation but omitted the Workbench-side patch assets that connect VS Code's web Workbench to those commands. The overlay now owns those integration assets under `tauri-shell/` and the Tauri REH build applies them idempotently before `compile-web`.

- [x] Restore the native file/folder/workspace/save dialog and validated external-URL patcher under `tauri-shell/scripts/`.
- [x] Restore the MenuRegistry-driven native macOS menubar source under `tauri-shell/workbench/` and its Workbench entry-point patcher.
- [x] Make `build-web-runtime-macos-arm64.sh` apply both patches before compiling the web runtime.
- [x] Replace obsolete root-`patches/` validator dependencies with current-source anchor checks, isolated idempotence fixtures and native-menu IPC/ACL checks.
- [ ] Operator rerun of `validate-overlay.sh` on the clean-start checkout.
- [ ] Rebuild and stage the Web/REH runtime; confirm the TypeScript build passes with both Workbench bridges present.
- [ ] Runtime-accept native File/Folder/Workspace/Save dialogs, external HTTP/HTTPS/mailto handling, and all ten native menu sections and representative actions.

The patchers modify only the Tauri web build's Workbench source inputs. They do not modify `build/gulpfile.reh.ts`, root `product.json`, root `README.md`, or upstream Copilot/Chat/Agents packaging policy. The generated TypeScript source diff remains visible for review.

## 2.2 Packaged browser-extension manifest verification (v0.0.54)

The operator’s latest Web/REH build log shows both `vscode-reh-web-darwin-arm64-min-ci` and `vscode-reh-web-darwin-arm64-min` completing. The post-build browser-extension verifier then failed to parse every packaged `package.json` because its Python script called `json.loads` without importing `json`; this is a verifier defect, not evidence that the extension manifests are malformed. The two required TypeScript browser assets were present. The same overlay run reported a missing architecture-boundary documentation check; v0.0.54 makes the canonical module paths explicit and prints any missing path when that check fails.

- [x] Import Python’s standard-library `json` module in the packaged browser-extension verifier.
- [x] Add an isolated verifier fixture containing a browser extension manifest and both required TypeScript assets; run it from `validate-overlay.sh`.
- [x] Make the architecture note name the three guarded feature paths and make the validator report each missing path.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Confirm all packaged browser extension manifests and entrypoints pass against the real REH output.

## 2.3 Release-runtime source validation follows the modular Rust boundary (v0.0.55)

The operator rerun confirmed all 20 packaged browser extension entrypoints and both required TypeScript web assets. The remaining five static release-runtime checks failed because the validator read `src/main.rs` as the runtime source, even though that file is intentionally a thin composition root. The actual package-identity checks, executable validation, production override rejection, Tauri resource resolution and canonical path-containment guard live in `src/server/bundle.rs`, which the validator already receives separately. v0.0.55 points those checks at the owning module instead of the composition root. No Rust runtime behavior is changed.

- [x] Keep `main.rs` out of release-runtime implementation checks.
- [x] Evaluate all five runtime contracts against `server/bundle.rs`.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` against v0.0.55; the latest pasted full run preceded this validator correction.
- [x] Run `cargo test`: **39 passed, 0 failed, 0 ignored** (operator output, 2026-12-26).
- [ ] Confirm `cargo fmt --check` separately; its output was not included in the supplied result.

## 2.4 Tauri notification IPC and REH response CSP (v0.0.56)

The first macOS runtime log showed that the Workbench reached its authenticated localhost origin and connected to the renderer and Extension Host sockets, but Tauri's notification plugin could not use its `ipc://localhost` custom-protocol request because the REH response's `connect-src` policy allowed only the upstream browser sources. `tauri.conf.json` already allows Tauri IPC for Tauri-owned assets, but the Workbench document is served by the separate REH HTTP server and receives its own CSP response header from `src/vs/server/node/webClientServer.ts`.

- [x] Add an idempotent Tauri overlay patcher for the REH server's Workbench CSP source.
- [x] Keep the policy unchanged for normal REH sessions; append `ipc:` and `http://ipc.localhost` only when `VSCODE_TAURI_ENABLE_IPC_CSP=1`.
- [x] Set that environment flag only on the REH child process launched by the Tauri Rust shell.
- [x] Add an isolated patcher fixture and idempotence check to the Workbench integration validator.
- [x] Restore the tracked `README-placeholder.txt` resource marker removed when the operator staged the real server package, so fresh checkouts remain buildable before staging.
- [x] Operator rebuilt and restaged the identity-verified 1.152.0 REH package; the native-menu test notification now succeeds without the prior IPC/CSP error.
- [x] Operator runtime confirms GitHub provider registration, successful GitHub sign-in and working Agent Host agent execution after the v0.0.57 activation-order correction.
- [x] Operator confirms that the session-bound Skills list is visible after GitHub sign-in.
- [x] Operator confirms that installed Skills, MCP servers and installation receipts are visible in the list.
- [ ] Verify that the same inventory is restored after a full Tauri application restart.

The `vsda.js` / `vsda_bg.wasm` 404s are not treated as a Tauri packaging regression: the OSS REH package does not include that optional Microsoft VS Code debug-handshake module. Missing source maps are diagnostics-only unless a separate runtime failure is observed.

## 2.5 GitHub authentication activation ordering on Web server-distro (v0.0.57)

The packaged browser verifier confirms that the GitHub Authentication browser entrypoint is present. The runtime nevertheless reports that provider `github` does not register within AuthenticationService's five-second fallback window. Source inspection found that `DefaultAccountProvider.whenDefaultAccountAuthenticationProviderAvailable()` explicitly requests Immediate activation for every remote authority. In the Web `server-distro` topology, the Remote Extension Host is still starting at this point; Immediate activation may defer the event to a not-yet-ready remote host while the caller continues waiting for provider registration.

- [x] Add an idempotent Tauri Web/REH build patcher scoped to `isWeb && productService.embedderIdentifier === 'server-distro'`.
- [x] Use normal activation in that one environment so the remote host can receive the authentication event after it is ready.
- [x] Keep Immediate activation unchanged for desktop remote connections and non-server-distro environments.
- [x] Add an isolated fixture that verifies the conditional path and patch idempotence.
- [x] Operator runtime confirms that the GitHub Authentication extension activates and the provider registers without the previous five-second timeout.
- [x] GitHub sign-in succeeds; the user confirms an authenticated session and successful Agent Host agent execution.
- [x] Operator confirms that the session-bound Skills list appears after GitHub sign-in.
- [x] Operator confirms that Skills, MCP servers and installation receipts are visible after GitHub authentication.

Do not increase the upstream five-second timeout or suppress GitHub Authentication/Chat/Agents/Agent Host/MCP to hide this issue. If the timeout remains after this change, inspect **Developer: Show Logs… → Extension Host (Remote)** to capture the underlying extension activation exception.

## 2.6 Post-authentication Skills/MCP inventory refresh (v0.0.58)

The operator confirmed that GitHub Authentication activates, sign-in succeeds, the Agent Host agent runs, and the Skills list becomes visible after sign-in. The outstanding path is the separate session-bound installation inventory for installed Skills and MCP servers. Source tracing showed that AgentHostContribution awaits the authentication RPC to Agent Host, while AgentHostCustomizationMarketplaceInstallProvider only invalidates its CustomizationInventoryLoader for runtime customization changes and host lifecycle events. It does not observe completion of the Workbench-to-Agent-Host authentication handoff. An initial unauthenticated inventory read can therefore remain cached after a successful sign-in.

- [x] Add an idempotent Tauri-only patcher that relays a no-secret authentication-completed event from AgentHostContribution to the Marketplace installation provider.
- [x] Trigger inventory invalidation after initial Agent Host authentication and after default-account, authentication-provider and authentication-session changes complete their server authentication attempt.
- [x] Keep token resolution, authentication RPCs, hidden SDK policy-session verification and all upstream authentication timeouts unchanged.
- [x] Subscribe the existing Marketplace onDidChange event to the authentication invalidation so the current CustomizationInventoryLoader performs its normal refresh.
- [x] Add isolated patcher-fixture coverage for source anchors, both-side wiring and idempotence; include the patcher in the Workbench and overlay validators.
- [x] Apply the patcher in the Tauri Web/REH build before compile-web.
- [ ] Operator runs validate-overlay.sh and the Web/REH build, then stages the rebuilt server distribution.
- [x] Operator confirms installed Skills, MCP servers and their installation receipts are visible in the Tauri Workbench.
- [ ] Verify that the list is restored after a full application restart using the persisted GitHub session.

The signal carries no credential, token or account data. Ordinary browser builds and non-Tauri server-distro sessions retain their upstream source behavior because the patch is only applied by the Tauri build script.

## 2.7 Persistent GitHub authentication through macOS Keychain (v0.0.59)

The Tauri Web/REH Workbench uses a narrow native Keychain-backed secret-storage provider. Secret values remain in Keychain rather than WebView localStorage, user-data files or logs. The provider is selected only when the Tauri invoke API is present; ordinary browser and non-Tauri remote behavior remains unchanged.

- [x] Add the four scoped Keychain commands and Workbench secret-storage adapter.
- [x] Preserve the stable application identifier and keep credentials out of Rust memory/logging.
- [x] Add Rust validation and static permission/source checks.
- [ ] Keep full-restart authentication persistence in the current macOS acceptance set.

## 2.8 Branch README, staged-resource validation and cross-platform feasibility audit (v0.0.60)

The root README now introduces this branch as a Tauri port rather than presenting only the upstream Code - OSS project description. It documents the product layers, current native/runtime features, measured trade-offs, exact macOS Apple Silicon build sequence, production download status and platform compatibility boundaries. The original upstream Code - OSS project information remains below the Tauri introduction.

The operator's v0.0.59 validator run passed its shell, startup diagnostics, Tauri configuration/permission and icon checks, then failed because the resource placeholder was absent. The resource staging script explains the failure: `copy-server-bundle.sh` uses `rsync -a --delete`, which intentionally removes the tracked placeholder when it stages a real server distribution. The validator now treats these as two valid, mutually exclusive states:

- Fresh checkout: `README-placeholder.txt` must exist and remain explicitly unignored so a debug Cargo build can run before server staging.
- Staged checkout: the actual REH package must provide the executable `bin/code-server-oss` and `node`, `out/server-main.js`, `node_modules/`, `extensions/` and passing browser-extension asset verification. The placeholder is not required after successful staging.

- [x] Rewrite the root README with branch-specific Tauri product, build, release and compatibility information.
- [x] Keep the upstream Code - OSS README material available below the Tauri project section.
- [x] Audit current Rust/build sources for OS-specific blockers and document Windows/Linux port sequences.
- [x] Correct `validate-overlay.sh` to validate the fresh-checkout placeholder or a complete staged server package.
- [x] Record the correction in CHANGELOG-OVERLAY.md and docs/VALIDATION.md.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` on the updated branch.
- [ ] Operator rerun of `cargo fmt --check` and `cargo test`; documentation/static shell changes do not replace native compilation evidence.

No production Tauri installer is declared available by this revision. The GitHub Releases page is the canonical future download location; Phase 5 gates still require release build, artifact inspection, signing/notarization and clean-machine acceptance.

## 2.9 Marketplace authentication-refresh validator fixture setup correction (v0.0.61)

The operator reran the v0.0.60 instructions on macOS. The staged REH resource gate and all 20 packaged browser extension entrypoints passed. `cargo fmt --check` completed without diagnostics, and `cargo test` passed **41/41**. The overall overlay validator then stopped in `validate-workbench-integration.py`: the Marketplace auth-refresh fixture creates two source files in the same `agentHost` directory, but called `Path.mkdir(parents=True)` twice without `exist_ok=True`, raising `FileExistsError` on the second call. This is a test-fixture setup defect, not a Workbench patcher or runtime failure.

- [x] Make both fixture directory-creation calls idempotent with `exist_ok=True`.
- [x] Keep the two fixture source files and their existing patch/idempotence assertions unchanged.
- [x] Record the operator's 41/41 Cargo test result and formatting check in docs/VALIDATION.md.
- [x] Operator reran `./tauri-shell/scripts/validate-overlay.sh` on v0.0.61; all Workbench fixtures, integration checks, release-bundle source checks and final overlay static validation passed (2026-12-26).
- [ ] Re-run Cargo formatting/tests only if the operator wants a full version-matched evidence set; the v0.0.61 source delta is confined to the Python validator plus version/docs.

## 2.10 Full overlay static validation accepted by operator (v0.0.62)

The operator pulled the v0.0.61 fix and reran `./tauri-shell/scripts/validate-overlay.sh` on macOS. The complete script reached its final success marker.

- [x] Fresh/staged Tauri server-resource validation passed for the real staged package.
- [x] All 20 packaged browser extension entrypoints passed, including GitHub Authentication.
- [x] Both required TypeScript browser assets passed.
- [x] Native dialog/external URL, REH CSP, GitHub activation, Marketplace inventory refresh and Keychain patcher fixtures passed.
- [x] Patcher idempotence checks passed for the applied integrations.
- [x] Native menu DTO/IPC/permission and Rust architecture boundary checks passed.
- [x] Release bundle source checks passed, including macOS arm64 target restrictions, Node architecture validation, staged identity and resource containment.
- [x] Final output: `[PASS] Overlay static validation complete`.
- [ ] Build and package a fresh Web/REH runtime after the applied Tauri Workbench patchers, then stage it and inspect package identity.
- [ ] Re-run `cargo fmt --check` and `cargo test` on the latest pulled revision if a version-matched operator evidence record is required; the previously supplied run passed formatting and **41/41 Rust tests**, and v0.0.61 changed only the Python validation fixture plus documentation/version records.
- [x] Operator confirmed GitHub session persistence across a full application quit/relaunch; see §2.11.
- [ ] Build and stage a fresh Web/REH package after the Workbench patchers and record its identity.
- [ ] Run `cargo fmt --check` and `cargo test` against the current revision for version-matched native evidence.

This acceptance is for static overlay validation. It does not certify the Web/REH compilation, Rust compilation after the latest revision, macOS runtime behavior, signing/notarization or production release.

## 2.11 GitHub session persistence accepted (v0.0.63)

On 2026-12-26, the operator confirmed that GitHub authentication remained available after a full Tauri application quit and relaunch. This is runtime evidence for the macOS Keychain-backed secret-storage path; it does not imply workspace-navigation acceptance.

- [x] GitHub sign-in restored after full application restart in the tested development runtime.
- [ ] Recheck persistence after the current runtime baseline is rebuilt.

## 2.12 Extract application startup orchestration into a dedicated coordinator (v0.0.64)

The existing app.rs mixed Tauri builder composition with server package resolution, profile/lock preparation, token/log creation, process spawning and readiness-driven Workbench navigation. The architecture plan called for a feature-owned startup module while keeping process ownership within server::runtime.

- [x] Add app/startup.rs with an explicit StartupContext and separate prepare / launch stages.
- [x] Represent non-error startup exits explicitly with StartupPreparation::Handled for the missing development package and existing-instance cases.
- [x] Keep app.rs as the thin Tauri builder/composition root and preserve the separate app/lifecycle.rs event adapter.
- [x] Keep RuntimeLock, ServerProcess, output readiness, shutdown and crash recovery owned by server::runtime.
- [x] Extend validate-overlay.sh to enforce the startup module boundary and thin composition root.
- [x] Update the modular Rust architecture and package inventory.
- [ ] Operator runs ./tauri-shell/scripts/validate-overlay.sh and confirms the startup module/static boundary checks pass.
- [ ] Operator runs cargo fmt --check and cargo test against v0.0.64; no compile or test result is claimed by this source change.
- [ ] Re-run cargo tauri dev and smoke-test Workbench startup, GitHub persistence and Cmd+Q shutdown.

This increment is a structural refactor only. It must not be treated as accepted until the macOS Rust and runtime checks complete.

## 2.13 Fix startup coordinator runtime type mismatch (v0.0.65)

The operator built and staged the Web/REH package successfully, then reported that Cargo compilation failed after the startup refactor. The new coordinator was generic over every `Runtime`, while its existing server APIs (`resolve_server_directory`, readiness monitoring and managed shutdown) intentionally use Tauri's default Wry runtime type. Rust rejected four `AppHandle<R>` arguments where the APIs require the default `AppHandle<Wry>`.

- [x] Remove the unnecessary generic runtime parameter from `StartupPreparation`, `StartupContext`, `initialize`, `prepare` and `launch`; use Tauri's default Wry `App` / `WebviewWindow` types to match the established server API.
- [x] Apply the formatting corrections reported by `cargo fmt --check`.
- [x] Extend static validation to protect the default-Wry type contract.
- [x] Confirm the staged Web/REH package identity `dc94ba35ea0b6b5bf5f64b2e81232b381f2ef7e1 / 1.152.0` matches the source baseline for Workbench assets. The diff from that package commit to the pre-fix v0.0.65 source contained only `app/startup.rs` and `validate-overlay.sh`; no Workbench or REH build inputs changed, so rebuilding Web/REH is not required for this Rust-only correction.
- [ ] Operator reruns `cargo fmt --check` and confirms it emits no diff.
- [ ] Operator reruns `cargo test` and confirms all tests pass.
- [ ] Run `cargo tauri dev`; confirm the server starts and Workbench loads.
- [ ] Recheck GitHub persistence across full restart and Cmd+Q process cleanup after the startup refactor.

The earlier v0.0.64 build failure is not accepted as a successful Rust build. The type and formatting correction is committed, but remains pending operator-side verification.

## 2.14 Remove the final unresolved startup runtime parameter (v0.0.66)

After the v0.0.65 generic-runtime cleanup, the operator's next `cargo test` reported E0425 because `StartupContext.window` still used `WebviewWindow<R>` even though `R` was no longer declared.

- [x] Change the field to plain `WebviewWindow`, matching Tauri's default Wry runtime.
- [x] Strengthen `validate-overlay.sh` so startup source fails validation if it contains `WebviewWindow<R>`, `AppHandle<R>` or `<R: Runtime>`.
- [x] Operator reran the full overlay validator; it completed with `[PASS] Overlay static validation complete`.
- [x] Operator ran `cargo test`: **41 passed, 0 failed, 0 ignored**.
- [x] Operator launched `cargo tauri dev`; the token resolved, Workbench management socket connected, Extension Host socket connected, and Remote Agent Host initialized and connected.
- [x] GitHub Authentication is user-confirmed successful and persists across a full Tauri quit/relaunch through the native Keychain-backed secret-storage bridge.
- [ ] `cargo fmt --check` showed one remaining formatting difference; v0.0.67 applies the exact reported formatting, pending a clean rerun.
- [ ] Re-run `cargo test` after the formatting-only change and recheck startup/shutdown, process cleanup, Tauri IPC and native integrations.

Scope boundary: upstream VS Code/Workbench/extension/Copilot/Agent Host/Skills/MCP errors are not Rust/Tauri integration work and are intentionally excluded unless evidence directly ties one to a native Tauri defect.

## 2.15 Tauri-only Open VSX extension gallery configuration (v0.0.68)

**Status: IMPLEMENTED; package selection and live gallery workflow operator-verified; installed-extension target compatibility remains pending.**

The Extensions view was empty because the generated REH product metadata had no `extensionsGallery.serviceUrl`. In this fork's current implementation, `ExtensionGalleryManifestService` reports the gallery as unavailable and returns no manifest when that field is absent. The Tauri-specific server package now receives the public Open VSX configuration after Gulp packaging; the root `product.json`, normal VS Code builds and upstream Workbench sources remain unchanged.

- [x] Add the official Open VSX VS Code Gallery API endpoints: `serviceUrl`, `itemUrl`, `resourceUrlTemplate` and `extensionUrlTemplate`.
- [x] Add an atomic, idempotent configurator that edits only the generated Tauri REH package's `product.json`; preserve unrelated product and gallery metadata.
- [x] Run the configurator after the Tauri REH Gulp package build and before server-package staging.
- [x] Add a fixture that checks all four endpoints, metadata preservation and idempotence.
- [x] Align the debug resolver's development-package precedence with `copy-server-bundle.sh`: prefer the current adjacent Gulp output before renamed/checkout-local fallbacks.
- [x] Add a Rust regression test that pins the resolver/staging candidate order.
- [x] Operator's v0.0.70 static validation confirms the Open VSX fixture passes (2026-12-27).
- [x] Operator rebuilt/staged the Tauri REH package and confirmed all four Open VSX gallery endpoints (operator report, 2026-12-27).
- [x] Operator confirmed Extensions listing, search, extension details and extension installation all work in the running Tauri app (operator report, 2026-12-27).
- [x] The runtime package reported commit `d22db4b3aa14dc079071a0b3847bfa55db737eb2`, version `1.152.0`.
- [ ] Confirm the installed extension's browser/workspace target compatibility and activation; installation success alone does not establish activation.
- [ ] Re-run `cargo fmt --check` and `cargo test` after the v0.0.71 resolver-order test is pulled; the v0.0.70 operator result was 43/43.

**Boundary:** this is a Tauri REH packaging configuration only. It does not change the repository root `product.json`, `build/gulpfile.reh.ts`, upstream Workbench/Extension Management TypeScript or non-Tauri builds.

---

## 2.16 Native macOS menubar item-by-item acceptance (v0.0.69)

**Status: FULL USER-VERIFIED PASS — source contract, static validation and interactive macOS menu acceptance (2026-12-27).**

The current bridge mirrors eight actual VS Code menubar MenuIds (File, Edit, Selection, View, Go, Debug/Run, Terminal and Help), the Preferences submenu, and native Window roles. Every leaf Workbench item is sent through its original `MenuItemAction.run()`; nested `SubmenuItemAction` entries are recursively resolved. Tauri renders the menu, retains enablement/check state and supported single-stroke accelerators, and routes clicks back through unique action tokens.

The executable validator checks the native menu source contract and DTO deserialization. The operator matrix separately records real macOS click behavior; a source/static PASS is never treated as interactive acceptance.

- [x] Define and enforce the nine Workbench menu definitions: File, Edit, Selection, View, Go, Run, Terminal, Window and Help. These appear alongside the Code - OSS application menu, giving ten top-level native sections; Preferences is nested under Code - OSS.
- [x] Static-check that each Workbench menu maps to the expected MenuId and that Window uses native macOS roles.
- [x] Static-check recursive nested submenu serialization, `MenuItemAction.run()`, context/checked-state propagation, accelerator fallback and keybinding/menu change subscriptions.
- [x] Static-check application, Window, bootstrap file-dialog, test-notification, reload, debug-inspector and Quit/managed-server lifecycle handlers.
- [x] Extend Rust DTO tests for disabled/checked state, accelerator preservation, snake_case action-token alias and missing-token rejection.
- [x] Add `verify-native-menubar-contract.py` to the full overlay validator.
- [x] Add `docs/MENUBAR-ACCEPTANCE.md` with the item-by-item macOS interaction matrix.
- [x] Operator ran `./tauri-shell/scripts/validate-overlay.sh`; native-menubar structural coverage completed with PASS (2026-12-27).
- [x] Operator ran `cargo fmt --check` and `cargo test`; the v0.0.70 Rust suite passed 43/43 (2026-12-27).
- [x] Operator reports all Edit menu actions work and Selection menu operations are stable (2026-12-27).
- [x] Operator confirms all native menu sections and menu-test actions pass in the running Tauri application, including Code - OSS, File, Edit, Selection, View, Go, Run, Terminal, Window and Help (2026-12-27).
- [x] Confirm the File menu contains only one canonical workspace-close action and that it runs the upstream `workbench.action.closeFolder` command.
- [x] Confirm workspace emptying returns to the rendered empty Workbench and another folder can be opened without restarting; repeated in primary and secondary windows, see §2.20.
- [x] Confirm New Window launches a second independent Tauri application process attached to the one shared REH runtime; see §2.19.
- [x] Operator completes every remaining currently visible enabled menu item and nested child in `docs/MENUBAR-ACCEPTANCE.md`, marking context-dependent items N/A only with a recorded reason.
- [x] Verify context refresh, extension-contributed menu additions/removal, single-stroke accelerators, multi-stroke Workbench chords, native external links, notification, Window roles, Dock reopen and Quit cleanup.

**Scope:** Tauri native menu creation, Tauri IPC/action-token relay, Rust-owned native roles and native macOS integration. Do not modify unrelated upstream Workbench or extension bugs.

**Important limitation:** static checks cannot synthesize or click macOS NSMenu items. Do not mark runtime acceptance complete until the operator supplies interactive evidence.

---


## 2.17 Stable macOS Keychain application identity (v0.0.70)

**Status: FULL USER-VERIFIED PASS — Rust relink, stable signature reuse, strict codesign verification and Keychain-backed GitHub session continuity (2026-12-27).**

The Rust secret-storage provider uses the macOS login Keychain. Keychain generic-password items authorize the code identity of the application that created them. A Cargo development executable can be ad-hoc signed, and relinking it changes its code identity; macOS then treats it as a new caller and requests access again. This must not be concealed by granting every application access to extension secrets.

- [x] Add a macOS-only Tauri CLI runner override; do not change the default runner on Windows or Linux.
- [x] Inject a Cargo target runner only for `cargo run` during Tauri development; leave `cargo build` and release packaging on the normal Tauri path.
- [x] Sign rebuilt Tauri development executables with an installed stable code-signing identity and the fixed `com.kadirnacar.code-tauri` identifier.
- [x] Verify and reuse an existing signature when it already matches the selected identity; do not access the signing private key again on an unchanged app restart.
- [x] Add an isolated fixture for target runner injection, argument forwarding, build isolation and first-sign/restart-reuse behavior.
- [x] Document existing Apple Development / Developer ID identities and a local self-signed development identity setup.
- [x] Document that legacy Keychain items may require one-time authorization after switching from the old ad-hoc build identity.
- [x] The operator successfully launched the app through the stable-signing `cargo tauri dev` runner, demonstrating that a valid local signing identity was available.
- [x] Operator ran the full overlay validator; the Keychain signing-runner fixture passed.
- [x] Operator ran `cargo fmt --check` successfully and `cargo test` passed 43/43 on v0.0.70.
- [x] Operator confirms GitHub authentication remains active after a full app quit/relaunch and no Keychain access/password dialog appears.
- [x] No legacy-item authorization action was required in the reported run because macOS displayed no access prompt; no broad Keychain ACL was introduced.
- [x] Operator forced a Rust source relink and the runner signed the rebuilt development executable with the stable Apple Development identity; the runner reported successful signing.
- [x] On the next launch without another source relink, the runner reported `[PASS] Reusing the existing stable macOS app signature`.
- [x] `codesign --verify --strict` passed. Signature details reported identifier `com.kadirnacar.code-tauri`, an Apple Development authority chain and CDHash `d06dd6bc4d1e7eac8552dcd6abe730d4e134cf85`.
- [x] Operator confirms GitHub authentication remained active and no application Keychain permission/password dialog appeared after relink and restart (2026-12-27).

**Security boundary:** keep the per-application Keychain ACL. Do not use `security add-generic-password -A`, broad trusted-app lists, plaintext files, WebView localStorage, or committed certificate/private-key material.

---


## 2.19 New Window follows upstream VS Code behavior with a shared Workbench origin (v0.0.76)

**Status: FULL USER-VERIFIED PASS (2026-12-27) — shared-origin lifecycle, cross-window Workbench state and independent folder workflows. Exact staged Web/REH package identity remains a separate traceability item.**

The original upstream `workbench.action.newWindow` Action2 and its MenuRegistry entry remain authoritative. It calls `hostService.openWindow({ remoteAuthority: null })`. The Tauri-only BrowserHostService adapter translates that original host request into the scoped Rust `open_new_window` command; it does not replace the menu action or route New Window through the current WKWebView.

Implementation contract and source-side checks:

- [x] Preserve the original VS Code `workbench.action.newWindow` command, File menu contribution and `MenuItemAction.run()` dispatch.
- [x] Open a separate Tauri application process with its own native window and WKWebView; start it with an empty workspace and leave the originating project/window unchanged.
- [x] Give each process a validated UUID and an independent window lease (primary `window.lock` at the app-data root; secondary `instances/<uuid>/window.lock`).
- [x] Share one REH server, one root `runtime.lock`, persistent port, stable connection token, `server-data`, logs, `user-data` and `extensions` across all Tauri application windows.
- [x] Use the same localhost origin in every WKWebView so origin-scoped IndexedDB/localStorage and Workbench UI state are not split by per-window ports.
- [x] Verify an existing listener against the recorded PID/PGID, session UUID and canonical server executable before attaching to the shared server.
- [x] Persist the REH connection token across server restarts so existing Workbench windows can reconnect without a URL/origin change.
- [x] Coordinate window lease registration and last-window checks with an app-wide registry lock; release a lease only when the Tauri process exits.
- [x] Detach a closing server-owner process while sibling windows remain; only the last live window may stop/recover the shared process group after executable/session verification.
- [x] Keep REH stdout/stderr file-backed so the shared backend does not depend on the original Tauri process's pipe readers.
- [x] Reap child Tauri processes launched by New Window.
- [x] The operator's v0.0.101 `validate-overlay.sh` run completed with `[PASS] Overlay static validation complete`; its isolated inspector fixture passed. This is a static result, not a Cargo or Web/REH compile claim.

Operator runtime evidence from read-only `inspect-multi-instance-runtime.sh` snapshots (2026-12-27):

- [x] Both windows open: primary and secondary lease `42d94814a0a94fe88aee891ac6b2facc` were `ACTIVE`; distinct Tauri app processes `66621` and `66807` were visible; one REH owner (`57247`), one server listener (`57253`) and one shared origin (`http://127.0.0.1:59211/`) were present. The token-file SHA-256 fingerprint was `b0180fd699c3b01ccac8a44e4b195c6c366885e0e8ac99056c7a08d11892ee06`.
- [x] Secondary-first shutdown: the secondary lease became `FREE` while `primary` remained `ACTIVE`; the same REH owner, listener, origin and token fingerprint remained.
- [x] Last-window shutdown in that run: all leases became `FREE`, REH state was `stopped`, `runtime.lock` was `FREE`, and no listener or REH/Tauri process remained.
- [x] Owner-first shutdown in a second run: primary and secondary lease `90cb6831d3644d1caff7ed352275e07f` were initially `ACTIVE`; the primary Tauri process was `68919`, the secondary Tauri process was `69959`, and the shared REH owner was `68977` (PGID `68977`, session `0dfbcffd6fce4654a7af9bcb2b9b1466`). The shared listener was `68983` on port `59211`.
- [x] After the owner/primary exited first: primary lease became `FREE`, secondary lease remained `ACTIVE`, and the same REH PID/PGID/session, listener, origin and token fingerprint remained. `runtime.lock` became `FREE` after owner detachment; the REH launcher continued under PID 1 and the surviving window retained access.
- [x] A subsequent secondary-only snapshot confirmed the REH server/listener remained alive with the same identity.
- [x] After the final secondary exited: all leases were `FREE`, REH state was `stopped`, PID/PGID were `0`, `runtime.lock` was `FREE`, and no listener or Tauri/REH process remained.
- [x] All supplied inspector runs reported read-only completion: no processes were signalled and no files or locks were modified.

Remaining operator acceptance (not established by these process snapshots):

- [x] Operator confirms the new window visibly starts empty while the originating project window remains unchanged (2026-12-27).
- [x] Operator confirms settings, theme, installed extensions and GitHub authentication are visible and usable from both windows (2026-12-27).
- [x] Operator confirms different folders can be opened and closed independently while the shared origin/backend remains usable (2026-12-27).
- [x] Repeat the empty-workspace/open-folder navigation matrix in primary and secondary windows; see the separate §2.20 acceptance record.
- [ ] Re-run `cargo fmt --check` and `cargo test` on the exact current source revision before making a current Rust-gate claim.
- [ ] Record the exact staged Web/REH package commit/version for the runtime session before making a package-identity claim.

**Operator acceptance (2026-12-27):** the operator confirms all cross-window functional tests in this section passed. The exact staged Web/REH package commit/version was not included in the report and is not inferred; retain package identity as a separate traceability gate.

**Architecture policy:** every New Window is a separate Tauri application process with one native window/WKWebView and one window lease. The REH server and browser origin are app-wide, not process-local. Do not create per-window server ports or origins: they split the Workbench's origin-scoped browser state.


---


## 2.20 Empty-workspace navigation and Workbench bootstrap diagnosis (v0.0.83)

**Status: REPEATED PRIMARY- AND SECONDARY-WINDOW RUNTIME ACCEPTANCE USER-VERIFIED PASS (2026-12-27).**

The operator confirms repeated File → Close Folder → rendered empty Workbench → open another folder cycles work in both primary and secondary Tauri windows without restarting. The app remains on the shared authenticated REH origin. The runtime used repository HEAD `b5a9eada7fe4240399ca17558a43b10b18f997f5`, overlay `0.0.102`, and staged REH package commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23` / version `1.152.0`. (The full REH commit is recorded in the validation evidence below.)

The earlier pre-rebuild `storage.applicationShared.cache.load` trace remains historical only; the successful repeated runtime acceptance does not establish an IndexedDB defect or a storage-code root cause. No cursor tracing, fallback or storage reset was introduced.

- [x] Consolidate Tauri empty-workspace and New Window routing into one idempotent patcher.
- [x] Remove action-specific native-menu tracing; preserve standard `MenuItemAction.run().catch(...)`.
- [x] Add focused route URL and startup-stage helper tests.
- [x] Add Tauri-only timings for BrowserMain, IndexedDB, profile, workspace/storage and user-data stages.
- [x] Operator rebuilt/relaunched and reports File → Close Folder now renders the empty Workbench (2026-12-27); no root cause beyond the rebuild is established.
- [x] Repeat open/close navigation with another folder in the primary window and in the secondary Tauri window (operator-reported PASS, 2026-12-27).
- [ ] Confirm `cargo fmt --check` and `cargo test` on the exact current source revision; these remain a separate Rust gate unless separately reported.
- [x] Verify the empty Workbench renders, another folder opens, and repeated navigation works in primary and secondary windows (operator-reported PASS, 2026-12-27).

See [WORKBENCH-WORKSPACE-NAVIGATION.md](docs/WORKBENCH-WORKSPACE-NAVIGATION.md) for the acceptance matrix.

## 2.21 Reload Window completes when Tauri storage flush stalls (v0.0.100)

**Status: FULL USER-VERIFIED RUNTIME ACCEPTANCE PASS (2026-12-27) — Command Palette, extension API, workspace restoration and same-REH/origin reconnection.**

The upstream `workbench.action.reloadWindow` action remains unchanged and continues to call `BrowserHostService.reload()`. That host method normally awaits `BrowserLifecycleService.withExpectedShutdown(RELOAD)`, which awaits the storage service's shutdown flush before calling `mainWindow.location.reload()`. If an IndexedDB-backed storage flush never settles, Command Palette and extension invocations can remain pending without reloading.

The Tauri-only patch bounds that wait to five seconds. A successful flush still completes before reload. If the flush rejects, the error is logged and reload proceeds; if it remains pending after five seconds, a warning is logged and reload proceeds. The same method retains the original awaited-flush implementation for non-Tauri browser sessions.

- [x] Keep the upstream `workbench.action.reloadWindow` action and `hostService.reload()` dispatch path unchanged.
- [x] Apply the reload adapter from the existing idempotent `apply-tauri-workbench-navigation.py` build patcher.
- [x] Bound the Tauri storage flush to 5000 ms with `raceTimeout`; reload on success, rejection or timeout.
- [x] Log flush rejection and timeout without exposing user data.
- [x] Preserve the ordinary browser path: await the full upstream shutdown flush, then reload.
- [x] Extend the clean-checkout integration fixture to verify Tauri and non-Tauri branches, logging, timeout behavior and patcher idempotence.
- [x] Operator ran `./tauri-shell/scripts/validate-overlay.sh`; it ended with `[PASS] Overlay static validation complete`, including inspector fixture, Tauri Workbench integration, reload fallback assertions and patcher idempotence.
- [x] Operator confirms the complete Reload Window runtime matrix passes via both call paths; the same project/workspace is restored and the shared REH connection is re-established (2026-12-27).
- [x] Operator confirms Command Palette → Developer: Reload Window reloads the current project window and restores its workspace.
- [x] Operator confirms an extension calling `vscode.commands.executeCommand('workbench.action.reloadWindow')` triggers the same reload path.
- [x] Operator confirms the app reconnects to the same REH process/origin and normal storage flush/write behavior completes without a timeout warning.

**Data durability limitation:** when the five-second timeout is reached, pending storage writes may not have completed before navigation. This fallback prevents the UI action from hanging indefinitely; it is not proof that a stalled write succeeded. The ordinary success path still waits for the full flush. No IndexedDB deletion, profile reset, in-memory fallback or non-Tauri behavior change is introduced.

---


## 3. Baseline audit at 0.0.36

### Branch state

The branch was checked through GitHub on 2026-12-25. HEAD was **680a06e12053e048e97e6e030d88e80ae08510d3**, commit subject **docs(tauri): publish overlay version 0.0.35**. That commit changes the overlay version and documentation; it is not a new Workbench implementation commit.

The immediately preceding functional change is **dfc3a86a6c2d259c1d8dcf8f61685dd6c9888b63**, which introduces the Tauri-only product flag and exits from ChatSetupContribution.

### Operator-reported runtime state

- The Tauri application compiled and launched successfully on the operator's Mac.
- The operator reported that the Chat/Agents UI still appeared and that the intended visible change was not present.
- This is a failed product acceptance for the Chat/Agents removal requirement, even though application startup succeeded.
- The current roadmap therefore treats Chat/Agents removal and Agent Host shutdown as **not complete**.

### Source audit finding: why 0.0.35 did not deliver the promised result

The 0.0.35 change enforces the user-profile setting **chat.disableAIFeatures: true** and stamps **tauriDisableBuiltInChat: true** into the Tauri REH product metadata. The product flag is currently checked in **src/vs/workbench/contrib/chat/browser/chatSetup/chatSetupContributions.ts**. That guard suppresses the Chat setup contribution's setup agents, sign-in surfaces and re-enable action.

However, the audit found that **src/vs/workbench/workbench.common.main.ts** still statically imports the Chat/Agents feature entry points without checking the Tauri product flag. The current import group includes Chat shared contributions, session observers, Chat contributions, Agent Host contributions, Remote Agent Host contributions, Agent Plugins views, Inline Chat, Agents Voice, MCP, Chat Sessions and related session integrations. **src/vs/workbench/contrib/chat/browser/agentSessions/agentHost/agentHost.contribution.ts** also registers Agent Host workbench contributions unconditionally at module load.

The existing upstream smoke test **test/smoke/src/areas/chat/chatDisabled.test.ts** is useful for the standard AI opt-out setting, but it does not prove that the Tauri-specific Workbench entry points are not imported, that Chat/Agents views are absent, or that the Tauri product capability disables every Agent Host registration. It explicitly permits the “Chat: Use AI Features with Copilot for free...” opt-in command in its test expectations. It is therefore not a complete acceptance test for this product requirement.

**Conclusion:** 0.0.35 is a partial setup/action suppression, not a complete Chat/Agents removal. The user-reported lack of visible change is consistent with the source-level gap. A stale or incorrectly selected REH package remains a separate runtime diagnostic possibility and must be ruled out by package identity and startup-path evidence.

### Current feature status

| Area | Status | Evidence / limitation |
|---|---|---|
| Tauri v2 app launches and opens the Workbench | User-confirmed pass | Operator reports successful build and launch; earlier user reports show Workbench in WKWebView. |
| Integrated terminal, workspace file access and Git basics | User-confirmed pass | Earlier smoke run completed commands and file writes. |
| TypeScript browser extension / IntelliSense | User-confirmed pass | Passed after compile-web plus REH packaging sequence. |
| JavaScript/TypeScript debugger | User-confirmed pass | Reported by the operator on 2026-12-25. |
| Third-party Node.js VSIX activation | User-confirmed pass | Extension activated on darwin/arm64, registered a command and wrote a workspace file. |
| Open VSX discovery and extension installation | User-confirmed pass | Operator-reported acceptance. |
| Marketplace ESLint extension | User-confirmed pass | Operator-reported acceptance. |
| Single Cmd+Q cleanup run | User-confirmed pass for that run | Does not replace repeated-cycle, crash-recovery and full descendant checks. |
| Copilot Chat extension and product metadata follow upstream | Restored in v0.0.47 | Verify a fresh Tauri REH package contains the upstream extension and metadata unchanged. |
| Built-in Chat/Agents Workbench UI hidden | **Failed / not accepted** | Operator reports no visible change; workbench entry-point imports are not gated. |
| Agent Host guaranteed not to start | **Not accepted** | Agent Host contribution registration remains unconditional in the common entry point. |
| Tauri-specific Chat metadata always used at runtime | Needs runtime evidence | Compare built package product.json and Rust-selected package path. |
| Full native macOS integration and release packaging | Partially implemented / pending evidence | See phase gates below. |

A historical report recorded **36 Cargo tests passing** at an earlier overlay point. That result is not evidence that the latest 0.0.35 source or a future Chat/Agents change has been re-tested. Re-run the current test suite for each relevant code change.

---

*This section is an archived snapshot of the 0.0.36 audit, not the current product decision. In v0.0.39 the Chat/Agents suppression direction was cancelled and the upstream Workbench behavior was restored.*

## 4. Complete overlay development history

This history condenses the version-by-version engineering record in **docs/CHANGELOG-OVERLAY.md**. It records completed implementation increments, not a claim that every feature has passed final product acceptance.

### Bootstrap and REH packaging — 0.0.3 to 0.0.8

- **0.0.3:** established Tauri build assets, usable icons, resource-directory handling, server-output inspection and clearer build diagnostics.
- **0.0.4:** corrected the difference between the local Gulp package path and the Azure pipeline's renamed package path; improved server discovery and reuse of an existing build.
- **0.0.5:** corrected PNG bundle icons to the RGBA format accepted by Tauri and introduced icon validation.
- **0.0.6:** introduced native macOS application/File/Edit/View/Window menus, native Open Folder dialog and Workbench reload integration.
- **0.0.7:** identified that REH packaging alone does not build browser extension bundles; added compile-web before REH packaging and browser-entrypoint verification.
- **0.0.8:** fixed the build helper's post-build path handling and added a stage-existing-bundle workflow.

### Server lifecycle, security and macOS integration — 0.0.9 to 0.0.18

- **0.0.9:** added multi-stream readiness parsing, per-launch logs, TCP readiness checks, early-exit handling and managed process shutdown.
- **0.0.10:** made operator scripts compatible with macOS Bash 3.2 and added diagnostics smoke coverage.
- **0.0.11:** added single-instance profile ownership, kernel-managed runtime locking, crash recovery and process-group cleanup.
- **0.0.12:** hardened PID/PGID/process identity checks, stale-process recovery, PID-reuse rejection and child-handle retention after uncertain shutdown.
- **0.0.13:** added native Workbench file dialogs and external URL integration through narrowly scoped Tauri permissions and validated Rust URL dispatch.
- **0.0.14:** persisted the Workbench loopback port so browser origin-scoped preferences and extension state survive launches; occupied or malformed ports fail closed.
- **0.0.15:** added Finder file associations, Dock reopen behavior, native drag/drop, file/workspace routing and application lifecycle integration.
- **0.0.16:** adapted RunEvent matching for Tauri's non-exhaustive WindowEvent and added regression checks.
- **0.0.17:** corrected remote URI construction, IPv6 authority handling, percent-encoded paths and macOS canonical-path tests.
- **0.0.18:** corrected Finder folder/workspace query serialization to use paths on the remote Workbench authority.

### Native Workbench menu and correctness hardening — 0.0.19 to 0.0.25

- **0.0.19:** replaced the fixed menu with a MenuRegistry-driven native macOS menu, preserving menu visibility, enabled/checked state, nested submenus, separators, labels and single-stroke accelerators.
- **0.0.20:** corrected native-menu test imports and packaging/overlay copy behavior; retained additive file application.
- **0.0.21:** corrected action-token field casing between the Workbench and Rust bridge and expanded deserialization tests.
- **0.0.22:** added a debug-only Web Inspector entry and keyboard shortcut.
- **0.0.23:** granted only the scoped event listen/unlisten permissions required for the native menu bridge.
- **0.0.24:** corrected the accelerator API, skipped unsupported multi-stroke native accelerators and made menu serialization resilient to shortcut lookup errors.
- **0.0.25:** made server staging checksum-aware, compared source/staged package identity and improved debug server directory selection and diagnostics.

### Copilot policy and release integrity — 0.0.26 to 0.0.33

- **0.0.26:** excluded only the bundled extensions/copilot directory from the Tauri REH build, removed defaultChatAgent metadata and added fail-closed package checks. The source extension and other VS Code build targets remain unchanged.
- **0.0.27:** added the production release bundle gate, embedded the staged REH commit/version in the Rust binary, rejected development server paths in release mode and added .app integrity verification.
- **0.0.28:** corrected release asset validation and documented backup-first cleanup of the Tauri app profile.
- **0.0.29:** made platform icon assets Git-trackable and added automated generation/validation.
- **0.0.30:** restored executable modes on all operator scripts and validated those modes.
- **0.0.31:** made historical validators forward-compatible and improved overlay version reporting.
- **0.0.32:** corrected a brittle server resolver validator to match the real resolver flow.
- **0.0.33:** added a tracked placeholder for the configured server resource directory so fresh checkouts can run Rust tests before staging a Web/REH package.

### Rust modularization and historical AI opt-out — 0.0.34 to 0.0.39

- **0.0.34:** converted the Rust shell to feature-first modules, introduced explicit ownership boundaries around ServerProcess/RuntimeLock and enforced the AI opt-out in the isolated Tauri profile.
- **0.0.35–0.0.38:** briefly experimented with a Tauri-specific built-in Chat/Agents opt-out in the source, package metadata, Rust profile and Workbench entry points. The operator cancelled this direction. **v0.0.39 removes that feature gate, restores the root VS Code source files to the pre-opt-out fork snapshot, and reverses the old profile setting once.** This is historical implementation information, not an active roadmap goal.

### Historical Chat/Agents suppression experiment and rollback — 0.0.36 to 0.0.39

- **0.0.36:** added the authoritative roadmap and corrected the incomplete 0.0.35 acceptance claim after source review.
- **0.0.37:** moved common and web Chat/Agents/Agent Host registrations behind awaited product-gated module imports; added a policy unit test and static source-graph verifier.
- **0.0.38:** fixed unrelated Rust shell compilation errors surfaced while attempting to build that feature branch.
- **0.0.39:** removed built-in Chat/Agents feature suppression and restored the VS Code source tree to its pre-opt-out snapshot. The Rust shell retains only a one-time migration that reverses the prior forced `chat.disableAIFeatures=true` value.

---

## 5. Roadmap phases and work items

Statuses: **DONE** means implementation and acceptance evidence exist; **IN PROGRESS** means work is active but not accepted; **PENDING** means not yet started; **BLOCKED** means a dependency or unresolved design/test gap prevents acceptance.

### Phase 0 — Source of truth and engineering governance

**Status: DONE in 0.0.36**

- [x] Add this master roadmap under tauri-shell.
- [x] Record the actual branch HEAD and audit date.
- [x] Correct the previous overstatement about Chat/Agents disablement.
- [x] Separate source implementation, package verification, runtime behavior and release acceptance.
- [x] Make the roadmap the required status-update document for future work.

**Exit gate:** every feature has an owner module, current state, implementation evidence, test evidence and acceptance decision.

### Phase 1 — Rust shell architecture and lifecycle hardening

**Status: PARTIALLY IMPLEMENTED — module extraction and typed package/process boundary errors implemented; operator validation and remaining architecture review pending.**

Current module tree:

~~~text
tauri-shell/src-tauri/src/
├── main.rs
├── app.rs
├── app/
│   ├── lifecycle.rs
│   └── startup.rs
├── commands.rs
├── commands/
│   ├── external_url.rs
│   ├── native_menu.rs
│   ├── secret_storage.rs
│   └── window.rs
├── server/
│   ├── mod.rs
│   ├── bundle.rs
│   ├── error.rs
│   ├── instance.rs
│   ├── profile.rs
│   └── runtime.rs
│       ├── ownership.rs
│       ├── process.rs
│       ├── readiness.rs
│       └── lifecycle.rs
├── workspace.rs
└── tests.rs
~~~

Next steps:

- [x] Keep main.rs as a minimal composition root; it delegates to `app::run()`.
- [x] Extract Tauri RunEvent/WindowEvent dispatch into `app/lifecycle.rs`, keeping platform event routing separate from app composition. Operator compile acceptance PASS on 2026-12-26 (v0.0.43: formatting check and 41/41 Rust tests); macOS lifecycle runtime acceptance remains pending.
- [x] Extract server startup orchestration into the cohesive `app/startup.rs` module. `app.rs` is now the composition root and delegates setup to `startup::initialize`; the source boundary is documented in `ARCHITECTURE-MODULAR-RUST.md`.
- [x] Keep server bundle identity, private profile management and process supervision in distinct modules (`server/bundle.rs`, `server/profile.rs`, `server/runtime.rs` and its submodules).
- [x] Encapsulate child process ownership, runtime lock, Workbench URL and pending Finder-open queue behind `ServerProcess`, `RuntimeLock`, `InstanceLease` and `workspace` APIs; keep their fields private and lifecycle transitions inside their owning modules.
- [x] Add typed domain errors for package resolution/validation and REH process spawn/readiness boundaries. Preserve the original source error, operation and resource context; emit a stable diagnostic line and sanitized user-facing status message. Two focused unit tests cover source preservation and message redaction. **Operator `cargo fmt --check`, `cargo test` and overlay validation are pending.**
- [ ] Define traits only for genuine replacement points (for example runtime backend or test doubles).
- [x] Narrow production module surfaces: package/runtime validators and state-parsing helpers are test-only re-exports; native-menu DTOs are imported through their owning module; process-group waiting remains internal. v0.0.43 operator validation PASS (2026-12-26: `cargo fmt --check`, 41/41 tests, and successful debug compilation).
- [ ] **NEXT IMPLEMENTATION:** audit production visibility, shared mutable state and mutex access across feature boundaries. Keep ownership private and expose narrow methods; add static/source regression checks for any corrected boundary.
- [ ] Add unit tests for JSONC settings migration, package identity, runtime lock, crash recovery, process ownership, readiness and shutdown.
- [ ] Verify repeated launch/quit, second-instance rejection, controlled crash/recovery and no orphan processes on macOS.

**Exit gate:** all Rust tests pass; process ownership and crash recovery are demonstrated by repeatable Mac evidence; module boundaries are documented and enforced.

### Phase 2 — Native macOS experience

**Status: IMPLEMENTED IN PART; acceptance matrix still required.**

- [x] Native Tauri v2 application shell and WKWebView Workbench host.
- [x] Native menu model and Workbench MenuRegistry bridge implemented.
- [x] Native Open Folder dialog implementation.
- [x] Finder/Dock/file-open and drag/drop routing implementation.
- [ ] Verify File/Edit/Selection/View/Go/Run/Terminal/Window/Help menus on the current build.
- [ ] Verify menu state, visibility, checked items, nested submenus and extension-contributed actions.
- [ ] Verify native folder/file/workspace dialogs preserve the active Workbench origin and connection token.
- [ ] Verify Cmd+Q, Cmd+W, Cmd+P, Cmd+Shift+P, Cmd+S, Cmd+F and common editor shortcuts without native-menu collisions.
- [ ] Verify Finder open-with, multiple files, directories, .code-workspace, Dock reopen and drag/drop after multiple launches.
- [ ] Verify notification, external URL and save/open dialog behavior against the Tauri capability allowlist.
- [ ] Verify window restore, hide/close semantics and app termination separately.

**Exit gate:** macOS native behavior is coherent and all supported actions work without broad Tauri permissions or shortcut regressions.

### Phase 3 — Core editor and extension compatibility

**Status: BASIC FUNCTIONALITY USER-CONFIRMED; comprehensive matrix pending.**

Previously reported passes include integrated terminal basics, local workspace access, Git, TypeScript IntelliSense, JavaScript/TypeScript debugging, a third-party Node.js VSIX, Open VSX discovery/install and ESLint.

Remaining work:

- [ ] Publish a reproducible compatibility matrix for built-in and marketplace extensions.
- [ ] Verify extension installation, removal, update and reload in the isolated Tauri profile.
- [ ] Test browser and Node extension hosts independently.
- [ ] Test language servers and web workers for TypeScript, Python, C#, JSON, HTML/CSS and representative frameworks.
- [ ] Test terminal creation, shell input, resize, color, shell integration, environment and process exit.
- [ ] Test debugging launch/attach, breakpoints, source maps and adapter lifecycle.
- [ ] Test Git/SCM authentication, credentials, repository changes and restart persistence.
- [ ] Test Settings Sync, account/identity flows and marketplace provider behavior where supported.
- [ ] Test large workspaces, file watcher limits, Unicode paths, symlinks, permissions and remote URI handling.
- [ ] Test accessibility, keyboard-only workflows, high-DPI rendering and macOS appearance/theme changes.
- [ ] Preserve upstream Copilot Chat extension packaging and product metadata in every Tauri REH build; do not add a Tauri-only exclusion or metadata rewrite.

**Exit gate:** every advertised compatibility claim has a repeatable test and a documented supported/unsupported result.

### Phase 4 — Security, privacy and operational reliability

**Status: FOUNDATIONS IMPLEMENTED; production review pending.**

- [x] Bind the local REH server to 127.0.0.1.
- [x] Use a random per-launch connection token stored in a private file.
- [x] Use an isolated Tauri application-data directory.
- [x] Use per-instance runtime locks and managed process groups; see §2.19.
- [x] Restrict the Tauri command/event capability surface rather than granting broad core or shell access.
- [ ] Re-audit all IPC commands and event payloads for origin/window validation.
- [ ] Re-audit CSP with actual WKWebView network/worker behavior; never disable CSP globally to fix an asset.
- [ ] Test port conflicts, token permission modes, invalid package paths, malformed profile settings and startup timeouts.
- [ ] Test repeated graceful shutdown and crash recovery with all child processes accounted for.
- [ ] Define privacy/telemetry defaults and document what local data is stored.
- [ ] Audit marketplace/authentication credentials and platform keychain usage.
- [ ] Audit license notices, third-party notices and distribution requirements.
- [ ] Add a clean-profile and upgrade test that never deletes a user's existing workspace data.

**Exit gate:** security review completed, least-privilege permissions retained, no unowned process or unauthenticated listener, and privacy/distribution documentation complete.

### Phase 5 — Packaging, release and distribution

**Status: PARTIALLY IMPLEMENTED — bundle integrity validation exists; release pipeline pending.**

- [x] Build-time validation of required REH package inputs.
- [x] Embed REH commit/version identity into the Tauri binary.
- [x] Restrict release-mode server resolution to the app's packaged resources.
- [x] Verify the produced app's resource identity and required server assets.
- [ ] Run the full release build for aarch64-apple-darwin on the operator's Mac.
- [ ] Verify executable architecture and permissions inside the actual .app.
- [ ] Verify clean-machine startup without the VS Code checkout or sibling build directory.
- [ ] Test install, first launch, upgrade, downgrade and uninstall while preserving user data.
- [ ] Set up code signing, notarization and Gatekeeper acceptance.
- [ ] Decide on update delivery, rollback and release-channel strategy.
- [ ] Publish third-party notices, license information and privacy disclosures.
- [ ] Produce reproducible release artifacts and checksums.

**Exit gate:** signed/notarized app installs and starts on a clean supported Apple Silicon Mac and passes the complete release acceptance matrix.

### Phase 6 — Windows and Linux feasibility, porting and platform acceptance

**Status: FEASIBILITY AUDIT DOCUMENTED IN v0.0.60; BOTH PORTS PENDING.** Tauri v2 itself supports Windows and Linux, but that framework support does not make this VS Code port cross-platform. The current product scripts, package verifier and several Rust services are explicitly macOS-focused.

#### 6.1 Source-audited compatibility findings

| Concern | Current source behavior | Linux outlook | Windows outlook |
|---|---|---|---|
| Tauri/WebView | Tauri v2 with macOS WKWebView target | Tauri uses WebKitGTK 4.1; system packages and desktop environment must be provisioned | Tauri uses Microsoft Edge WebView2; runtime availability/bootstrap and MSVC toolchain must be tested |
| REH packaging | `build-web-runtime-macos-arm64.sh` builds `vscode-reh-web-darwin-arm64-min` | A Linux x64 REH build/staging script and Node runtime package are needed | A Windows x64 REH build/staging script and Node runtime package are needed |
| Release gate | `build.rs` rejects every release target other than macOS/aarch64 and checks Node with `/usr/bin/lipo` | Replace the macOS-only gate with target-aware ELF/architecture checks | Replace the macOS-only gate with PE/COFF architecture checks; never invoke `lipo` |
| Process ownership | `RuntimeLock` uses `flock`, Unix file descriptors, process groups and POSIX signals | Existing Unix branch is a plausible foundation, but crash/restart tests are required on Linux | `RuntimeLock::acquire` currently returns Unsupported on non-Unix; process-group termination is not a safe descendant-cleanup implementation |
| External URLs | Native command invokes `/usr/bin/open`; non-macOS returns an error | Add a validated desktop opener (for example xdg-open or the Tauri opener plugin) | Add a validated Windows default-handler implementation; do not build shell command strings from arbitrary URLs |
| Secret storage | The active dependency/permission is Apple Keychain only; non-macOS commands report unsupported | Add a Secret Service backend and test DBus session/keyring availability | Add Windows Credential Manager backend and installer/runtime tests |
| Profile and paths | Unix permissions are applied under `cfg(unix)`; Finder-specific open/reopen is macOS-gated | Preserve XDG paths, executable permissions, portals, file associations and desktop notifications | Add Windows ACL expectations, drive/UNC/long paths, registry/file association behavior and Windows lifecycle tests |

The source audit supports **Linux as the first additional platform candidate**: its process locking and process-group code can use the existing Unix branch, although the Linux WebView, keyring, URL opener, build/package pipeline and actual runtime behavior still need dedicated implementation and proof. **Windows is a larger native port** because the current non-Unix runtime-lock branch deliberately fails closed and the existing shutdown fallback kills only the directly owned launcher process rather than owning its full descendant tree.

#### 6.2 Linux implementation path — target x86_64 first

- [ ] Select and publish a supported baseline distribution/version. Candidate baseline: Ubuntu 22.04 LTS or newer with WebKitGTK 4.1; validate a second distribution before claiming broad Linux support.
- [ ] Add a Linux Web/REH build and staging pipeline for the matching Linux x64 server and embedded Node runtime; retain the current macOS pipeline unchanged.
- [ ] Add Linux target checks in `build.rs` and the release verifier. Validate ELF architecture, executable permissions, package identity and resource containment instead of Mach-O/`lipo` rules.
- [ ] Implement and test Linux Secret Service storage. The current `keyring` configuration only enables `apple-native`; evaluate the crate's synchronous Secret Service feature and DBus/keyring session requirements.
- [ ] Implement safe external URL opening through the desktop opener without broad shell permissions or command-string interpolation.
- [ ] Verify WebKitGTK 4.1 rendering, CSP/IPC, drag/drop, native dialogs, notifications, tray/menu behavior, file associations, desktop portals, GPU acceleration and fonts across supported desktop environments.
- [ ] Add Linux-specific process-lock, SIGTERM/SIGKILL, orphan recovery, startup/exit and repeated-launch tests; confirm process-group cleanup on GNOME and KDE sessions.
- [ ] Build and inspect at least one native package (AppImage and/or .deb first); document runtime WebKitGTK dependencies and upgrade behavior.
- [ ] Run clean-machine installation, first-launch, upgrade, uninstall/data-preservation and security acceptance on a clean Linux VM.

#### 6.3 Windows implementation path — target x86_64 MSVC first

- [ ] Add a Windows Web/REH build and staging pipeline for the matching Windows x64 server and embedded Node runtime.
- [ ] Use the Tauri-supported MSVC target and provision Visual Studio C++ Build Tools plus Edge WebView2 for development and runtime acceptance.
- [ ] Replace the non-Unix unsupported runtime lock with a Windows-specific single-instance primitive and durable ownership record. Evaluate a named mutex or Windows file-lock primitive with explicit owner/session metadata.
- [ ] Implement a Job Object-backed server process supervisor so launcher, Node, Extension Host, PTY Host and all descendants are terminated/recovered as one owned job. Preserve fail-closed recovery semantics.
- [ ] Implement Windows Credential Manager storage for extension secrets; never fall back to plaintext files or WebView localStorage.
- [ ] Implement validated default URL opening and test file/folder/workspace pickers, drag/drop, file associations, native menus, notifications and application close/reopen semantics.
- [ ] Audit Windows profile/data paths, NTFS ACLs, drive letters, UNC paths, long-path handling, symlinks and atomic file replacement.
- [ ] Replace the macOS `lipo` and `macos/aarch64` release assertions with PE/COFF architecture and Windows installer validation.
- [ ] Produce and test an NSIS `.exe` installer first; evaluate MSI only after signing/build dependencies and installer upgrade behavior are understood.
- [ ] Run clean-machine install, WebView2 provisioning, startup, extension/authentication persistence, crash recovery, upgrade and uninstall acceptance on a clean Windows VM.

#### 6.4 Shared cross-platform architecture and CI

- [ ] Extract OS-specific implementations behind narrow module boundaries (for example `platform::macos`, `platform::linux`, `platform::windows`) while keeping server package identity, Workbench routing and domain behavior shared.
- [ ] Select secret-storage backends by target OS and Cargo features: Apple Keychain, Linux Secret Service and Windows Credential Manager.
- [ ] Define explicit platform capability matrices for native menus, file associations, dialogs, notifications, drag/drop, external URLs and shutdown behavior.
- [ ] Add native CI runners for macOS arm64, Linux x64 and Windows x64. Cross-compilation alone is not a substitute for native WebView, process, installer and keyring tests.
- [ ] Keep product version, source commit and server package identity attached to every platform artifact; generate checksums and third-party notices.
- [ ] Add a platform-specific release checklist and require signed installers where the OS distribution model expects signing.

**Exit gate:** a platform is marked supported only after its own native build, REH package, artifact integrity, keyring, process lifecycle, desktop integration, clean-machine and upgrade/security acceptance all pass. Tauri v2's upstream platform support alone is not sufficient evidence.

---

### Phase 7 — Public project documentation and release discovery

**Status: IMPLEMENTED IN v0.0.60; release publication remains governed by Phase 5.**

- [x] Put a branch-specific Tauri project overview at the beginning of the repository root README.
- [x] Document the Rust/Tauri advantages and trade-offs without claiming unmeasured package-size or performance gains.
- [x] Explain the three-layer runtime, feature inventory, profile/security boundaries and separate Web/REH versus Rust build stages.
- [x] Publish the actual macOS arm64 development build sequence and production-bundle verification command.
- [x] Link the GitHub Releases page as the canonical future download point and state that this branch has not yet passed production release acceptance.
- [x] Add a platform matrix that distinguishes the active macOS development target from unimplemented Windows/Linux targets.
- [x] Preserve the upstream Code - OSS project/contribution/license information below the new Tauri introduction.
- [ ] When Phase 5 is complete, publish release notes, platform-specific asset names, checksums, signing/notarization status, minimum OS versions and upgrade instructions alongside each GitHub Release.

**Exit gate:** public documentation matches the actual branch and roadmap state; download links point only to verified release assets; no planned platform or feature is presented as supported prematurely.

## 6. Engineering workflow: how this roadmap is used

Every future development task must follow this loop:

1. **Select a roadmap item.** State its phase, dependencies and expected outcome before editing.
2. **Inspect current source.** Read the actual entry points, package scripts, tests and architecture boundaries. Do not infer behavior from old documentation.
3. **Choose the narrowest viable design.** Keep Tauri-specific policy explicit and avoid changing normal VS Code targets.
4. **Implement source and regression tests together.** A code change without a test or a documented reason why it cannot be tested is incomplete.
5. **Update documentation in the same change.** Update this roadmap, the relevant architecture note and validation record. Update CHANGELOG-OVERLAY.md for a versioned overlay change.
6. **Run source-side checks available in CI/automation.** Static checks, TypeScript checks, Rust formatting/tests, Web/REH packaging checks and release bundle verification must be distinguished.
7. **Request operator-side Mac acceptance only for checks that require the real target environment.** Supply exact commands and define expected output. Never describe a build as a feature pass.
8. **Record the evidence.** Include commit SHA, server package commit/version, selected runtime server path, test commands, result and any remaining limitation.
9. **Close the roadmap item only after its exit gate passes.** Otherwise leave it IN PROGRESS or BLOCKED and record the concrete blocker.

### Status vocabulary

- **PENDING:** not started.
- **IN PROGRESS:** implementation or test work has started; not accepted.
- **BLOCKED:** a known dependency, technical uncertainty or missing environment evidence prevents progress.
- **IMPLEMENTED:** source change is present, but acceptance may still be pending.
- **USER-VERIFIED:** the operator supplied successful runtime evidence for the stated environment.
- **DONE:** implementation, regression coverage and all required acceptance evidence are complete.

Do not use DONE for "code compiles", "app opens", static text checks or an undocumented assumption.

### Required change report

Every completed or handed-off roadmap task should record:

- Roadmap phase/item.
- Source files and modules changed.
- Tauri-only boundary and non-Tauri behavior preservation.
- Tests added or updated.
- Commands executed and exact result.
- User-side commands still required, if any.
- Commit SHA and branch verification status.
- New status and next roadmap item.

The user runs local Git/build/test commands in the Mac checkout unless they explicitly asks for a GitHub-side write operation. Never claim local compilation, tests or runtime acceptance unless their output or a verified CI result supports that claim.

---

## 7. Current execution queue

Continue Phase 1 native-shell work. §2.16 native macOS menubar, §2.17 stable Keychain identity, §2.19 shared-origin/cross-window Workbench behavior, §2.20 repeated empty-workspace navigation and §2.21 Reload Window runtime acceptance are USER-VERIFIED FULL PASS. Typed package/process boundary errors are implemented in v0.0.107 with focused unit coverage; operator Rust/static validation is pending. The next implementation item is the Phase 1 production-visibility/shared-state audit. Exact staged Web/REH package identity and the previously recorded macOS dependency-install diagnostic remain separate items.

1. **Rust foundation — operator PASS (2026-12-27, v0.0.103 source baseline):** the operator reports `cargo fmt --check` and `cargo test` both passed. No test count was supplied.
2. **Shared-origin New Window — MULTI-PROCESS LIFECYCLE USER-VERIFIED PASS:** two distinct Tauri processes share one REH server/origin/token; secondary-first and owner-first exit both preserve the shared server for the surviving window; the last exit stops it. Cross-window settings/theme/extensions/authentication and independent folder workflows remain pending.
3. **Empty-workspace navigation — REPEATED PRIMARY- AND SECONDARY-WINDOW RUNTIME PASS:** Close Folder renders the empty Workbench, another folder can be opened without restarting, and the cycle was repeated in both windows. Runtime package identity is recorded in `docs/VALIDATION.md`; see §2.20 and [WORKBENCH-WORKSPACE-NAVIGATION.md](docs/WORKBENCH-WORKSPACE-NAVIGATION.md).
4. **Tauri Reload Window — FULL USER-VERIFIED PASS (§2.21):** Command Palette and extension API call paths both reload and restore the current workspace; the app reconnects to the same REH process/origin and normal storage flush completes without a timeout warning.
5. **Workbench startup diagnostics — IMPLEMENTED in v0.0.83:** stage instrumentation and helper tests exist; fresh logs from repeated Close Folder/open-folder cycles are pending.
6. **GitHub Authentication persistence — USER-VERIFIED PASS:** the operator reported persistence through a full application restart with the Keychain-backed provider; per-window visibility is still part of the §2.19 sharing matrix.
7. **Native menubar — FULL USER-VERIFIED PASS:** all menu sections and menu-test actions passed in the running macOS Tauri application; `docs/MENUBAR-ACCEPTANCE.md` records the closed matrix.
8. **Keychain signing identity — FULL USER-VERIFIED PASS:** Rust relink, stable signature reuse, strict `codesign` verification and GitHub session continuity without an application Keychain prompt; see §2.17.
9. **Cross-window Workbench state — FULL USER-VERIFIED PASS:** New Window starts empty; settings/theme/extensions/GitHub authentication are usable in both windows; folders open and close independently without disrupting the surviving window. See §2.19.

For the v0.0.103 source baseline, the operator reports `./tauri-shell/scripts/validate-overlay.sh`, `cargo fmt --check` and `cargo test` all PASS (2026-12-27); no test count was supplied. The v0.0.104, v0.0.105 and v0.0.106 updates are documentation-only and add no additional compile result.


## 8. Key project documentation

- **Current roadmap:** ROADMAP.md (this document).
- Historical implementation increments: docs/CHANGELOG-OVERLAY.md.
- Original milestone and acceptance gates: docs/IMPLEMENTATION-PLAN.md.
- Operator validation: docs/VALIDATION.md.
- Runtime and feature acceptance history: docs/PHASE-2-ACCEPTANCE.md.
- Overall system shape: docs/ARCHITECTURE.md.
- Rust module boundaries: docs/ARCHITECTURE-MODULAR-RUST.md.
- Design decisions: docs/DECISIONS.md.
- Security constraints: docs/SECURITY-NOTES.md.
- Multi-instance New Window and process ownership: docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md.
- Release resource integrity: docs/RELEASE-BUNDLE-INTEGRITY.md.

When two documents disagree about project status, use this roadmap's status table and the latest dated validation evidence. Update the other document in the same work item so the discrepancy does not persist.
