## Marketplace auth-refresh validator fixture correction — v0.0.61 — 2026-12-26

- [x] Operator ran `git pull --ff-only origin feat/tauri-shell-clean-start` and advanced to the v0.0.60 documentation/validator commit.
- [x] The staged server resource gate passed; the complete REH package replaced the fresh-checkout placeholder as expected.
- [x] All **20 packaged browser extension entrypoints** passed, including `github-authentication`; both required TypeScript browser assets passed.
- [x] Tauri config, native integration, Rust source-boundary and initial Workbench patcher checks passed up to Marketplace auth-refresh fixture execution.
- [x] Operator `cargo fmt --check` completed without diagnostics.
- [x] Operator `cargo test`: **41 passed, 0 failed, 0 ignored**.
- [x] Identify the validation failure as duplicate creation of the shared Agent Host fixture directory at `validate-workbench-integration.py` lines 220–221.
- [x] Change both directory setup calls to `mkdir(parents=True, exist_ok=True)`; no Workbench production patcher or Rust runtime source changed.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` against v0.0.61. The patch is committed but not yet executed in the operator's macOS checkout.

## Branch documentation, platform analysis and staged-resource validation — v0.0.60 — 2026-12-26

- [x] Operator supplied a fresh validation run that passed shell syntax, startup diagnostics, Tauri config/permissions and icon assets before failing because `README-placeholder.txt` was absent.
- [x] Source audit traced the mismatch: `copy-server-bundle.sh` copies the complete REH directory with `rsync -a --delete`, intentionally replacing the tracked placeholder with the real package contents.
- [x] Update `validate-overlay.sh` to accept either a fresh checkout with the tracked placeholder or a staged REH package with the launcher, Node runtime, server entrypoint, node_modules, extensions and valid browser extension assets.
- [x] Add a branch-specific root README and expand the master roadmap with explicit Windows/Linux dependencies, source blockers, platform-port plans and independent acceptance gates.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` against v0.0.60. The new code has not been run in the operator's macOS checkout.
- [x] The macOS-only Keychain dependency is present in the committed Cargo.lock (operator commit [13ad83a](https://github.com/kadirnacar/vscode/commit/13ad83a440e35fd4c56116640e455e4b366c3b95)).
- [ ] Operator `cargo fmt --check`, `cargo test`, Web/REH rebuild and runtime acceptance remain separate gates.
- [ ] Windows and Linux remain unimplemented future targets; this revision records the source audit and planned work, not cross-platform compatibility.

## Single-WebView Close Folder and macOS Keychain secret storage — v0.0.59 — 2026-12-26

- [x] Source audit confirmed that the Tauri workspace URL builder already emits the empty-workspace route, but WorkspaceProvider.open() routed that request through window.open() when reuse was false.
- [x] Add an idempotent Tauri-only patcher that routes empty-workspace transitions into the current WKWebView. The standard browser popup branch remains intact.
- [x] Source audit confirmed that Tauri's REH page lacks vscode-secret-key-path; with a remote authority, the generic browser bootstrap therefore did not receive a persisted embedder secret provider.
- [x] Add a Tauri-only ISecretStorageProvider backed by macOS Keychain. Store extension secret values as per-key Keychain items; keep only the key index in a separate Keychain item.
- [x] Register four Rust invoke commands and scope them through the custom allow-secret-storage permission in the main localhost capability.
- [x] Add patcher fixture/idempotence tests, static ACL registration checks and Rust key validation tests.
- [x] Add both patchers to the pre-compile-web Tauri build sequence.
- [ ] Operator run of ./tauri-shell/scripts/validate-overlay.sh.
- [ ] Operator Web/REH build and server-package staging.
- [ ] Operator cargo fmt --check and cargo test; Cargo must update the lockfile for the pinned macOS Keychain dependency.
- [ ] Runtime verify that File → Close Folder navigates the same WKWebView to the empty Workbench while preserving the connection token.
- [ ] Runtime verify that GitHub authentication survives a full app quit/relaunch and Agent Host resolves the stored session.
- [ ] Confirm macOS Keychain approval behavior for the actual Tauri dev-build signature.

## Post-authentication Skills/MCP inventory refresh — v0.0.58 — 2026-12-26

- [x] Source trace confirmed that Agent Host authentication is awaited by AgentHostContribution, but the Marketplace installation inventory loader did not observe completion of that authentication handoff.
- [x] Add a Tauri-only patcher that emits an inventory-invalidation event after the current authentication round completes; it carries no token, account or credential data.
- [x] Wire the event into the existing Marketplace provider onDidChange event so CustomizationInventoryLoader uses its normal refresh path.
- [x] Cover initial authentication, default-account changes, authentication-provider registration and authentication-session changes.
- [x] Add an isolated two-file fixture for exact source anchors, event wiring and idempotence; add static build/overlay checks.
- [ ] Operator run of ./tauri-shell/scripts/validate-overlay.sh.
- [ ] Operator Web/REH build and package staging after pulling v0.0.58.
- [x] Operator confirms that installed Skills, MCP servers and installation receipts are visible in the Tauri Workbench.
- [ ] Verify that the same inventory is restored after a full application restart using persisted GitHub authentication.

## GitHub Authentication activation ordering — v0.0.57 — 2026-12-26

- [x] Operator verified all 20 packaged browser extension entrypoints, including `github-authentication`, and both required TypeScript browser assets.
- [x] Operator confirmed that the Tauri native-menu **Send Test Notification…** action now sends a system notification successfully after v0.0.56.
- [x] Source audit found that the web server identifies itself as `embedderIdentifier: 'server-distro'` and that default-account startup previously forced `ActivationKind.Immediate` whenever a remote authority existed.
- [x] v0.0.57 applies normal activation only for Web `server-distro`; desktop remote and other environments retain Immediate activation.
- [x] Operator runtime confirms GitHub Authentication is active and the previous five-second provider-registration timeout no longer prevents authentication.
- [x] Operator confirms GitHub sign-in succeeds and the authenticated Agent Host agent runs successfully.
- [x] Operator confirms that the session-bound Skills list appears after GitHub authentication.
- [ ] Verify that the separate MCP server list/installation receipts load after authentication; this remains unconfirmed.
- [ ] Record the full `validate-overlay.sh`, Web/REH build and Rust formatting/test output for this version if not already captured.

## Tauri Workbench notification IPC CSP correction — v0.0.56 — 2026-12-26

- [x] Operator supplied a macOS Web Inspector log showing the REH Workbench origin and connection token resolved; renderer and Extension Host sockets connected; Remote Agent Host initialized.
- [x] The notification plugin's `ipc://localhost/plugin%3Anotification...` request was blocked by the REH page's `connect-src` directive.
- [x] Source inspection confirmed that REH generates a separate Workbench response CSP in `src/vs/server/node/webClientServer.ts`; the existing Tauri config CSP does not add sources to that HTTP response header.
- [x] v0.0.56 adds a Tauri-only environment-gated response CSP adapter and sets the flag only on the Rust-launched REH server process. The fixture validates conditional IPC sources and patch idempotence.
- [x] The operator's package verification had already passed all 20 browser entrypoints, including `github-authentication`, and both required TypeScript assets.
- [x] Restore `README-placeholder.txt`, removed by the operator's server staging commit, to preserve fresh-checkout resource-directory and Rust-test prerequisites.
- [x] Operator pulled v0.0.56, rebuilt the Web/REH package and staged the identity-verified 1.152.0 server distribution.
- [x] Operator confirmed the native-menu test notification succeeds without an IPC/CSP error.
- [ ] Inspect `Extension Host (Web)` logs to diagnose why `github-authentication` does not register its provider within the VS Code 5-second activation window. Do not change the upstream timeout until the activation failure is identified.
- [ ] Confirm GitHub sign-in, Agent Host session resolution, and session-bound skills/MCP installation listing.
- [ ] Confirm `cargo fmt --check`, Rust tests and full macOS runtime acceptance after the new overlay is pulled.

## Rust unit-test acceptance — 2026-12-26 (overlay v0.0.55)

- [x] Operator ran the Tauri Rust crate test suite after the release-runtime validator correction.
- [x] `cargo test`: **39 passed, 0 failed, 0 ignored**; test execution completed in 0.03 seconds.
- [x] Passing coverage includes profile migration/preservation, native menu DTO parsing, Finder file/folder/workspace routing, stable Workbench port selection, runtime lock exclusivity/corruption handling, process recovery and shutdown ownership, and release-bundle identity/runtime-file validation.
- [ ] `cargo fmt --check` result not included in the operator output supplied with this report; formatting acceptance remains unconfirmed.
- [ ] Full `validate-overlay.sh` rerun against v0.0.55 remains unconfirmed.
- [ ] Stage the existing REH package with `copy-server-bundle.sh` and proceed to Tauri launch/runtime acceptance.

## Release-runtime validator module-target correction — v0.0.55 — 2026-12-26

- [x] Operator reran the overlay validator; all checks through the browser/Workbench and upstream feature-policy sections passed.
- [x] The five runtime checks failed because their source variable was loaded from the intentionally thin `src/main.rs` composition root.
- [x] Source audit located all five expected contracts in `src/server/bundle.rs`: expected commit/version comparison, launcher/Node executable checks, production override rejection, app resource-directory resolution and canonical path containment.
- [x] Operator's standalone packaged extension check passed all 20 browser entrypoints and both required TypeScript assets.
- [x] v0.0.55 changes only the static validator's target module and its documentation/version records; no Rust runtime behavior changes.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Run Rust formatting and unit tests.

## Packaged browser-extension verifier correction — v0.0.54 — 2026-12-26

- [x] Operator's REH log shows `vscode-reh-web-darwin-arm64-min-ci` and `vscode-reh-web-darwin-arm64-min` both completed.
- [x] The post-build verifier failed for every extension manifest with `name 'json' is not defined`; the failure was caused by a missing Python `json` import in the verifier.
- [x] The verifier separately confirmed `typescript-language-features/dist/browser/extension.js` and `typescript/tsserver.web.js` exist. The remaining browser entrypoints could not be assessed in that run.
- [x] The architecture feature-boundary check also reported a failure. The source-controlled architecture note now has an explicit boundary map, and the check reports the exact missing module paths on any subsequent failure.
- [x] v0.0.54 imports `json` and adds an isolated verifier fixture that exercises a manifest, a browser entrypoint and both required TypeScript assets.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Confirm all real packaged extension manifests and browser entrypoints pass, then proceed with runtime acceptance.

## MenuRegistry patcher fixture directory correction — v0.0.53 — 2026-12-26

- [x] Operator pulled v0.0.52; Python AST checks and native menu contract checks passed.
- [x] Both native dialog/external URL patch fixture applications passed, including idempotence.
- [x] The MenuRegistry patch fixture failed because its minimal checkout had no `src/vs/workbench/browser/` directory; the patcher attempted to write the generated TS file without creating its parent.
- [x] v0.0.53 creates the target parent directory before writing and adds child-process stdout/stderr forwarding to future patcher failures.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Install pinned root and remote dependencies; run the Web/REH build.
- [ ] Review generated Workbench source changes and complete native menu, dialog and external URL runtime acceptance.

## MenuRegistry patcher indentation correction — v0.0.52 — 2026-12-26

- [x] Operator pulled v0.0.51 and confirmed shell, Tauri configuration, icons, Rust source and earlier static validations passed.
- [x] Python parsing advanced past the prior newline-literal issue but stopped with `IndentationError: unexpected indent` at the MenuRegistry import insertion.
- [x] v0.0.52 aligns that insertion with the outer `if IMPORT not in entry_text` block, leaving the nested missing-anchor failure check inside its own branch.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Install pinned Node/pnpm dependencies and run the Web/REH build.
- [ ] Review generated TypeScript changes and complete native menu/dialog/external URL runtime acceptance.

The user-reported Web/REH build attempt stopped before Gulp execution because `node_modules/gulp` was absent; this remains an uncompleted prerequisite, not a build failure.

## MenuRegistry patcher syntax correction — v0.0.51 — 2026-12-26

- [x] Operator pulled v0.0.50 and confirmed all pre-Workbench static checks passed.
- [x] The new Workbench validator stopped at Python AST parsing because `apply-menubar-integration.py` contained an actual newline inside a quoted string literal.
- [x] v0.0.51 changes the import insertion to `anchor + "\\n" + IMPORT`, preserving the intended one-line Python string expression.
- [x] Operator's Web/REH build attempt stopped before dependency checks/build because `node_modules/gulp` is absent. No TypeScript compilation is claimed.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Install root and remote dependencies with the repository-pinned package manager, then rerun the Web/REH build.
- [ ] Review generated Workbench source changes and perform runtime acceptance.

## Clean-start Workbench integration recovery — v0.0.50 — 2026-12-26

- [x] Operator fast-forwarded to v0.0.49; shell syntax/permissions, startup diagnostics, Tauri configuration, icons, Rust handler registration and earlier Rust static checks passed before validation stopped.
- [x] The failure was a stale validator dependency on `$REPO_ROOT/patches/apply-workbench-integration.py`; the clean-start branch contains no repository-root `patches/` directory.
- [x] Source audit confirmed that the clean-start checkout had not applied the Workbench native dialog bridge to `fileDialogService.ts` / `abstractFileDialogService.ts`, the validated external URL bridge to `window.ts`, or the MenuRegistry-driven native menu import/source.
- [x] The Tauri Rust native-menu command, DTO, event dispatch, scoped capability and debug-only inspector implementation remain present.
- [x] v0.0.50 moves the two Workbench patchers and native menubar source under `tauri-shell/`, calls them before `compile-web`, and replaces the obsolete root-patches checks with current-source anchor checks and isolated idempotence fixtures.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Run `./tauri-shell/scripts/build-web-runtime-macos-arm64.sh`; inspect the resulting Workbench source diff and confirm the Web/REH TypeScript packaging build passes.
- [ ] Restage the REH package and verify the native file/folder/workspace/save dialogs, external HTTP/HTTPS/mailto opening, and MenuRegistry-driven native menu behavior at runtime.

This recovery adds the omitted source-integration machinery; it does not claim that the operator's TypeScript build, Tauri runtime or macOS acceptance has been executed.

## Modular invoke-handler static check correction — 2026-12-26

- [x] Operator run passed shell syntax/permissions, startup diagnostic syntax and smoke test, Tauri config/permission checks, and icon checks.
- [x] The only reported failure was the static assertion expecting short function names inside `generate_handler!`.
- [x] Source inspection confirms `app.rs` registers the feature-owned handlers by fully qualified module path.
- [x] v0.0.49 updates the assertion to those exact registered paths.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` remains pending.

## Overlay validator correction — 2026-12-26

- [x] Source audit identified a Python scope error in v0.0.47: the first Rust inventory block referenced `build`, `gulp`, `verify` and `copy` before those variables were loaded.
- [x] v0.0.48 moves the four upstream Copilot compatibility assertions into the later source/package validation block where those inputs are defined.
- [ ] Operator rerun of `./tauri-shell/scripts/validate-overlay.sh` is pending.

## Operator runtime acceptance and follow-up defects — 2026-12-26

- [x] User confirms built-in Chat and Agents surfaces are visible in the Tauri Workbench.
- [x] User sent `merhaba` in Chat and received an AI response after dismissing the missing-extension popup. This is a Chat response smoke test, not a complete Agent-tool workflow acceptance.
- [x] User reports native file/folder opening works, and dropping a file opens it in the Workbench.
- [x] After Cmd+Q, runtime ownership record is `state=stopped`, with PID/PGID zero and empty session/executable.
- [x] Post-quit process inspection for PIDs `73631, 83715, 83721, 83725, 84620, 84621, 84699` returned no process rows; listener inspection returned no REH/Agent Host listeners. The latest server log records a graceful management disconnect and Extension Host exit code 0. **Cmd+Q process cleanup is accepted for this run.**
- [ ] Rebuild the REH package with v0.0.47 and verify Copilot Chat's installation, sign-in and Agent-binding behavior against the upstream fork. The Tauri-only extension exclusion and product-metadata rejection gates have been removed; no popup fix is claimed without a fresh package/runtime test. Record the staged package commit and version with the result.
- [ ] Close Folder does not clear the Explorer workspace. Source audit found the REH `WorkspaceProvider.createTargetUrl(undefined)` constructs `?ew=true` from origin/path and drops the Tauri `tkn` query parameter. v0.0.47 retains the Tauri-only route builder that preserves the token and replaces only workspace query keys, plus regression tests. Rebuild the Web/REH package and verify Close Folder.
- [ ] Run a real Agent task that exercises Agent Host tools; the successful greeting response confirms Chat text response only.
- [ ] Verify Dock reopen, close-window-to-hide, Finder multi-item/workspace behavior and repeated launch/quit cycles.

## Runtime readiness report — operator diagnostics — 2026-12-26

- [x] Latest session directory: `d57ff865a8f54cc082ad6d55162646d7`.
- [x] Runtime ownership record is `state=running`, PID/PGID `83715`, session UUID matches the latest session, and the recorded executable is the adjacent REH launcher.
- [x] REH bound successfully to `127.0.0.1:61939`; stdout reported both `Server bound` and `Extension host agent listening`.
- [x] REH announced its Web UI URL on port `61939` (the connection token is intentionally not copied into this record).
- [x] Workbench-side management connection was established.
- [x] Extension Host connection was established and process `84620` launched.
- [x] Agent Host started; its IPC server listens on `127.0.0.1:54357` and the Workbench requested the upstream connection.
- [x] Process inspection shows launcher, server-main, file watcher, Extension Host, Agent Host and Agent Host file watcher all owned by PGID `83715`.
- [x] `lsof` independently confirms the REH and Agent Host loopback listeners on ports `61939` and `54357`.
- [x] **Accepted:** current managed REH session reached server readiness; management and Extension Host connections were established; Agent Host started; process ownership is consistent within the current PGID.
- [ ] The excerpt does not visually confirm that the Workbench rendered to the user, nor does it demonstrate a successful end-to-end Agent interaction.
- [ ] The output does not include a post-Cmd+Q process listing. Graceful shutdown, complete descendant cleanup and the prior orphan PID `73631`'s final exit remain separate acceptance checks.

## Operator validation report — overlay v0.0.43 — 2026-12-26

- [x] Operator pulled `feat/tauri-shell` with `git pull --ff-only origin feat/tauri-shell`; Git reported "Already up to date".
- [x] Local HEAD is `be0d8a001e5ededb1a2bac98c115835baf1ec40e`; `git status --short` produced no output, so the reported worktree was clean.
- [x] Operator ran `cargo fmt`; the subsequent `cargo fmt --check` completed without formatting diagnostics.
- [x] `cargo test`: **41 passed, 0 failed, 0 ignored**; test execution 0.03 s.
- [x] `cargo tauri dev` compiled the debug binary and launched it successfully.
- [x] No E0282 path-inference error or prior Rust unused-import/re-export warnings appeared in the reported build.
- [x] The only emitted build warning was the build-script package validation notice confirming staged server commit `ed884f7380e3496d0cfe25c462274f316c836165`, version `1.152.0`.
- [x] Runtime selected `/Volumes/Veri/github/vscode-reh-web-darwin-arm64` with the same package commit/version.
- [x] Startup detected orphaned session `340c1c2beb1348c3a4e04747db13aedd`, PID/PGID `73631`, and entered the recovery path.
- [x] Runtime reported persistent Workbench origin `http://127.0.0.1:61939/` and the one-time restoration of built-in Chat/Agents profile access.
- [ ] The supplied output does not show recovery completion, successful REH readiness/TCP handshake, a visible Workbench, or process-group cleanup. Startup recovery is therefore **partially evidenced, not accepted**.
- [ ] macOS lifecycle matrix: Finder open, Dock reopen, drag/drop, close-to-hide, Cmd+Q and complete process-group cleanup.
- [ ] Visually confirm built-in Chat and Agents are present and an Agent workflow works. Copilot Chat extension packaging and product metadata follow the upstream fork; no Tauri-specific exclusion is intended.

## Prior operator report — v0.0.41 (superseded by the v0.0.43 validation above)

- [x] The earlier `cargo test` run also reported 41 passed, 0 failed.
- [x] The runtime selected package commit `ed884f7380e3496d0cfe25c462274f316c836165`, version `1.152.0`.
- [ ] The earlier startup excerpt recorded entry into orphan recovery but not completion or Workbench readiness.

# Validation record

## Completed during preparation

- [x] Public fork page checked; repository is shown as a fork of `microsoft/vscode` with `main` selected.
- [x] Current fork `.nvmrc` inspected: `24.23.0`.
- [x] Current fork `package.json` inspected: `packageManager` is `pnpm@12.26.0` and `gulp` invokes the local Gulp installation.
- [x] Fork Gulp source inspected: target `vscode-reh-web-darwin-arm64-min`; local output is sibling `../vscode-reh-web-darwin-arm64`; launcher name is `product.json#serverApplicationName` (`code-server-oss`).
- [x] Azure pipeline rename inspected: `../vscode-reh-web-darwin-arm64` → `../vscode-server-darwin-arm64-web`.
- [x] Current server source inspected for dynamic port selection, startup output, token-file and data-directory arguments.
- [x] Tauri v2 resource/sidecar guidance inspected.
- [x] Overlay structure created and JSON/Shell syntax checks run before packaging (see delivery response for exact checks).

## Not completed

- [ ] `pnpm install` on the user's checkout.
- [ ] VS Code REH server build.
- [ ] `cargo tauri dev` or Rust compilation.
- [ ] WKWebView Workbench runtime test.
- [ ] Debugger, Copilot/auth, broad VSIX compatibility and production packaging.
- [ ] Release packaging, signing and notarization.

## Environment limitation

A local `git ls-remote https://github.com/kadirnacar/vscode.git HEAD` attempt failed because this execution environment could not resolve `github.com`. Consequently the archive is a source overlay and documentation package, not a modified full VS Code checkout. All unexecuted steps remain explicitly unchecked.
- [x] Rust dev resolver source updated to support the local sibling Gulp output and CI-renamed sibling output.


## User-reported runtime acceptance (2026-12-24)

- [x] Tauri v2 application launches on Apple Silicon.
- [x] VS Code Workbench is visible inside WKWebView.
- [x] Integrated terminal: `uname -m` reports `arm64`; Git 2.50.1; bundled Node.js v22.16.0.
- [x] Node test script executes and reports `darwin` / `arm64` / `PASS`.
- [x] File write from terminal succeeds.
- [x] Process inspection shows `code-server-oss`, Node `--type=extensionHost`, and Node `--type=ptyHost`.
- [ ] Native macOS File menu and folder picker: implementation added in v0.0.6; user runtime test pending.
- [ ] TypeScript web extension: activation error reported; root cause pending full underlying exception and browser bundle inspection.
- [ ] Process cleanup after app quit not yet verified.


## Updated user-reported runtime evidence (2026-12-25)

- [x] User confirmed the Tauri app launches and VS Code Workbench is visible in WKWebView.
- [x] User confirmed the integrated terminal, local workspace and Git smoke checks passed.
- [x] User confirmed TypeScript files work and IntelliSense is active after the `compile-web` + REH packaging sequence.
- [x] User process output confirmed a dedicated process group: launcher PID and PGID both `59246`, with `server-main`, Agent Host, file watcher and Extension Host descendants sharing PGID `59246`.
- [ ] v0.0.9 Rust supervisor has not yet been compiled or run on the user's Mac.
- [ ] After v0.0.9, verify one startup, Workbench navigation, normal Cmd+Q shutdown, and absence of the session's complete process group.


## v0.0.36 Chat/Agents source audit — 2026-12-25

- [x] GitHub branch `feat/tauri-shell` HEAD verified as `680a06e12053e048e97e6e030d88e80ae08510d3`.
- [x] Latest commit inspected; it changes version/documentation only. The preceding functional change is `dfc3a86a6c2d259c1d8dcf8f61685dd6c9888b63`.
- [x] User reported that the Tauri application built and launched successfully but the Chat/Agents interface did not visibly change.
- [x] Source audit found that `workbench.common.main.ts` statically imports Chat, Agent Host, Remote Agent Host, Agent Plugins, Inline Chat, MCP and related session contributions without the Tauri product flag.
- [x] Source audit found that `agentHost.contribution.ts` registers Agent Host contributions unconditionally.
- [x] Confirmed that the current `ChatSetupContribution` guard suppresses setup/sign-in/re-enable registration only; it is not a complete Workbench feature gate.
- [ ] Correct the actual Workbench entry-point/registration boundary for the Tauri-only build.
- [ ] Add tests for absent Chat/Agents views, activity entries, commands, menu items and re-enable actions.
- [ ] Add delayed-start and restore-session checks proving Agent Host process and agenthost.log are absent while Extension Host and PTY Host remain healthy.
- [ ] Rebuild REH and verify `product.json#tauriDisableBuiltInChat`, package identity, staged identity and the runtime-selected server path.
- [ ] Rebuild and run Tauri on macOS; record operator acceptance before marking Phase 1 complete.

Static source review is not a Workbench runtime test. This documentation update does not contain a Chat/Agents implementation fix, a new REH build, a Cargo test run or a new macOS acceptance result. See `../ROADMAP.md` for the ordered next steps.


## v0.0.37 Chat/Agents module-graph gate — implementation evidence

- [x] Move the common Chat/Agents/MCP/session/remote-coding-agent import group behind an awaited product-policy dynamic import.
- [x] Move web-only Agent Host client registrations, eager enablement service, MCP gallery and Agents Mode imports behind the same Tauri-only product policy.
- [x] Add the pure product-policy unit test covering standard products and the Tauri flag.
- [x] Add `verify-chat-agent-host-boundary.py` to static overlay validation and to the REH build preflight.
- [x] Retain the existing `ChatSetupContribution` guard and product metadata package gate as defense in depth.
- [ ] Run `./tauri-shell/scripts/validate-overlay.sh` on the operator's Mac.
- [ ] Run the Workbench build and produce the new REH package; confirm `product.json#tauriDisableBuiltInChat` is true.
- [ ] Stage the exact package and confirm source/staged commit and version identities match.
- [ ] Run `cargo fmt --check` and `cargo test` on the operator's Mac.
- [ ] Launch the new Tauri build and verify Chat/Agents/Agent Plugin/Remote Agent Host UI and commands are absent.
- [ ] Verify no Agent Host process/startup log is created after startup delay and restored-profile launch.
- [ ] Verify terminal, Extension Host, PTY Host, IntelliSense, debugger and third-party VSIX functionality remain healthy.

This commit records source changes and new tests; it does not claim that the source verifier, TypeScript tests, REH build, Rust tests or Mac runtime acceptance were executed in the operator's checkout.


## Operator build report — 2026-12-25 (overlay v0.0.37)

- [x] Web/REH packaging reached the browser-entrypoint verification stage; 20 browser entrypoints were checked.
- [x] Required TypeScript browser assets were present: extensions/typescript-language-features/dist/browser/extension.js and extensions/typescript-language-features/dist/browser/typescript/tsserver.web.js.
- [x] The complete server package was copied into tauri-shell/src-tauri/resources/vscode-server-web and identity-verified.
- [x] Operator checked both source and staged product.json: commit d3500cfdcd54c450253b727e37fdbea0d0e8dd28, version 1.152.0, tauriDisableBuiltInChat=true, and defaultChatAgent absent.
- [ ] cargo fmt --check — reported formatting differences in src/workspace.rs.
- [ ] cargo test — did not compile. Errors: Tauri-generated command helper macros not found because commands were re-exported under imported names; open_paths_or_queue missing from the native-menu module scope; Unix Permissions::mode() unavailable without PermissionsExt; and paths moved into workbench_url_or_queue before it was reused.
- [ ] cargo tauri dev — also stopped at the same Rust compile errors; no new runtime UI or Agent Host acceptance was obtained.

## Overlay v0.0.38 corrective source update

- [x] Use fully qualified command module paths in generate_handler! and expose the command feature modules within the crate.
- [x] Import the native workspace routing function and the Unix permission extension trait.
- [x] Borrow workspace-open paths and clone only for deferred queue storage.
- [x] Apply the rustfmt correction to workspace.rs.
- [ ] Rerun cargo fmt --check and cargo test on the operator's Mac.
- [ ] Launch Tauri and continue Phase 1 Chat/Agents/Agent Host runtime acceptance.

## v0.0.39 — cancellation of built-in Chat/Agents suppression

- [x] Restored `build/gulpfile.reh.ts`, `src/vs/base/common/product.ts`, `chatSetupContributions.ts`, `workbench.common.main.ts` and `workbench.web.main.ts` to the pre-opt-out fork snapshot at `6a52c8127d2a99c245d9c2963f6c37120dd7ab40`.
- [x] Removed the four Tauri-specific Workbench policy/module files introduced for Chat/Agents suppression.
- [x] Removed `tauriDisableBuiltInChat` from build, staging, package verification, release verification and Rust package validation.
- [x] Removed persistent `chat.disableAIFeatures: true` enforcement. Added a one-time migration to `false` for the existing Tauri profile and a marker so later user choices are not overwritten.
- [x] Removed the Chat/Agents and Agent Host suppression phase from the active roadmap.
- [x] Preserved the Tauri shell, root README, Tauri README/docs, native menus, server lifecycle, security and default Copilot Chat extension exclusion.
- [ ] Run overlay validation, `cargo fmt --check`, `cargo test` and target-Mac runtime checks after pulling this commit.

Earlier v0.0.35–v0.0.38 Chat/Agents suppression entries in this file and the changelog are historical records only. They are superseded by the v0.0.39 rollback and are not current product requirements.


## v0.0.41 — native application lifecycle extraction

- [x] Operator built and staged the REH package at commit `ed884f7380e3496d0cfe25c462274f316c836165`, version `1.152.0`; all 20 browser entrypoints and the required TypeScript web assets passed, and 4,260 files were copied with identity verification.
- [x] Operator confirmed the one-time profile migration marker exists and `chat.disableAIFeatures: false`.
- [x] Extracted the Tauri `RunEvent`/`WindowEvent` callback into `src-tauri/src/app/lifecycle.rs`; the app composition module now registers `lifecycle::handle_event`.
- [ ] `cargo fmt --check` after the extraction.
- [ ] `cargo test` after the extraction.
- [ ] macOS runtime checks for Finder open, Dock reopen, drag/drop, close-to-hide and Cmd+Q process-group cleanup.
- [ ] Confirm Chat/Agents UI and Agent workflow in the restored Workbench runtime.

The extraction is source-implemented but not yet operator-compiled or runtime-accepted. No claim of Cargo or macOS validation is made by this record.
