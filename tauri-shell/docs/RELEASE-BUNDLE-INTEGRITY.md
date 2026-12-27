# Production macOS release artifact integrity

## Embedded runtime contract

The production application must be self-contained. Its VS Code Web/REH server is embedded at:

```text
Code - OSS (Tauri).app/Contents/Resources/resources/vscode-server-web/
```

A release build must not resolve the server from a developer checkout, sibling Gulp output, environment override or stale build directory. Production runtime resolution uses only the bundled Tauri resource directory.

## Build-time and runtime identity

The staged package is:

```text
tauri-shell/src-tauri/resources/vscode-server-web/
```

Its `product.json` commit/version are captured by the Tauri build and checked at runtime. The staged and embedded package identities must match each other and the source checkout used to create the package.

Required package content includes:

- Executable `bin/code-server-oss` launcher and `node` runtime.
- Regular `out/server-main.js`.
- `node_modules/` and `extensions/`.
- Valid `product.json` commit and version.
- Required packaged browser extension entrypoints and TypeScript web worker.
- arm64 architecture for the app executable and packaged Node runtime.

Upstream Copilot Chat and built-in Chat/Agents product metadata remain as provided by the fork; the Tauri packaging path must not silently rewrite or exclude them.

## Signing and notarization

- Sign the app using a valid **Developer ID Application** identity with hardened runtime.
- Tauri's macOS release build handles app signing and app notarization when the required Apple signing and notarization environment is present.
- The resulting DMG is a separate distribution artifact: sign it independently with the same Developer ID Application identity, submit it separately using `notarytool`, then staple and validate its own ticket.
- Run `codesign --verify --deep --strict` on the app and strict signature verification on the DMG.
- Run `xcrun stapler validate` on both the app and DMG.
- Run Gatekeeper assessment for app execution and DMG opening, plus `hdiutil verify` for the disk image.

## Build and verification commands

On macOS Apple Silicon, with the staged package and required credentials available:

```bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
```

The strict runner builds both bundles for `aarch64-apple-darwin`, runs the existing embedded-runtime verifier, separately signs/notarizes/staples the DMG, and runs the final artifact verifier.

The DMG's independent signing/notarization stage can also be run by itself after the app/DMG build, with the Developer ID identity and one complete Apple credential tuple configured:

```bash
python3 ./tauri-shell/scripts/notarize-macos-release-dmg.py \
  "/path/to/Code - OSS (Tauri).dmg"
```

The helper is idempotent for an already-stapled DMG: it validates the existing ticket and does not submit the same image again.

The final verifier is also available for a previously generated pair:

```bash
python3 ./tauri-shell/scripts/verify-macos-release-artifacts.py \\
  "tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app" \\
  "tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/Code - OSS (Tauri).dmg" \\
  "tauri-shell/src-tauri/resources/vscode-server-web"
```

It checks app and Node architectures, bundle metadata, strict Developer ID signature, team/hardened-runtime evidence, notarization tickets, Gatekeeper assessments, DMG integrity and exact staged/embedded REH identity. It writes a JSON manifest plus SHA-256 checksum files beside the DMG. It does not submit artifacts to Apple; notarization submission is the separate DMG script and Tauri app-build step.

## Clean-machine and data-preservation acceptance

Install the final signed/notarized DMG on a clean supported Apple Silicon Mac with no source checkout or sibling REH package. Confirm the embedded server is sufficient for startup. Then exercise ordinary launch/quit, upgrade, downgrade/rollback and uninstall. Confirm settings, workspaces, extensions and Keychain-backed authentication survive supported upgrades, and unrelated projects or other VS Code profiles are not removed. Capture OS version, artifact hashes, source/REH identity and logs.

A valid signature or successful developer-machine launch is not a substitute for this acceptance.
