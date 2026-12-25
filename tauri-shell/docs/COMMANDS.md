# Command reference

Run repository-level commands from the root of `kadirnacar/vscode`.

```bash
# Fork-pinned runtimes: .nvmrc and package.json are authoritative
nvm install
nvm use
node --version
corepack enable
corepack pnpm --version

# Install dependencies. This must exit successfully before building.
corepack pnpm install --frozen-lockfile

# If the postinstall fails in remote/.pnpmfile.mjs, diagnose that separately:
./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh

# Build all browser Extension Host bundles, then package the macOS Apple Silicon REH server
# This order is required: the REH package task does not invoke compile-web itself.
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh

# Backward-compatible alias; delegates to build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/build-server-macos-arm64.sh

# Local Gulp output is ../vscode-reh-web-darwin-arm64 (sibling of this checkout).
# The Azure pipeline alone renames it to ../vscode-server-darwin-arm64-web.
# If launcher detection fails despite a completed Gulp task, inspect both paths
./tauri-shell/scripts/inspect-server-output.sh

# Verify every packaged browser entrypoint before copying to Tauri resources
./tauri-shell/scripts/verify-packaged-web-extensions.sh ../vscode-reh-web-darwin-arm64

# Reuse the existing completed build, verify browser assets, and copy it into Tauri resources
./tauri-shell/scripts/stage-existing-server-bundle.sh

# (For a full rebuild only) rerun compile-web + REH Gulp packaging
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh

# Validate overlay source assets/configuration (static checks only)
./tauri-shell/scripts/validate-overlay.sh

# Inspect TypeScript web-extension bundle and Extension Host logs
./tauri-shell/scripts/diagnose-typescript-web-extension.sh

# Start the Tauri shell
cd tauri-shell
cargo tauri dev

# Icons are included in this overlay; regenerate only after changing ui/icon.svg
cargo tauri icon ui/icon.svg
cargo tauri build --target aarch64-apple-darwin
```

The Tauri dev window can now start before the server bundle is staged; it will show a Turkish
instruction instead of aborting. This is only a shell-startup fallback, not a substitute for the
actual VS Code server package. The local Gulp package directory is a sibling of the checkout.
