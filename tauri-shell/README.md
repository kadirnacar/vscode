# Code - OSS (Tauri shell)

**Overlay version: v0.0.144**

## Local macOS Ad-Hoc app and DMG build (2026-12-28)

The operator selected a local `.app`/`.dmg` build that does not use an Apple Developer account, Developer ID certificate, App Store Connect API key or notarization. Use Tauri's Ad-Hoc signing override; this does not change the tracked Tauri configuration:

```bash
cd tauri-shell/src-tauri
env \
  -u APPLE_SIGNING_IDENTITY \
  -u APPLE_CERTIFICATE \
  -u APPLE_CERTIFICATE_PASSWORD \
  -u APPLE_ID \
  -u APPLE_PASSWORD \
  -u APPLE_TEAM_ID \
  -u APPLE_API_KEY \
  -u APPLE_API_ISSUER \
  -u APPLE_API_KEY_PATH \
  -u APPLE_PROVIDER_SHORT_NAME \
  cargo tauri build \
    --target aarch64-apple-darwin \
    --bundles app,dmg \
    --config '{"bundle":{"macOS":{"signingIdentity":"-"}}}'
```

The first build attempt exposed a Rust compile error: `open_external_url` needed `ServerProcess::current_workbench_url()`, but the accessor was compiled only for tests. Commit `11e4efd32a58d12aab49e48fc74346a954936cdb` made the accessor available to application builds. The operator reran the Ad-Hoc build successfully: the `.app` and `.dmg` were produced, the app bundle verifier passed, `codesign --verify --deep --strict` passed for the app, and `hdiutil verify` passed for the DMG.

Produced files:

- `src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app` (631.97 MiB)
- `src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/Code - OSS (Tauri)_0.1.0_aarch64.dmg` (213.47 MiB)

The embedded REH identity matches the staged package (`bb6ed63043820c08c9860949e8ee234c83681cec`, version `1.152.0`). DMG SHA-256: `eb0ce4c3c5c1189563b682d08bad987a31dcb2c7944c404a3023086961d3bf21`. Tauri skipped notarization because no Apple credentials were configured; these are local Ad-Hoc artifacts, not notarized public-distribution packages. The operator subsequently confirmed local runtime PASS. The separate clean-Mac test is explicitly skipped for this local build; same-Mac baseline installation and later upgrade/rollback checks are in progress.

After a successful build, run `../scripts/verify-release-bundle.sh "$APP" resources/vscode-server-web` from `tauri-shell/src-tauri`, verify the app signature with `codesign --verify --deep --strict`, and verify the disk image with `hdiutil verify`. Ad-Hoc artifacts are local/test outputs: they are not Developer ID signed or notarized and do not provide broad Gatekeeper acceptance.

The stricter `validate-all-macos-no-skip.sh` workflow is reserved for an optional future notarized production release; it still requires Developer ID and notarization credentials.

## macOS lifecycle next step: upgrade and rollback (2026-12-28)

The operator explicitly skips the separate clean-Mac installation test for the current local Ad-Hoc artifact; this is a waiver, not a PASS. The read-only preflight found no app bundle installed in `/Applications` or `~/Applications`, and no app-specific Keychain secret index. Therefore the next step is a same-Mac baseline install into `~/Applications` after backing up Application Support and the current `.app`; this is not yet an upgrade. A distinguishable later build is required for true upgrade/rollback. Follow [MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md](docs/MACOS-UPGRADE-ROLLBACK-ACCEPTANCE.md). Do not use `reset-macos-first-run.sh --execute` during these tests.

## Local macOS Ad-Hoc runtime acceptance (2026-12-28)

The operator confirms successful launch of the generated app and PASS for all three runtime checks: Workbench load/REH startup; use of the embedded `Contents/Resources/resources/vscode-server-web/` runtime; and folder opening plus editor/terminal workflow. Local runtime acceptance is PASS for the development Mac. Clean-machine installation, upgrade/rollback and uninstall/data-preservation checks remain separate pending Phase 5.4 acceptance items.

## Normal VS Code New Window behavior (v0.0.76)

File → New Window keeps the upstream `workbench.action.newWindow` action and opens a separate Tauri application process with its own native window and platform webview. The Rust command now launches the current application executable on macOS, Linux and Windows. All windows attach to one shared REH server, persistent localhost origin, connection token, `server-data`, `user-data` and installed extensions, preserving origin-scoped Workbench state instead of appearing as a reset profile. Each native process has an independent window lease; only the last application process to exit stops the shared REH server.

File → Close Folder now has an operator-confirmed runtime PASS for repeated open/close navigation in both primary and secondary Tauri windows (2026-12-27). The same WKWebView renders the empty Workbench and can open another folder without restarting; see [WORKBENCH-WORKSPACE-NAVIGATION.md](docs/WORKBENCH-WORKSPACE-NAVIGATION.md).

The original Workbench **Reload Window** command is preserved. The operator now reports that Reload Window works in the Tauri app (2026-12-27). Its Tauri path waits up to five seconds for the normal storage flush, then reloads even if that flush rejects or remains pending; the condition is logged. Ordinary browser sessions retain the upstream awaited-flush behavior. A timeout is a liveness fallback, not a storage durability guarantee; see `docs/PHASE-2-ACCEPTANCE.md`. The operator confirms both Command Palette and extension API Reload Window paths restore the current workspace and reconnect to the same REH/origin without a timeout warning.

File → New Window's shared-origin lifecycle and cross-window Workbench behavior are now operator-verified FULL PASS (2026-12-27). Two application processes share one REH process/origin while retaining independent window leases. The new window starts empty; settings, theme, installed extensions and GitHub authentication are usable from both; separate folders can be opened/closed independently without disrupting the surviving window. See `docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md` and `docs/VALIDATION.md` for the acceptance record.

## Native macOS menubar (v0.0.104)

The operator reports that all native macOS menubar test actions and menu sections pass in the running Tauri application, including the Code - OSS application menu. The source-contract validator and the current `validate-overlay.sh`, `cargo fmt --check` and `cargo test` runs also passed. The interactive matrix is accepted in [MENUBAR-ACCEPTANCE.md](docs/MENUBAR-ACCEPTANCE.md).

## Stable macOS Keychain identity (v0.0.105)

The operator confirms the §2.17 relink/restart acceptance passed: after a Rust source relink the development executable was signed with the stable Apple Development identity; a subsequent launch reused that valid signature; `codesign --verify --strict` passed for bundle identifier `com.kadirnacar.code-tauri`; GitHub authentication remained active and no application Keychain permission/password prompt appeared. The accepted binary CDHash is `d06dd6bc4d1e7eac8552dcd6abe730d4e134cf85`. No broad Keychain ACL was introduced.

## Open VSX gallery package selection (v0.0.71)

The Tauri Web/REH build and staging scripts apply the four public Open VSX gallery endpoints only to the generated Tauri package. The debug Rust resolver now uses the same package candidate precedence as the staging script: the current adjacent `vscode-reh-web-darwin-arm64` Gulp output is preferred over CI-renamed and checkout-local fallback directories. This prevents an older sibling package from hiding the gallery configuration from the running app.

At startup, the Rust shell logs the canonical path as `Using VS Code server package: …`. The operator has confirmed the generated package's four endpoints, and the running Workbench has passed Extensions listing, search, details and installation (REH commit `d22db4b3aa14dc079071a0b3847bfa55db737eb2`, version `1.152.0`). Installed-extension target compatibility and activation remain separate checks.

## Restored upstream Workbench feature behavior (v0.0.39)

The Tauri port keeps the fork's built-in VS Code Chat, Agents, Agent Host, Remote Agent Host and MCP features available. The Workbench entrypoint files and product configuration in the repository root are restored to their pre-opt-out fork snapshot; no Tauri-only Chat suppression flag is added to REH product metadata.

Profiles created by an earlier Tauri build may contain `chat.disableAIFeatures: true`, which was previously re-applied on every launch. On the first launch after this update, the Rust shell changes that one setting to `false` and records a migration marker. It does not keep enforcing the value, so the user controls the setting from then on.

The Tauri shell does not impose a separate Copilot Chat packaging or product-metadata policy. The Copilot Chat extension directory and upstream `product.json` registrations (including `defaultChatAgent`, `builtInExtensionsEnabledWithAutoUpdates` and `trustedExtensionAuthAccess`) flow through the normal REH packaging process unchanged. The overlay does not modify the fork-root `product.json` or `build/gulpfile.reh.ts`.

## Fresh-checkout Rust test prerequisite (v0.0.33)

The tracked `src-tauri/resources/vscode-server-web/README-placeholder.txt` keeps the configured Tauri resource directory present in a fresh checkout. Debug `cargo test` is allowed to run before the Web/REH server package is built; the build script emits a warning and the app shows its setup screen if launched without a staged package. Before running the desktop app, build the macOS ARM64 Web/REH package and run `copy-server-bundle.sh` to replace the placeholder with the complete identity-verified server bundle. The static overlay validator checks that this placeholder remains tracked.

## Server resolver regression validator correction (v0.0.32)

The v0.0.25 server-bundle validator now checks the actual `resolve_server_directory` flow: in debug builds, the adjacent development package is preferred before the packaged-resource fallback. Its ordering check recognizes the current `let resource_dir = handle.path().resource_dir()` form and fails as a normal assertion rather than raising an exception when an older source expression is absent.

## Unified clean-start validation (v0.0.50)

Native Workbench patchers, MenuRegistry bridge source, Rust native-menu IPC, scoped event permissions, debug-only Web Inspector and current-fork patch anchors are checked by `scripts/validate-workbench-integration.py`. The test exercises both patchers against isolated fixtures and verifies repeated application is byte-identical. The packaged browser-extension verifier parses each extension manifest and resolves its declared browser entry; `validate-overlay.sh` also runs that verifier against an isolated fixture so JSON parsing and TypeScript asset checks are covered before scanning a real REH package. Server package identity and release-bundle checks remain in the main overlay validator. The obsolete root-level `patches/` regression scripts are not part of the clean-start overlay.

## GitHub Authentication startup ordering (v0.0.57)

The REH server identifies its Web Workbench as `server-distro`. During early startup, the default-account service previously requested GitHub provider activation with the Immediate mode used for desktop remote connections. That mode can defer an activation event while the REH Remote Extension Host is still starting. The overlay now requests normal activation only for Web `server-distro`, allowing the event to be delivered through the ready remote host. Desktop remote behavior is unchanged. This is an activation-order correction, not an authentication bypass or a feature opt-out. Later operator runtime evidence confirms GitHub sign-in, Agent Host session behavior and the post-authentication Skills/MCP inventory; see docs/VALIDATION.md and docs/PHASE-2-ACCEPTANCE.md.

## Tauri REH notification IPC policy (v0.0.56)

The active Workbench page is served from the REH server over `http://127.0.0.1:<port>`. Its `Content-Security-Policy` response header is generated by `src/vs/server/node/webClientServer.ts`; the Tauri bundle's own CSP setting does not replace this separate Workbench response header. The overlay applies `apply-server-csp-integration.py` before building and adds `ipc:` plus `http://ipc.localhost` to `connect-src` only when the Tauri Rust launcher sets `VSCODE_TAURI_ENABLE_IPC_CSP=1` for its own REH child process. Normal browser/REH server launches keep the upstream CSP unchanged. This permits the Tauri notification plugin's IPC bridge without adding wildcard network sources or broadening native command permissions.

## Operator script executable modes (v0.0.30)

Every shell script under `tauri-shell/scripts/` is committed with executable mode. The full overlay validator checks that permission and shell syntax before running feature regressions.

## Production release bundle integrity and distribution

Production builds resolve the Web/REH server only from `Contents/Resources/resources/vscode-server-web/`. The staged package identity is embedded at build time and rechecked at runtime; the release verifier also compares staged and embedded `product.json` commit/version, app and Node arm64 architecture, required runtime files and browser extension assets.

Phase 5 creates both `.app` and `.dmg` from one source checkout. The app is Developer ID signed with hardened runtime and notarized by the Tauri build. The final DMG is signed and submitted separately to notarization, then stapled and validated independently. Strict codesign, Gatekeeper, stapler and `hdiutil verify` checks produce a release manifest and SHA-256 checksum files.

Run the operator acceptance pipeline:

```bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
```

For final artifact verification, see `docs/RELEASE-BUNDLE-INTEGRITY.md`. Clean-machine installation and upgrade/rollback/uninstall data-preservation tests remain explicit Phase 5 operator acceptance gates; no result is inferred from building the app.

## Icon asset tracking correction (v0.0.29)

The repository no longer ignores the generated Tauri bundle icons. The `validate-overlay.sh` workflow calls `prepare-icons.sh`, which creates missing assets from `ui/icon.svg` using the Tauri CLI and validates PNG dimensions/RGBA encoding plus ICNS/ICO presence. This fixes fresh checkouts where `src-tauri/icons/` was absent.

## Release verifier correction (v0.0.28)

The release verifier requires executable permissions only for `bin/code-server-oss` and the packaged `node` runtime. The `out/server-main.js` entrypoint is a JavaScript file loaded by Node, so it is checked for regular-file presence rather than an executable bit. The historical v0.0.20 menu validator checks the Rust test module's imported symbol names without depending on formatting.

## Historical Tauri-only Copilot opt-out (v0.0.26–v0.0.46; superseded in v0.0.47)

Earlier overlays briefly opted the Tauri REH build out of the upstream Copilot Chat extension and removed related product metadata. That policy is no longer active. Version 0.0.47 removes the Tauri-only environment flag and all package, staging and runtime gates that rejected the extension or its product metadata. Copilot Chat packaging and product behavior now follow the upstream fork unchanged.

## Server bundle identity and debug selection (v0.0.25)

The server staging script now uses `rsync --checksum`, not only rsync's default size/mtime quick-check. This prevents a rebuilt package's `product.json` (or another asset) from being skipped when its byte length and modification time happen to match the previous copy. After staging, the script compares source and destination `product.json` commit/version values and fails closed on mismatch.

Debug Tauri builds now prefer the current adjacent `vscode-reh-web-darwin-arm64` build output before falling back to `target/debug/resources/vscode-server-web`. Release builds continue to use the packaged Tauri resource directory. Startup logs the canonical server package path selected.

After applying this overlay, run `./tauri-shell/scripts/copy-server-bundle.sh`, then `cd tauri-shell && cargo tauri dev`. The copy script itself does not rebuild Rust or the Web/REH runtime.

A separate Tauri v2 desktop shell around the official VS Code Web/Remote Extension Host (REH) web server build. The upstream VS Code source tree remains unchanged.

## Native menu event permissions (v0.0.23)

The main Workbench capability is limited to the `main` window and the local `http://127.0.0.1:*` server origin. It explicitly grants `core:event:allow-listen` and `core:event:allow-unlisten` so the Workbench can receive native menu action tokens and dispose its event listener. It does not enable the broader `core:default` permission set. Native menu structure synchronization remains a separate `allow-sync-native-menubar` command permission.

## Native keybinding accelerator correction (v0.0.24)

The Workbench menu bridge now uses the VS Code `ResolvedKeybinding.getElectronMenuAccelerator()` API for native menu shortcuts. Multi-stroke chords are intentionally omitted from native accelerators and remain handled by the Workbench. Shortcut resolution is isolated so a missing/unsupported accelerator cannot abort installation of the complete native menu tree.

After applying v0.0.24, rebuild the VS Code Web/REH runtime and restage the server bundle before launching Tauri. This patch changes `tauriNativeMenu.ts`, which is compiled into the Workbench bundle.

## Supported prototype target

- macOS on Apple Silicon (`aarch64-apple-darwin`).
- VS Code server package produced from the same checkout/commit as the UI shell.
- Tauri v2 + Rust; server process is launched and supervised by Rust.

Intel macOS remains a later target. Linux and Windows ports are now active Phase 6 work; each must use its own target-specific REH/Node package and native platform services rather than copying the macOS arm64 bundle.


## macOS shell compatibility note (v0.0.10)

The startup diagnostics script must run with Apple's system Bash 3.2. Do not use Bash 4 parameter transformations such as `${var^^}` in operator scripts unless the project explicitly pins a newer Bash. The diagnostics script uses a portable `case` statement to label stdout/stderr, and `validate-overlay.sh` runs it against isolated fixture logs as a runtime smoke test.

## 1. Prerequisites

From the VS Code repository root:

```bash
nvm install
nvm use
node --version                 # expected from this fork's .nvmrc: v24.23.0
corepack enable
corepack pnpm --version        # expected packageManager: 12.26.0
corepack pnpm install --frozen-lockfile
```

**Important:** the install must finish successfully. Its `postinstall` installs the `build/` and
`remote/` roots separately. Do not start the Gulp build after a failed `remote/.pnpmfile.mjs` hook.
The fork pins `pnpm@12.26.0` at root and in `remote/package.json`; do not upgrade pnpm independently.
To isolate that hook failure, run `./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh` and share its output/log.

For Tauri on macOS, install Xcode Command Line Tools and Rust:

```bash
xcode-select --install
rustup update stable
rustup target add aarch64-apple-darwin
cargo install tauri-cli --locked --version '^2'
```

The versions above are read from the fork's current public `main` files on 2026-12-24. If the fork changes `.nvmrc` or `package.json#packageManager`, follow the checked-out files rather than hard-coding these values.


## Built-in feature policy

The Tauri shell does not disable or hide VS Code's built-in Chat, Agents, Agent Host, Remote Agent Host or MCP features. These remain controlled by the upstream Workbench and the user's normal settings.

The native Rust implementation is split by feature: application composition, native commands, server bundle/profile/runtime supervision, and workspace routing. Command and runtime features have nested modules for external URL/menu operations and process ownership/readiness/lifecycle. See [the modular Rust architecture note](docs/ARCHITECTURE-MODULAR-RUST.md).

## 2. Build browser extensions, then the VS Code Web/REH server

Before compiling the Web/REH runtime, the build script applies the Tauri-only Workbench integration adapters from `tauri-shell/scripts/` and `tauri-shell/workbench/`. This idempotently connects VS Code's browser file dialogs and external URL opener to the Tauri native commands, and registers the MenuRegistry-driven native macOS menubar contribution. The patches are applied before `compile-web`, so the changes are included in the packaged browser Workbench. The validator checks the current fork's patch anchors and exercises both patchers against isolated fixtures.

The Tauri integration workstream focuses on Rust-owned startup/shutdown, managed REH process lifecycle, Tauri IPC and native macOS integrations. Unrelated upstream Workbench, browser-extension, Copilot, Agent Host and Skills/MCP bugs are out of scope; do not modify upstream VS Code sources to chase them.


**Important TypeScript/Web Extension Host build requirement (v0.0.7):** the TypeScript extension manifest declares `browser: ./dist/browser/extension`, but that output is not produced by the `vscode-reh-web-darwin-arm64-min` Gulp target alone. The separate root `compile-web` task discovers every `extensions/**/esbuild.browser.mts`, bundles each browser extension, and runs browser typechecks. Run it before packaging the REH server. The packaging task then collects the existing `dist/browser` files using the extension's `.vscodeignore` rules (which do not exclude `dist`).

The `build-web-runtime-macos-arm64.sh` script automates this exact sequence and verifies the packaged browser entrypoints. v0.0.8 fixes its post-build `SCRIPT_DIR` initialization and adds `stage-existing-server-bundle.sh` for reusing a build that has already completed. The successful completion of the Gulp target is not enough by itself: the packaged launcher and browser bundles must exist. In a local checkout, `build/gulpfile.reh.ts` writes the package one directory above the checkout as `../vscode-reh-web-darwin-arm64/`. The Azure pipeline then renames that directory to `../vscode-server-darwin-arm64-web/`; that rename is not performed by the local Gulp task.

Run this from the repository root:

```bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
```

The script performs:

1. Exact `.nvmrc` and `package.json#packageManager` version checks.
2. `corepack pnpm run compile-web` to build all browser extension bundles and typecheck their browser entrypoints.
3. Verification that `extensions/typescript-language-features/dist/browser/extension.js` and `dist/browser/typescript/tsserver.web.js` exist.
4. `corepack pnpm run gulp vscode-reh-web-darwin-arm64-min` to package the REH distribution after those browser bundles exist.
5. Verification of every packaged extension manifest's `browser` entry.

`build-server-macos-arm64.sh` remains as a backward-compatible alias to the new script.

The local Gulp task writes this package beside the checkout (not inside it):

```text
../vscode-reh-web-darwin-arm64/
└── bin/code-server-oss
```

The launcher name comes from `product.json#serverApplicationName`. The official Azure pipeline performs a subsequent `mv` to `../vscode-server-darwin-arm64-web/`; a local Gulp invocation does not. Verify the local output:

```bash
test -x ../vscode-reh-web-darwin-arm64/bin/code-server-oss
../vscode-reh-web-darwin-arm64/bin/code-server-oss --help
```

The task name, local package directory, and CI archive directory are distinct: Gulp task `vscode-reh-web-darwin-arm64-min` writes `../vscode-reh-web-darwin-arm64`; Azure CI renames it to `../vscode-server-darwin-arm64-web`. If the local package is not found, run:

```bash
./tauri-shell/scripts/inspect-server-output.sh
```

The inspection does not modify the checkout. It lists candidate package directories and any `code-server-oss` launchers it can find. If the launcher is in a different directory, pass that directory to `copy-server-bundle.sh` using `VSCODE_TAURI_SERVER_DIR`.

For a build that has already completed, do not rerun the Gulp pipeline just to stage it. Instead run this no-rebuild sequence from the VS Code repository root:

```bash
./tauri-shell/scripts/inspect-server-output.sh
./tauri-shell/scripts/stage-existing-server-bundle.sh
```

The stage script locates the existing package, verifies browser entries (including TypeScript), runs the launcher `--help` check, and calls the copy script. To verify manually before copying:

```bash
./tauri-shell/scripts/verify-packaged-web-extensions.sh ../vscode-reh-web-darwin-arm64
```

## 3. Copy the server distribution into Tauri resources

From the VS Code repository root:

```bash
./tauri-shell/scripts/copy-server-bundle.sh
```

This copies the complete server distribution (not just the launcher) to:

```text
tauri-shell/src-tauri/resources/vscode-server-web/
```

The resource directory is deliberately kept out of Git except for a small placeholder file; the copy script replaces that placeholder with the real build output. For a distributable app, the package step bundles this resource tree into the `.app` resources.

## 4. Run the Tauri shell

```bash
cd tauri-shell
cargo tauri dev
```

For an explicit server path during development:

```bash
VSCODE_TAURI_SERVER_DIR="/absolute/path/to/vscode-reh-web-darwin-arm64" cargo tauri dev
```

For `cargo tauri dev`, Rust can resolve either the staged resource bundle or the local sibling Gulp output directly. For distributable builds, still stage the full server package into `src-tauri/resources/vscode-server-web/` with the copy script.

The Rust process supervisor will:

1. Create private application-data and per-launch log directories.
2. Generate a random connection token and write it to a permission-restricted token file.
3. Start `bin/code-server-oss` bound only to `127.0.0.1`, using the persisted loopback port in the app-data `server-port` file.
4. Read both stdout and stderr for any supported readiness line: `Web UI available at`, `Server bound to`, or `Extension host agent listening on`.
5. Poll the launcher exit status while waiting, and distinguish early exit, closed streams and startup timeout.
6. Verify that the persisted loopback TCP port is reachable before navigating the WebView to `http://127.0.0.1:<persisted-port>/?tkn=<token>`.
7. On startup failure or app exit request, send SIGTERM to the dedicated process group, poll for shutdown, escalate to SIGKILL if needed, and reap the launcher.

Each run writes fresh `server-stdout.log` and `server-stderr.log` files under `logs/sessions/<session-id>/`. The active session ID is stored in `logs/latest-session.txt`. This avoids mixing stale port announcements from previous runs with the current startup attempt. Use `scripts/diagnose-server-startup.sh` to inspect the latest run.

The first prototype intentionally uses Rust `std::process::Command` to supervise the server package directory. It does **not** register the VS Code server directory as a Tauri `externalBin` sidecar: that feature is designed for a discrete executable, while this server distribution must retain its sibling files and directory layout. The shell plugin remains an option for a future dedicated launcher binary, not a requirement for this folder-based package.

## Developer tools (debug builds)

When running the shell with `cargo tauri dev`, open the macOS Web Inspector using **View → Toggle Developer Tools** or `⌘ Option I` (`Cmd+Option+I`). The menu entry is part of the native Tauri View menu and remains present after the Workbench MenuRegistry menu synchronization. Select the same command again to close the inspector.

The inspector command is intentionally compiled only into debug builds. Do not enable the Tauri `devtools` Cargo feature for public release builds: on macOS the inspector API uses private WebKit functions and is not suitable for Mac App Store distribution. Native Rust startup and IPC diagnostics continue to appear in the terminal where `cargo tauri dev` was launched.

## 5. Application icons (v0.0.29)

The source artwork is `ui/icon.svg`. Tauri's platform bundle assets are generated under `src-tauri/icons/` and remain trackable by Git; the shell's `.gitignore` no longer excludes them.

The main overlay validator runs `prepare-icons.sh`. If any required PNG, ICNS or ICO file is missing, it invokes the Tauri CLI from the correct `tauri-shell` working directory:

```bash
./tauri-shell/scripts/prepare-icons.sh
```

The preparation script runs `cargo tauri icon ui/icon.svg` only when an output is missing, then validates PNG dimensions, 8-bit RGBA encoding, and ICNS/ICO presence. To intentionally regenerate after changing the artwork, run the same Tauri command from the `tauri-shell` directory; this replaces the generated icon assets.

Then build a distributable package with:

```bash
cargo tauri build --target aarch64-apple-darwin
```

The full app packaging step has not been run in this environment. In `cargo tauri dev`, a missing server bundle now produces a visible instruction in the splash screen rather than terminating setup; the actual workbench still requires the copied server package.

## Data locations

The prototype uses Tauri's application-data directory for server data, user data, installed extensions, logs and the connection-token file. This keeps the VS Code shell's profile separate from any existing VS Code installation. The exact path is determined by Tauri from `com.kadirnacar.code-tauri`.

In the Tauri runtime, VS Code extension secrets (including GitHub Authentication sessions) are stored in the macOS Keychain through the shell's scoped native secret-storage commands, rather than in WebView localStorage. macOS development launches use a stable code-signing identity so Keychain ACLs continue to recognize the app after Rust rebuilds. Complete the one-time setup in `docs/KEYCHAIN-ACCESS-SETUP.md`; do not grant all applications access. Normal browser builds keep their existing browser secret-storage behavior.

## Clean uninstall and profile reset (macOS)

To remove an older Tauri installation and start with a fresh app profile:

1. Quit **Code - OSS (Tauri)** normally with `⌘Q`. Do not force-kill generic `node` processes; the app owns and shuts down its server process group.
2. Locate the installed app bundle with:

   ```bash
   mdfind "kMDItemCFBundleIdentifier == 'com.kadirnacar.code-tauri'"
   ```

   Move the returned **Code - OSS (Tauri).app** bundle(s) to Trash in Finder. The app may be in `/Applications` or another location.
3. Back up and remove only this app's macOS profile and preference files:

   ```bash
   BACKUP="$HOME/Desktop/Code-Tauri-reset-backup-$(date +%Y%m%d-%H%M%S)"
   mkdir -p "$BACKUP"

   APP_DATA="$HOME/Library/Application Support/com.kadirnacar.code-tauri"
   if [ -d "$APP_DATA" ]; then
     mkdir -p "$BACKUP/Application Support"
     ditto "$APP_DATA" "$BACKUP/Application Support/com.kadirnacar.code-tauri"
   fi

   for ITEM in \
     "$HOME/Library/Caches/com.kadirnacar.code-tauri" \
     "$HOME/Library/Logs/com.kadirnacar.code-tauri" \
     "$HOME/Library/Saved Application State/com.kadirnacar.code-tauri.savedState" \
     "$HOME/Library/Preferences/com.kadirnacar.code-tauri.plist"
   do
     if [ -e "$ITEM" ]; then
       RELATIVE="${ITEM#"$HOME/Library/"}"
       mkdir -p "$BACKUP/$(dirname "$RELATIVE")"
       ditto "$ITEM" "$BACKUP/$RELATIVE"
     fi
   done

   rm -rf \
     "$APP_DATA" \
     "$HOME/Library/Caches/com.kadirnacar.code-tauri" \
     "$HOME/Library/Logs/com.kadirnacar.code-tauri" \
     "$HOME/Library/Saved Application State/com.kadirnacar.code-tauri.savedState" \
     "$HOME/Library/Preferences/com.kadirnacar.code-tauri.plist"

   echo "Profile backup: $BACKUP"
   ```

This removes the Tauri app's user settings, installed extensions, app server data, persisted Workbench port/origin metadata, caches, logs and saved window state. It does **not** remove the VS Code source repository, files in your project/workspace folders, or another VS Code installation. Keep the Desktop backup until the fresh installation has been checked; remove it yourself later if no longer needed.

## Native macOS menu and workspace opening (v0.0.6)

The Rust shell installs a native macOS menu. Its first submenu is the application menu (About, Services, Hide, Show All, Quit), followed by File, Edit, View and Window. Standard Edit commands and native window actions are explicitly included because installing a custom Tauri menu replaces the default menu.

`File → Open Folder…` opens the native folder picker through `tauri-plugin-dialog`. On selection, the Rust shell navigates the existing Workbench URL to `?folder=<absolute-path>`, preserving the `tkn` authentication parameter. The original v0.0.6 prototype used a `file://` query value; that format was incorrect for the remote Workbench and is superseded by the absolute remote-path contract in v0.0.18. No VS Code source files are patched for this native menu action.

`View → Reload Workbench` reloads the current WebView. The File menu also includes Close Window. At the original v0.0.6 milestone, multi-window management, recent workspaces, full VS Code shortcut chords, dialogs, drag-and-drop and menu-state synchronization were future work. The current multi-instance New Window implementation is documented at the beginning of this README and in `docs/PHASE-2-ACCEPTANCE.md`.

To validate all packaged browser extension entries, including TypeScript:

```bash
./tauri-shell/scripts/verify-packaged-web-extensions.sh ../vscode-reh-web-darwin-arm64
./tauri-shell/scripts/diagnose-typescript-web-extension.sh
```

The TypeScript browser entry is built by the separate `pnpm run compile-web` task. The REH target task does not invoke that task automatically. The diagnostic now compares source and packaged outputs. Only after both the browser entry and `typescript/tsserver.web.js` exist should a remaining activation error be investigated in `Developer: Show Logs...` → `Extension Host (Web)`.

## Current limitations

- Full VS Code keyboard chord forwarding (including `Cmd+K` chords) is not yet implemented.
- The included icon is prototype branding; replace it with final product artwork before public distribution.
- xterm.js/WebGL fallback behavior on WKWebView is not validated yet.
- Full VS Code extension compatibility has not been accepted merely because the REH web build succeeds; validate LSP, debugger, terminal, extension host and authentication separately.
- This is not an Electron replacement of the upstream source. Electron files and existing build paths are preserved.

## Server startup and process supervision (v0.0.9)

The port handshake reads stdout and stderr concurrently. It recognizes all startup messages observed in the server logs, does not reuse old append-only logs, polls the launcher exit state, and checks the resulting loopback port before loading the Workbench. Startup failures stop the process group. App `ExitRequested`, final `Exit`, and managed-state drop all invoke idempotent cleanup.

Run the current-session diagnostics with:

```bash
./tauri-shell/scripts/diagnose-server-startup.sh
```

The code's process-group supervision still requires a real macOS acceptance test: run the app, quit normally with Cmd+Q, then check that the launcher, server-main, file watcher, Extension Host and PTY Host processes from that run are gone. Agent Host is a normal VS Code feature process when requested by the Workbench; it is not suppressed by the Tauri shell.


## Shared REH runtime ownership and multi-window lifecycle

Each Tauri application process owns a native window and an independent window lease. The windows attach to one shared REH process and one stable Workbench origin. The shared runtime owns the single `runtime.lock`, server port, connection token, server-data, user-data, installed extensions and per-session output logs.

A newly opened window joins the running server only after validating the recorded owner process, PID/PGID, session and canonical server executable. Closing a window releases only that process's lease. The REH process remains alive while any lease is active; the final window release triggers shared runtime shutdown. The owner-first and secondary-first shutdown orderings have both passed operator acceptance, including last-window cleanup.

The REH stdout/stderr streams are file-backed so the original Tauri process can exit without closing streams used by a surviving window. Runtime inspection is read-only and does not expose the token value:

```bash
./tauri-shell/scripts/inspect-multi-instance-runtime.sh
./tauri-shell/scripts/diagnose-server-startup.sh
```

Do not use broad `pkill node` commands. See `docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md` and `docs/PHASE-2-ACCEPTANCE.md` for the accepted lifecycle model.

## Runtime ownership hardening (v0.0.12)

Recovery now verifies the recorded launcher PID as well as PGID, canonical executable and per-launch session. If the launcher has exited, only a verified server-main/Agent Host descendant in that same session can identify the orphan. On shutdown failure, the Rust shell retains its `Child` handle and does not mark the runtime stopped; child ownership is cleared only after the process group is terminated and the launcher is waited/reaped. See `docs/SUPERVISOR-HARDENING-V0.0.12.md`.


Overlay v0.0.13 adds the native Workbench dialog and external URL integration. See `docs/TAURI-NATIVE-WORKBENCH-INTEGRATION-V0.0.13.md` and the package-root `apply-overlay.sh` for application and acceptance steps.


## Workbench origin persistence (v0.0.14)

The launcher stores a single loopback port in the app-data `server-port` file and reuses it instead of requesting `--port 0` on every launch. This keeps the Workbench browser origin stable so browser-side preferences such as themes and extension enablement survive restarts. If the stored port is busy, startup fails closed; see `docs/WORKBENCH-ORIGIN-PERSISTENCE-V0.0.14.md`.


## v0.0.15 macOS system integration

See `docs/MACOS-INTEGRATION-V0.0.15.md` for Finder associations, Dock reopen behavior, drag/drop, system notifications, native menu accelerators, and the installed `.app` Launch Services registration step.


The suggested Git commit message for this overlay is included at the package root in `GIT-COMMIT-MESSAGE.txt`.


## v0.0.16 Rust compile compatibility fix

- Match Tauri's non-exhaustive `RunEvent::WindowEvent` using `..` while preserving the `main` window event handling.
- Remove the unused `uuid::Uuid` import; call sites continue to use fully-qualified `uuid::Uuid`.
- Add static regression checks for both conditions.


## v0.0.17 Finder URI correction

The Rust `url` crate does not permit changing a `file://` URL to the non-special `vscode-remote://` scheme with `set_scheme`. Finder file-open routing now constructs the remote URI from the source file URL's encoded path and the Workbench host/port. Tests compare macOS temporary paths after canonicalization so `/var` and `/private/var` do not produce false failures.


## v0.0.18 Finder remote path query correction

Finder folder and workspace routes now use absolute POSIX path query values, not `file://` URIs. The remote Workbench converts these leading-slash values to `vscode-remote://<authority>/...`. This fixes folder opens that otherwise fail in the Explorer and blank windows when opening documents/workspaces through Finder.

## v0.0.19 — Native VS Code menubar and GitHub releases

The Workbench's resolved `MenuRegistry`/`IMenuService` menubar contributions are synchronized with the native macOS menu bar. File, Edit, Selection, View, Go, Run, Terminal and Help actions, nested submenus, menu separators, visibility, enablement, toggle state, localized labels and single-stroke accelerators are mirrored. Menu clicks call the original `MenuItemAction.run()` in the Workbench; contributed extension menu actions are included when registered in the corresponding menubar menus.

The root VS Code fork README is updated with download/update links to https://github.com/kadirnacar/vscode/releases/latest and https://github.com/kadirnacar/vscode/releases. `GITHUB-RELEASE-v0.0.19.md` is the publication draft. The hosted GitHub README and Release are not published automatically by applying this overlay.

This covers the registered native menubar surface in the Web/REH Workbench. Context menus remain in the Workbench UI, and Electron-only APIs/features outside the Web/REH target are not created by this bridge.


## v0.0.20 native menubar acceptance corrections

This corrective overlay imports `NativeMenuModel` into the Rust test module, copies the package commit message explicitly to the checkout root, and adds static regression checks for both. The v0.0.19 GitHub Release draft remains the feature publication draft. See `docs/CHANGELOG-OVERLAY.md` and `README-TAURI-PORT-OVERLAY.md` for operator steps.


## v0.0.21 native menu IPC correction

The TypeScript Workbench bridge sends `actionToken` in camelCase. The Rust native-menu action variant explicitly maps this JSON property to `action_token` (and retains the snake_case alias). Its deserialization regression test verifies tokens in top-level, nested and Preferences menu actions. Run `cargo test` on macOS; the expected suite contains 28 tests.


## Current development work — Phase 5 macOS distribution and Phase 6 Linux/Windows ports (v0.0.137)

The active work includes the separate Phase 5 macOS public-distribution path and Phase 6 Linux/Windows ports, now active in parallel by operator direction. The Rust shell has a shared file-lock layer, native keyring providers, Tauri system opener, separate native menu layouts and a common New Window process launcher. Windows REH supervision is wired through a named Job Object with per-window handles, user-scoped app-data ACLs and direct Node startup from the bundled Windows server package. Target-specific REH build/staging wrappers and Tauri package overlays are present for Linux x64 and Windows x64. macOS-hosted cross-build wrappers now run Linux in an isolated Ubuntu 22.04 linux/amd64 Docker container and Windows through Wine plus cargo-xwin/NSIS; package generation has not yet been run on this checkout. Linux/Windows startup arguments now feed the shared Workbench file/folder opening logic. Phase 7 GitHub Release publication follows later. Phase 4 security/privacy review is cancelled and removed, not deferred. Existing Tauri permission, token, process-ownership, Keychain and user-data boundaries remain technical implementation invariants.

The remote pnpm diagnostic, remote frozen-lockfile install and subsequent root frozen-lockfile install all report PASS. The operator confirms a subsequent latest-checkout REH build/staging PASS; the strict pipeline now rechecks exact source identity and runs all production release gates before `.app`/`.dmg` acceptance. The release pipeline builds, signs, notarizes and verifies both the Apple Silicon `.app` and `.dmg`, then runs clean-machine and data-preservation acceptance. See `ROADMAP.md`, `docs/IMPLEMENTATION-PLAN.md` and `docs/VALIDATION.md`.


## Linux and Windows target build entry points

The target-parameterized Web/REH build remains in `scripts/build-web-runtime.sh`. The macOS Apple Silicon REH build is unchanged. Linux and Windows x64 builds are now launched from macOS with dedicated full-pipeline wrappers:

```bash
# Linux x64: Docker Desktop must be running; output is exported under .build/
./tauri-shell/scripts/build-linux-x64-on-macos.sh

# Windows x64: requires NSIS, LLVM, LLD and cargo-xwin
./tauri-shell/scripts/build-windows-x64-on-macos.sh
```

The Linux wrapper synchronizes the checkout into a persistent Ubuntu 22.04 linux/amd64 Docker workspace. It retains node_modules, REH/Tauri build outputs, pnpm/Cargo downloads, Node headers and Playwright browsers across runs; pnpm dependencies are installed only when the package/lockfile fingerprint changes. Its builder image is reused by Dockerfile hash, and includes libkrb5-dev for the kerberos native dependency. The Windows wrapper builds the target REH package on macOS without Wine: it skips only the upstream non-runtime PE VERSIONINFO rewrite, retains vendor PE resources/signatures, verifies the Windows Node PE headers, and uses LLVM plus the separate Homebrew LLD linker package with cargo-xwin for the MSVC Rust target; it resolves Cargo's install-root bin directory automatically, synchronizes dependencies with the exact pnpm version pinned in package.json, verifies the installed Copilot SDK runtime pin, and invokes REH Gulp tasks directly through Node; NSIS produces the per-user setup executable. Full details and prerequisites are in [docs/CROSS-BUILD-ON-MACOS.md](docs/CROSS-BUILD-ON-MACOS.md).

The lower-level `build-server-linux-x64.sh` and `build-server-windows-x64.sh` scripts remain available inside their appropriate build environments. After a target package is produced, `copy-server-bundle.sh` stages it while preserving REH commit/version identity. Linux uses `src-tauri/tauri.linux.conf.json` (Debian/AppImage); Windows uses `src-tauri/tauri.windows.conf.json` (per-user NSIS).

Windows starts the bundled REH Node runtime directly rather than invoking the packaged `.cmd` shim through a shell. Linux uses the Unix process-group backend; Windows uses a per-profile Job Object whose handles follow the shared window leases. Linux and Windows file/folder startup paths route through the shared Workbench navigation logic; Windows drive-letter paths normalize to `/C:/...`. These wrappers add macOS-hosted build paths only; generated Linux/Windows packages still require runtime use on their corresponding operating systems.
