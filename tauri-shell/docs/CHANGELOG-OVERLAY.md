## v0.0.82 — correct clean-checkout Close Folder patch prerequisites

- Operator validation of v0.0.81 stopped after the multi-instance New Window patcher succeeded: the Close Folder host-route patcher failed because it required `buildTauriWorkspaceNavigationUrl(` to already exist in `BrowserHostService.ts`.
- Correct the prerequisite contract: require the New Window route anchor and the force-reuse method structure; separately verify that the navigation helper source file exists. The patcher itself adds the helper import before inserting its use.
- Keep legacy-marker migration and route-stage diagnostics from v0.0.81. Existing marker-tagged routes are inspected and migrated when the awaited LOAD flush remains or the instrumented direct-navigation body is incomplete.
- Add the clean-checkout ordering to the isolated validator fixture. The fixture now runs the multi-instance patcher first, then the Close Folder patcher, then reinserts the legacy awaited flush under the existing marker to verify migration.
- Operator must rerun `./tauri-shell/scripts/validate-overlay.sh`, review the source diff, rebuild/restage the REH package and verify Close Folder in both primary and secondary Tauri processes. No local validation, compile or runtime PASS is claimed.

---

## v0.0.81 — migrate the marker-tagged legacy Close Folder route

- Root cause: the host-route patcher trusted the historical v0.0.77 marker and returned `[SKIP]` even when the marked force-reuse route still awaited `handleExpectedShutdown(LOAD)`. That left the IndexedDB/storage flush in the path and prevented same-WebView URL assignment.
- Change the patcher to inspect the route body and migrate the legacy awaited-flush implementation in place. The direct route now parses the current URL, preserves the empty-window payload, builds the token-preserving `ew=true` URL and assigns it to the current WKWebView without awaiting shutdown storage flush.
- Add stage-specific diagnostics for URL parsing, payload preservation, URL construction and assignment, with synchronous route errors logged before rethrowing.
- Extend the Workbench integration fixture to recreate an old marker-tagged route containing the awaited LOAD flush and verify that the patcher replaces it; retain idempotence checks.
- Update build output, roadmap and architecture documentation to describe the direct-navigation route accurately.
- Local validator, Web/REH rebuild/restage and primary/secondary-window runtime acceptance remain pending. No build or runtime PASS is claimed.

---

## v0.0.79 — trace the blocked Close Folder shutdown flush and restore native-menu contracts
- Preserve the original `void action.run().catch(...)` callback shape for every native menu leaf action other than the specifically traced Close Folder action. Keep Close Folder success/error logging without changing other command execution semantics.
- Add Tauri-only diagnostics at BrowserLifecycleService expected shutdown and AbstractStorageService state-flush entry/event completion.
- Record start, completion, elapsed time and rejection separately for application, application-shared, profile and workspace IndexedDB flush scopes.
- Extend the isolated Workbench fixture and patcher-idempotence gate to include lifecycle and platform storage sources.
- Record operator evidence: `cargo test` passed 53/53; the v0.0.78 runtime reached the BrowserHostService force-reuse route but did not reach the post-LOAD-flush log.
- No flush timeout or bypass is introduced; preserve state durability until the blocked scope is identified. Native menubar rerun and Close Folder runtime acceptance remain pending.

---

## v0.0.78 — trace File → Close Folder end to end
- Record the latest operator result: File → Close Folder fails in both primary and New Window Tauri processes; this supersedes the earlier secondary-window-only PASS.
- Trace native NSMenu item ID to its Rust Workbench action-token map and Tauri event emission.
- Trace the WebView event listener, MenuItemAction callback and upstream CloseWorkspaceAction.run() entry.
- Trace BrowserHostService.doOpenEmptyWindow() through expected ShutdownReason.LOAD state flush, generated ew=true URL and same-WKWebView navigation assignment.
- Extend the Workbench integration fixture and static validator to assert trace coverage and patcher idempotence.
- No root cause is claimed until runtime logs identify the first missing trace stage. New Window and shared REH ownership behavior are not changed.
- Requires fresh overlay validation, Web/REH rebuild/restage and macOS runtime trace. No local build/test/runtime PASS is claimed.

---

## v0.0.77 — make Tauri Close Folder a direct same-WebView host transition

- Record the operator's macOS runtime result: File → New Window opens a second Tauri window successfully; File → Close Folder still fails and remains unaccepted.
- Add a Tauri-only BrowserHostService adapter for the upstream `forceReuseWindow` empty-window request. It completes the expected `ShutdownReason.LOAD` transition and navigates the active WKWebView directly to the `ew=true` route.
- Reuse `buildTauriWorkspaceNavigationUrl` so the route retains the shared REH origin, connection token and unrelated query state while clearing folder/workspace/payload parameters.
- Keep the upstream `workbench.action.closeFolder` action, New Window process-spawn path and all non-Tauri browser behavior unchanged.
- Add a dedicated idempotent patcher and isolated fixture coverage for the direct route, including preservation of the New Window bridge.
- Operator must rerun overlay validation, rebuild/restage the Web/REH package, relaunch the Tauri app and verify Close Folder from a folder opened after an initially empty launch. Do not mark Close Folder accepted until a folder can be opened again in the same window without restarting.

## v0.0.76 — restore Close Folder and upstream New Window behavior with shared Workbench state

- Fix the Tauri Close Folder no-op caused by `WorkspaceProvider.workspace` retaining only the initial URL workspace. A Tauri empty-workspace request now bypasses the stale `isSame()` short-circuit, while ordinary browser behavior and non-empty reuse semantics remain unchanged.
- Preserve the upstream `workbench.action.newWindow` Action2, native MenuRegistry callback and command dispatch. The Tauri-only BrowserHostService patch remains a transport adapter that starts a separate Tauri application process.
- Make every Tauri process attach to one shared REH server and the same persistent loopback origin, port and connection token. Shared `server-data`, `logs`, `user-data` and `extensions` prevent origin/profile state from splitting between windows.
- Add per-process UUID window leases and an app-wide registry lock. A window releases its lease only when the application exits; startup-error cleanup does not release a still-live window's lease.
- Keep the registry guard through the last-window shutdown decision. Detach the owner while siblings remain, and let only the final live window stop/recover the verified REH process group.
- Redirect REH stdout/stderr directly to durable per-session files so the shared server can outlive the Tauri process that first launched it.
- Persist the connection token across REH restarts so already-open Workbench windows can reconnect without changing their URL/origin.
- Verify an existing shared endpoint against the recorded PID/PGID, session ID and canonical server executable before allowing another Tauri window to attach.
- Reap New Window Tauri child processes from the spawning app process, and add Rust/static regression coverage for shared ownership, window leases, token persistence, attach verification, the upstream New Window action and Close Folder's stale-workspace guard.
- Operator must run the full overlay validator, Cargo format/tests, rebuild/restage Web/REH and complete macOS acceptance. No local compile, test or runtime PASS is claimed by this source change.

## v0.0.75 — deterministic runtime lock release and validator correction

- Explicitly issue `flock(LOCK_UN)` when a `RuntimeLock` is dropped, so inherited/duplicated descriptor references cannot extend an instance lock beyond its owner object's lifetime.
- Keep `parse_initial_payload` as a test-only re-export to remove the unused production import warning.
- Apply the exact rustfmt changes reported by the first macOS Cargo check.
- Mark `build-web-runtime-macos-arm64.sh` executable so the overlay validator and documented direct invocation agree with the Git file mode.
- Operator must rerun the overlay validator, `cargo fmt --check` and the complete Cargo test suite. This source correction does not claim those checks have passed.

## v0.0.74 — restore normal New Window behavior with independent Tauri application instances

- Replace the v0.0.73 same-WKWebView BrowserHostService empty-window override with a Tauri-only BrowserHostService adapter that invokes the scoped `open_new_window` command.
- Launch the current Tauri executable as a separate application process with a fresh UUID instance ID and allowlisted Workbench profile/debug payload.
- Keep the primary runtime data layout stable while giving each secondary instance a separate runtime lock, REH port, server-data directory, log sessions, connection-token file and managed process group.
- Share durable user settings and installed extensions across application windows; preserve the stable Keychain application identity and never copy tokens into per-instance data.
- Scan sibling instance runtime locks at startup; skip live siblings and use the existing executable/session verification before recovering an inactive orphan.
- Retain the same-WKWebView Close Folder route, but no longer use it for New Window.
- Add Rust regression tests, Workbench patcher fixtures, idempotence checks, least-privilege command permission and multi-instance operator acceptance documentation.
- Operator must run the complete overlay validator, Cargo format/tests, rebuild/restage Web/REH and accept the multi-window behavior on macOS. No compile or runtime PASS is claimed by this source update.

## v0.0.73 — correct duplicate Close Folder and single-WebView New Window lifecycle

- Filter the Tauri-native File menu so only the canonical `workbench.action.closeFolder` action is retained for the visible Close Folder label; suppress non-canonical duplicate labels and repeated copies of the same action.
- Fix the Tauri-only BrowserHostService empty-window path: force a same-window reuse so VS Code completes its expected `ShutdownReason.LOAD` lifecycle before navigating the existing WKWebView to the empty-workspace route.
- Retain the WorkspaceProvider Tauri adapter that preserves the current REH origin, token and unrelated URL query state; ordinary browser behavior remains unchanged.
- Extend the isolated Workbench patcher fixture to cover BrowserHostService reuse/shutdown semantics and idempotence.
- Extend the native-menubar static contract verifier to cover canonical Close Folder selection and the Tauri empty-window lifecycle.
- Record operator smoke evidence: Edit works, Selection is stable and other menu groups were reported normal; duplicate Close Folder and New Window white-screen failures remain subject to macOS retest after a fresh REH build.
- Operator must run the overlay validator, Cargo format/tests, rebuild/restage REH, then retest Close Folder followed by opening a different folder and File → New Window without restarting.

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

## v0.0.63 — accept Close Folder and persisted GitHub authentication at runtime

- Record the operator's macOS runtime confirmation that File → Close Folder works in the active single WKWebView.
- Record that GitHub authentication remains available after fully quitting and reopening the Tauri application; the Keychain-backed secret-storage path successfully persists and restores the session.
- Mark these two runtime acceptance criteria USER-VERIFIED PASS in the authoritative roadmap.
- Keep fresh Web/REH rebuild/staging with exact package identity and current-revision Cargo formatting/tests as independent pending evidence gates; do not infer them from the runtime report.
- Documentation/version update only; no application source or runtime behavior changes in this increment.

## v0.0.62 — accept complete operator overlay validation

- Record the operator's successful v0.0.61 macOS run of `./tauri-shell/scripts/validate-overlay.sh`, ending with `[PASS] Overlay static validation complete`.
- Confirm all 20 packaged browser extension entrypoints, both required TypeScript browser assets, native dialog/external URL, REH CSP, GitHub activation, Marketplace inventory refresh, Close Folder, Keychain, native-menu/IPC, Rust source-boundary and release-bundle static checks passed.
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

## v0.0.59 — single-WebView Close Folder and macOS Keychain authentication persistence

- Fix the Tauri-only empty-workspace path: WorkspaceProvider.open() now navigates the current WKWebView for Close Folder/empty-window transitions instead of attempting a browser popup. The existing ew=true URL builder continues to preserve tkn and unrelated query state.
- Add an idempotent Tauri Workbench adapter for a persisted ISecretStorageProvider that stores extension secrets in the macOS Keychain through Rust invoke commands.
- Store each secret separately in Keychain and maintain the keys() index in a separate Keychain item; serialize Keychain operations and validate secret keys.
- Register only four narrow commands (secret_storage_get, secret_storage_set, secret_storage_delete, secret_storage_keys) and allow them only in the main localhost capability.
- Keep non-Tauri browser/REH behavior unchanged; do not use transparent localStorage for Tauri extension credentials.
- Add Rust key validation tests, Workbench patcher idempotence fixtures and ACL/command registration checks.
- The pre-compile-web Tauri build applies the Close Folder and Keychain patchers. Operator validation, Cargo lockfile resolution, Web/REH build and real macOS restart acceptance remain pending.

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
- Add a Tauri-only REH WorkspaceProvider URL adapter for the single WKWebView. Empty-window/Close Folder and folder/workspace changes now replace only route parameters while preserving the authenticated `tkn` parameter and unrelated query state. Normal browser URL behavior remains unchanged.
- Add pure URL-builder regression tests for empty, folder and workspace transitions, plus static overlay validation contracts.
- Operator must rebuild `compile-web` + REH, stage the new package, run overlay validation, rerun Rust tests and verify GitHub login/Agent binding and Close Folder. The reported popup is not claimed fixed, and the new route is not claimed runtime-accepted until those checks pass.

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
