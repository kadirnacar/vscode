# Strict macOS release validation and first-run reset

## Production release prerequisites

Run the strict release pipeline from the VS Code repository root on Apple Silicon. Before the first expensive dependency/build step it requires:

- A valid `Developer ID Application: ...` identity in `APPLE_SIGNING_IDENTITY`, present in the local `security find-identity -v -p codesigning` list. An `Apple Development` identity is not a substitute for outside-the-Mac-App-Store distribution or notarization.
  - To create the certificate, use the Apple Developer account's **Certificates, Identifiers & Profiles → Certificates → + → Developer ID → Developer ID Application** flow. Generate a CSR, upload it, download the issued `.cer`, and install it in the Mac's Keychain. Apple's account help currently requires the Account Holder role for this action (cloud-managed Developer ID access has a separate authorized-admin route).
- One complete notarization credential set:
  - App Store Connect API key: `APPLE_API_KEY`, `APPLE_API_ISSUER`, readable `APPLE_API_KEY_PATH`; or
  - Apple ID: `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`.
- Pinned checkout Node/pnpm versions, Rust/Tauri toolchain and the expected `feat/tauri-shell-clean-start` branch.

Prefer API-key authentication where available. Keep the private key file and all Apple credentials outside the repository. The script validates that the required values exist without printing their contents.

After installing the certificate, verify it with:

```bash
security find-identity -v -p codesigning
```

The output must contain a valid identity beginning `Developer ID Application:`. Do not use the `Apple Development:` identity for this production release pipeline.

## Full validation with no silent skips

Run from the VS Code checkout:

```bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
```

The fail-fast pipeline checks the branch/toolchain, signing identity and notarization credentials; installs frozen-lockfile dependencies; diagnoses/builds/stages the Web/REH package; runs overlay, Rust, TypeScript and upstream test suites; then builds both `.app` and `.dmg` for `aarch64-apple-darwin`.

The pipeline uses Tauri's macOS release signing/notarization integration for the app. It then signs the DMG separately, submits it to Apple notarization, staples/validates the DMG ticket and runs final artifact verification. It records logs under `.build/tauri-full-validation/<timestamp>/`.

The test stages include Rust format, Clippy and Cargo targets with ignored tests explicitly included; client/test/build-tool typechecks; TSEC, Monaco, declarations and layer checks; build-system, Node and browser unit suites; desktop, remote, web, Agent Host and documentation integration tests. Any command failure stops the pipeline. Non-zero skipped/pending/ignored/todo summaries fail their stage. The runner does not rewrite upstream tests or bypass platform guards.

The final artifacts are expected under:

```text
tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/*.app
tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/*.dmg
```

The final verifier writes `release-manifest.json`, the DMG's `.sha256` file and a checksum for the manifest beside the DMG.

## Clean-machine and lifecycle acceptance

The automated pipeline cannot replace real-machine user acceptance. Install the final DMG on a clean Apple Silicon Mac without the source checkout or sibling REH package. Verify that the app uses only its embedded server resource. Exercise Finder/Launch Services, native menus/dialogs, normal editing/terminal workflow, Dock/windows and Cmd+Q cleanup.

Then test upgrade, downgrade/rollback and uninstall. Confirm the documented retention/removal of Tauri-owned settings, workspaces, installed extensions and Keychain-backed secrets. Never remove unrelated projects or another VS Code installation. Record the OS version, artifact SHA-256, source/REH identities and logs.

## Reset to a clean first-run state

To inspect the Tauri-owned data and app bundle deletion plan:

```bash
./tauri-shell/scripts/reset-macos-first-run.sh
```

After quitting all Code - OSS (Tauri) windows, the destructive mode can be run explicitly:

```bash
./tauri-shell/scripts/reset-macos-first-run.sh --execute
```

The script requires typing the exact confirmation `RESET com.kadirnacar.code-tauri`. It refuses to proceed while the Tauri executable or its managed REH server is running and does not kill processes. Review its printed plan before using it. It is a development reset helper, not a replacement for the Phase 5 uninstall/data-preservation acceptance.
