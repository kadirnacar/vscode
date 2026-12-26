# Tauri Shell — Master Development Roadmap

**Authoritative project plan:** this document is the source of truth for sequencing, implementation status and acceptance. Detailed historical notes remain in CHANGELOG-OVERLAY.md, implementation gates in docs/IMPLEMENTATION-PLAN.md, operator evidence in docs/VALIDATION.md and docs/PHASE-2-ACCEPTANCE.md, and architectural decisions in docs/DECISIONS.md.

**Roadmap revision:** 0.0.59  
**Baseline branch:** feat/tauri-shell-clean-start  
**Baseline commit audited:** bec937b615796a34883bad40427d3127aabb484d  
**Audit date:** 2026-12-26  
**Current target:** macOS Apple Silicon (aarch64), Tauri v2, Rust native shell, VS Code Web/Remote Extension Host (REH) runtime.

---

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
- Working branch: **feat/tauri-shell**
- Local checkout reported by the operator: **/Volumes/Veri/github/vscode-tauri-port**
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

## 2.7 Single-WebView Close Folder and persistent GitHub authentication (v0.0.59)

Two Tauri-specific gaps were isolated. First, the Workbench already generated the token-preserving empty-workspace route, but WorkspaceProvider.open() still used the generic browser popup branch when reuse was false. A single WKWebView has no second browser window to receive that request, so File → Close Folder appeared inert. Second, the REH web client sees a remoteAuthority but does not supply vscode-secret-key-path; the generic browser bootstrap consequently selected the in-memory remote secret-storage fallback instead of a persisted embedder provider.

- [x] Add a Tauri-only, idempotent Workbench patcher so an empty-workspace transition navigates the current WKWebView while preserving the existing Tauri workspace URL builder, connection token and unrelated query state.
- [x] Preserve all generic browser and non-Tauri server-distro popup/reuse behavior.
- [x] Add a Tauri-specific ISecretStorageProvider bridge backed by the macOS Keychain through narrow Rust commands; use one Keychain item per extension secret and a separate Keychain index entry for keys().
- [x] Keep secret values out of WebView localStorage, user-data files and logs. Do not copy or cache GitHub tokens in the Rust process.
- [x] Scope the four secret-storage commands to the main window localhost capability and add an explicit custom Tauri permission.
- [x] Add Rust key validation tests, patcher source-anchor/idempotence fixtures and static ACL/command-registration checks.
- [x] Apply both Tauri-only Workbench patchers before compile-web.
- [ ] Operator runs validate-overlay.sh, the Web/REH build, bundle staging, cargo fmt --check and cargo test; allow Cargo to update Cargo.lock for the new macOS-only Keychain dependency and review that diff.
- [ ] Runtime-accept File → Close Folder: the active WKWebView must transition to the empty Workbench without opening a popup and must retain its tkn connection parameter.
- [ ] Runtime-accept GitHub persistence: sign in once, quit the Tauri app completely, relaunch with cargo tauri dev, and confirm that GitHub Authentication and Agent Host resolve the existing session without another login.
- [ ] Confirm Keychain access/authorization behavior with the actual macOS dev build signature; first access may cause macOS to request user approval.

The native Keychain provider is selected only when Tauri's __TAURI__.core.invoke API exists. Normal browsers and non-Tauri REH sessions retain the existing upstream provider selection.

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

**Status: PARTIALLY IMPLEMENTED — modularization landed; full architecture and acceptance review pending.**

Current module tree:

~~~text
tauri-shell/src-tauri/src/
├── main.rs
├── app.rs
├── app/
│   └── lifecycle.rs
├── commands.rs
├── commands/
│       ├── external_url.rs
│       └── native_menu.rs
├── server/
│   ├── mod.rs
│   ├── bundle.rs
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
- [ ] Continue the app review by extracting server startup orchestration into a cohesive `app/startup.rs` module after the lifecycle extraction passes Mac validation.
- [ ] Keep server bundle identity, private profile management and process supervision in distinct modules.
- [ ] Encapsulate child process, runtime lock, Workbench origin, pending Finder opens and state transitions behind explicit APIs.
- [ ] Add typed domain errors and consistent structured diagnostics at process/package boundaries.
- [ ] Define traits only for genuine replacement points (for example runtime backend or test doubles).
- [x] Narrow production module surfaces: package/runtime validators and state-parsing helpers are test-only re-exports; native-menu DTOs are imported through their owning module; process-group waiting remains internal. v0.0.43 operator validation PASS (2026-12-26: `cargo fmt --check`, 41/41 tests, and successful debug compilation).
- [ ] Avoid broad public visibility, shared mutable state and direct mutex-field manipulation across features.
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
- [x] Use a single-instance runtime lock and managed process group.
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

### Phase 6 — Additional platforms and advanced product capabilities

**Status: PENDING — do not start before macOS release gates are stable.**

- [ ] Evaluate Windows Tauri packaging and process supervision.
- [ ] Evaluate Linux Tauri packaging, desktop integration and process supervision.
- [ ] Add platform-specific profile, path, menu and file-association implementations.
- [ ] Keep shared domain behavior platform-neutral and isolate OS APIs behind narrow adapters.
- [ ] Re-run the full acceptance matrix independently on every supported operating system and architecture.

**Exit gate:** each added platform has its own build, package, security, integration and clean-machine evidence.

---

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

Continue Phase 1. The cancelled Chat/Agents suppression initiative must not be reintroduced.

1. **Rust foundation — PASS:** v0.0.43 formatting and 41/41 Rust tests passed; the REH session reached readiness with Extension Host and Agent Host under one managed process group.
2. **Cmd+Q shutdown ownership — USER-VERIFIED PASS:** the operator reports runtime state `stopped`, PID/PGID zero, no listed owned PIDs and no remaining REH/Agent Host listeners after Cmd+Q. This accepts complete cleanup for the reported run.
3. **Built-in Chat/Agents rollback — USER-VERIFIED PARTIAL PASS:** Chat and Agents UI are visible; a Chat greeting returned an AI response after the missing-Copilot-extension popup was dismissed. Run a tool-using Agent task before accepting Agent functionality end-to-end.
4. **Finder/native opening — USER-VERIFIED PARTIAL PASS:** native file/folder opening and file drag/drop work. Close Folder does not work; Dock reopen, close-to-hide and broader Finder association cases remain pending.
5. **Upstream Copilot Chat behavior — RESTORED IN v0.0.47, OPERATOR RETEST PENDING:** remove the Tauri-only `VSCODE_TAURI_DISABLE_COPILOT` flag and all package/staging/runtime rejection gates for the extension, default-agent selection, auto-update registration and auth-trust metadata. The VS Code `build/gulpfile.reh.ts` and root `product.json` remain untouched. Rebuild REH and verify extension availability plus GitHub login/Agent binding against upstream behavior.
6. **Close Folder single-window route — IMPLEMENTED IN v0.0.46, OPERATOR RETEST PENDING:** REH's `WorkspaceProvider` creates `?ew=true` from origin/path for an empty workspace, dropping the Tauri `tkn` parameter. The Tauri-only navigation helper now retains the connection token and unrelated query state while replacing `folder`, `workspace`, `ew` and `payload`. Normal browser navigation remains unchanged. Unit and static regression checks added; rebuild Web/REH and verify Close Folder.
7. **Next Phase 1 implementation after the v0.0.47 operator validation:** extract server startup orchestration from `app.rs` into `app/startup.rs`, with an explicit startup context/result. Keep process ownership in `server::runtime` and package/profile policy in existing modules.

**Operator evidence (2026-12-26):** Chat/Agents surfaces visible; Chat answered a greeting after popup dismissal; native file/folder opening and file drag/drop reported working; Cmd+Q leaves runtime ownership stopped and no owned processes/listeners in the supplied diagnostics. REH readiness was previously accepted with management connection, Extension Host and Agent Host active.

**Not yet accepted:** upstream Copilot Chat install/sign-in/Agent-binding behavior after a clean REH rebuild; Close Folder after the Tauri route fix; end-to-end tool-using Agent task; Dock reopen, close-to-hide, full Finder associations and repeated cycles. Keep Phase 1 IN PROGRESS until all exit-gate evidence is collected.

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
- Release resource integrity: docs/RELEASE-BUNDLE-INTEGRITY.md.

When two documents disagree about project status, use this roadmap's status table and the latest dated validation evidence. Update the other document in the same work item so the discrepancy does not persist.
