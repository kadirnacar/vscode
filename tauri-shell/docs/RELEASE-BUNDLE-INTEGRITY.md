# Production release bundle integrity

## Purpose

The production Tauri app must be self-contained. It must not resolve a server from a developer checkout, an environment override, or a stale build directory. The VS Code Web/REH server must be embedded at:

Code - OSS (Tauri).app/Contents/Resources/resources/vscode-server-web/

## Build-time gate

src-tauri/build.rs reads the staged resources/vscode-server-web/product.json and captures its commit/version into the Rust binary. Release builds fail before bundling unless all required package inputs exist:

- bin/code-server-oss and node are regular executable files.
- out/server-main.js is a regular file loaded by Node; it does not need an executable bit.
- node_modules/ and extensions/ exist.
- The package has valid commit and version metadata.
- Copilot Chat extension files and all Copilot-related `product.json` registrations are preserved from the upstream REH package.
- The release target is macos/aarch64, and the Node runtime contains arm64.

## Runtime gate

Debug builds retain their adjacent Web/REH development lookup and explicit VSCODE_TAURI_SERVER_DIR support. The selected package is checked against the identity captured from the staged resource directory.

Release builds:
- Reject VSCODE_TAURI_SERVER_DIR.
- Do not search the source checkout or sibling build directories.
- Resolve only Tauri's application resource directory plus resources/vscode-server-web.
- Reject a resource path that canonicalizes outside the app resource directory.
- Compare the runtime package's commit/version with the values embedded at compile time.
- Check launcher and Node executable permissions and required server files before spawning.

## Verify a produced .app

After building on macOS Apple Silicon:

    cd /Volumes/Veri/github/vscode-tauri-port
    ./tauri-shell/scripts/verify-release-bundle.sh "tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app"

The verifier compares the packaged identity to the staged source, checks arm64 architecture for the app executable and embedded Node runtime, requires executable permissions only on the launcher and Node runtime, checks out/server-main.js as a regular file, confirms required directories, and runs the packaged browser-entrypoint verifier.

## Operator acceptance

On the target Mac, run:

    ./tauri-shell/scripts/validate-overlay.sh
    ./tauri-shell/scripts/copy-server-bundle.sh
    cd tauri-shell/src-tauri
    cargo test
    cd ..
    cargo tauri build --target aarch64-apple-darwin
    cd ../..
    ./tauri-shell/scripts/verify-release-bundle.sh "tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app"

Then install and launch the .app on the development Mac and on a clean Apple Silicon Mac without the VS Code source checkout present.

This gate does not replace later code signing, notarization, Gatekeeper, or clean-machine acceptance.
