# Strict macOS validation and first-run reset

Two operator scripts live in the tauri-shell/scripts folder.

## Full validation with no silent skips

Run from the VS Code checkout:

~~~bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
~~~

The script targets macOS Apple Silicon and the branch feat/tauri-shell-clean-start. It checks the pinned Node/pnpm versions, installs the locked dependencies, applies/builds/stages the Web/REH runtime, verifies package identity, runs overlay and native-menu validators, checks all Tauri shell scripts, and runs Rust/TypeScript/VS Code tests before building and verifying the production app bundle.

The test stages include:

- Rust format, Clippy and all Cargo targets with --include-ignored. Rust documentation tests run with --include-ignored only when Cargo metadata declares a library/proc-macro doctest target; a binary-only Tauri package reports this stage as not applicable rather than failing or inventing a library target.
- VS Code client, unit-test and build-tool typechecks plus declaration/security/layer checks.
- Build-tool tests, Node unit tests and the complete browser unit suite (Chromium, Firefox and WebKit).
- Electron unit tests, desktop integration, remote integration, web integration, Agent Host end-to-end tests and documentation release tests.
- Production Tauri app bundle generation and embedded REH integrity verification.

The script clears inherited VSCODE_SKIP_* environment flags. It does not use test filters. Cargo ignored tests are explicitly included. Every test command's output is scanned for non-zero pending/skipped/ignored/todo counts; any such report fails that stage. The Tauri test sources are also checked for explicit .skip/x* declarations.

Important distinction: there is no safe universal mechanism to force arbitrary upstream Mocha tests declared with .skip or guarded by unsupported-platform conditions to execute. This script does not rewrite upstream tests or bypass their guards; it fails the test stage when the runner reports skipped/pending tests, so the run cannot be mistaken for a complete PASS. Those individual tests must then be corrected at their source.

The pipeline is fail-fast: when a prerequisite or test stage fails, later dependent stages are not run and the script reports STOPPED, never PASS. Logs are written under .build/tauri-full-validation/<timestamp>/.

## Reset to a clean first-run state

First preview the deletion plan:

~~~bash
./tauri-shell/scripts/reset-macos-first-run.sh
~~~

Then, after quitting all Code - OSS (Tauri) windows, execute:

~~~bash
./tauri-shell/scripts/reset-macos-first-run.sh --execute
~~~

The destructive mode asks you to type:

~~~text
RESET com.kadirnacar.code-tauri
~~~

It removes only data and app bundles belonging to bundle identifier com.kadirnacar.code-tauri: the Tauri Application Support profile (including user-data, server-data, extensions, runtime locks, tokens and logs), app-scoped caches, WebKit/HTTP storage, preferences, saved state, crash logs, indexed extension secrets in the app's dedicated Keychain service, and installed .app bundles found by Spotlight or the standard Applications folders.

It refuses to proceed while the Tauri executable or its managed REH server is running. It does not kill processes. It does not delete the source checkout, the adjacent REH build output, another VS Code product, shared macOS WebKit databases, general GitHub credentials, or unrelated Keychain entries. Generated build products inside the source checkout are retained.

A successful reset means the next app launch creates new app-owned profile data, connection token, port record, log session and runtime/window leases. It does not build or reinstall the app; run the strict validation/build script afterwards to produce a fresh app bundle.
