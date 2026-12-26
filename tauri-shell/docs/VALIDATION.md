## Full overlay static validation accepted — v0.0.61 — 2026-12-26

- [x] Operator pulled the latest `feat/tauri-shell-clean-start` branch; Git reported `Already up to date`.
- [x] `./tauri-shell/scripts/validate-overlay.sh` completed with `[PASS] Overlay static validation complete`.
- [x] Tauri resource validation passed against the staged REH package.
- [x] All **20 packaged browser extension entrypoints** passed, including GitHub Authentication; both required TypeScript browser assets passed.
- [x] Native dialog and external URL bridge fixtures passed; patch idempotence passed.
- [x] REH IPC CSP fixture and idempotence passed.
- [x] GitHub server-distro activation fixture passed.
- [x] Marketplace post-authentication inventory refresh fixture passed; second application was correctly identified as already applied.
- [x] Single-WebView Close Folder and macOS Keychain secret-storage fixtures passed; both patchers were idempotent.
- [x] Native MenuRegistry bridge, native-menu DTO/IPC, scoped permission and event-listener checks passed.
- [x] Rust source-boundary and release bundle source checks passed, including the macOS arm64 build gate, Node architecture, resource identity and containment checks.
- [x] Final validator marker: `[PASS] Overlay static validation complete`.
- [ ] Web/REH production build and server bundle restaging after the Tauri Workbench adapters.
- [ ] Fresh v0.0.62 Rust format/test output; the operator's immediately preceding run reported `cargo fmt --check` without diagnostics and **41 passed, 0 failed**. The v0.0.61 change after that Rust run only touched the Python validation fixture and docs.
- [ ] Runtime acceptance for same-window File → Close Folder and GitHub Keychain secret persistence after full app quit/relaunch.
- [ ] Production signing, notarization, clean-machine installation and release publication remain open.

This run validates static overlay integration and staged Web extension resources. It does not mean that the Web/REH TypeScript build or a production Tauri bundle was compiled during this command.

## Runtime acceptance: Close Folder and GitHub session persistence — v0.0.63 — 2026-12-26

- [x] Operator confirms File → Close Folder works in the active Tauri WKWebView.
- [x] Operator confirms the GitHub authenticated session remains available after fully quitting and reopening the Tauri application.
- [x] The full-restart result verifies that the Keychain-backed secret-storage path successfully persists and retrieves the GitHub session in the tested macOS development runtime.
- [ ] Rebuild and stage the Web/REH runtime after the Workbench patchers; record the package commit/version and selected server path.
- [ ] Run `cargo fmt --check` and `cargo test` on the current branch revision for version-matched native evidence.
- [ ] Production app signing, notarization, clean-machine installation and release publication remain pending.

Evidence qualification: the runtime result above is operator-reported. No exact REH package identity, selected runtime path, terminal log, or fresh current-revision Cargo output accompanied the confirmation. It is therefore a feature runtime acceptance for the tested development build, not a claim that the remaining build and release gates passed.

## Startup coordinator extraction — v0.0.64 — 2026-12-26

- [x] Extract Tauri setup orchestration from app.rs into app/startup.rs.
- [x] Add explicit StartupContext, StartupPreparation, prepare and launch boundaries without changing intended runtime policy.
- [x] Extend static validation to check the module boundary and keep app.rs as a thin composition root.
- [ ] Operator runs ./tauri-shell/scripts/validate-overlay.sh.
- [ ] Operator runs cargo fmt --check and cargo test against the pulled v0.0.64 source.
- [ ] Operator runs cargo tauri dev and confirms normal startup, empty-workspace Close Folder, GitHub restart persistence and Cmd+Q cleanup.

No local compile, test or runtime result is claimed in this record. This is an implementation commit awaiting target-Mac acceptance.

## Startup coordinator Wry type correction — v0.0.65 — 2026-12-26

Operator build/staging evidence before the Rust compile failure:

- [x] All 20 packaged browser extension entrypoints passed.
- [x] Both TypeScript browser assets passed.
- [x] The complete staged REH package was copied and identity-verified: `commit=dc94ba35ea0b6b5bf5f64b2e81232b381f2ef7e1`, `version=1.152.0`, **4,319 files**.
- [x] GitHub compare confirms that the source changes after that package commit and before the reported Cargo run touched only `tauri-shell/src-tauri/src/app/startup.rs` and `tauri-shell/scripts/validate-overlay.sh`; no Workbench or REH inputs changed.

Operator-reported failure:

- [ ] `cargo fmt --check` reported formatting differences in the new `app/startup.rs`.
- [ ] `cargo test` failed to compile with four E0308 mismatches: generic `AppHandle<R>` values were passed to existing functions expecting the default Wry `AppHandle`.
- [ ] `cargo tauri dev` retried compilation and failed with the same four E0308 errors; no runtime session started from this attempt.

Correction committed in v0.0.65:

- [x] Use Tauri's default Wry runtime types for `StartupContext`, `StartupPreparation`, `initialize`, `prepare` and `launch`.
- [x] Apply the reported rustfmt layout changes.
- [x] Add a static regression check requiring the default-Wry type contract.

- [ ] Operator reruns `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Operator reruns `cargo fmt --check` and `cargo test`; success is not claimed until output is supplied.
- [ ] On success, launch with `cargo tauri dev` and recheck the runtime regressions.


## Startup coordinator final Wry type fix — v0.0.66 — 2026-12-26

Operator-reported result after the v0.0.65 correction:

- [ ] `cargo test` did not compile: E0425 reported that type parameter `R` was not in scope at `src/app/startup.rs:30`, on the remaining `window: WebviewWindow<R>` field.
- [x] Correct `StartupContext.window` to use `WebviewWindow`, matching Tauri's default Wry runtime and the now non-generic `StartupContext`.
- [x] Extend the startup source contract to reject any remaining `WebviewWindow<R>`, `AppHandle<R>` or `<R: Runtime>` occurrence.
- [x] Keep the correction limited to `tauri-shell/src-tauri/src/app/startup.rs`, the static validator and documentation. No Web/REH build input or upstream VS Code source is changed; the staged REH package identity remains `dc94ba35ea0b6b5bf5f64b2e81232b381f2ef7e1 / 1.152.0`.

Pending operator acceptance:

- [ ] Pull the latest branch and run `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Run `cargo fmt --check` and `cargo test`; both must complete successfully before claiming Rust acceptance.
- [ ] Then run `cargo tauri dev` and recheck Workbench startup, Close Folder, GitHub authentication persistence and Cmd+Q process cleanup.

No successful compile, test or runtime result is claimed for v0.0.66 yet.

## Operator verification and runtime diagnostics — v0.0.66 / v0.0.67 — 2026-12-26

Operator results on v0.0.66:

- [x] `./tauri-shell/scripts/validate-overlay.sh` completed with `[PASS] Overlay static validation complete`.
- [x] `cargo test` completed: **41 passed, 0 failed, 0 ignored**.
- [ ] `cargo fmt --check` reported one remaining formatting difference in `app/startup.rs`; v0.0.67 applies the exact rustfmt layout, pending a clean rerun.
- [x] `cargo tauri dev` reached runtime startup: token resolved on `127.0.0.1:61939`, Workbench management socket connected, Extension Host socket connected, and Remote Agent Host completed initialization and connected.
- [ ] Full interactive acceptance is not complete.

Runtime diagnostics and source-level corrections:

- [x] The `vscode.typescript-language-features is already registered` stack enters the dynamic `AbstractExtensionService._deltaExtensions` path. The routine checked additions against the existing registry but did not de-duplicate identifiers inside the current event batch. v0.0.67 adds a Tauri-only first-wins guard and logs both extension paths when a duplicate is skipped.
- [x] Copilot's local package manifest remains `buildType=dev`, but the Gulp invocation previously omitted `--dev`; Copilot esbuild therefore externalized `source-map-support` and `dotenv` even though `configureDevPackages` requires them. v0.0.67 adds `--dev` only to the explicitly marked local Tauri REH build.
- [x] Source inspection confirms Copilot's `ConversationFeature` registers chat participants only after a Copilot token or BYOK model is available. The supplied log reports no GitHub session initially and later shows authentication attempts, but no confirmed completion. `No default agent registered` is consistent with a pre-token startup; sign-in/token acceptance is still pending.
- [ ] Fresh Web/REH build and package staging after v0.0.67. The prior staged package must not be reused because the adapters change Workbench/runtime build output.
- [ ] Confirm no duplicate TypeScript registration error (or that a path-aware warning replaces it), no `source-map-support` MODULE_NOT_FOUND, Copilot token acquisition, default Agent registration, and successful Skills/MCP receipt listing after GitHub sign-in.
- [ ] `vsda.js` / `vsda_bg.wasm`, `managed_settings`, `mcp_registry` and source-map 404s remain separately observed. They are not changed by this increment; judge their relevance from post-authentication behavior instead of assuming every 404 is fatal.

Evidence qualification: this runtime log demonstrates native startup and the Workbench/REH host connection path. It does not establish successful GitHub authentication in this specific run, Copilot token availability, default Agent registration, Skills/MCP inventory access, or complete runtime acceptance.

