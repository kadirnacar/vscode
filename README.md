# Code - OSS — Tauri Port

**This README describes the Tauri port on branch `feat/tauri-multi-instance-new-window`.** It is not the README for Microsoft's official Visual Studio Code distribution and it does not replace the upstream Code - OSS project documentation preserved below.

| Project information | Value |
|---|---|
| Repository | [kadirnacar/vscode](https://github.com/kadirnacar/vscode) |
| Development branch | [`feat/tauri-multi-instance-new-window`](https://github.com/kadirnacar/vscode/tree/feat/tauri-multi-instance-new-window) |
| Overlay revision | `0.0.74` |
| Native shell | Tauri v2 + Rust |
| Workbench runtime | VS Code Web / Remote Extension Host (REH) |
| Current development target | macOS Apple Silicon (`aarch64-apple-darwin`) |
| Application identifier | `com.kadirnacar.code-tauri` |
| Project roadmap | [`tauri-shell/ROADMAP.md`](tauri-shell/ROADMAP.md) |
| Shell architecture and setup | [`tauri-shell/README.md`](tauri-shell/README.md) |

## Project status and production downloads

<sub>Development branch — not yet a production-supported, signed release.</sub>

- **Production downloads:** no production-ready Tauri installer is declared available by this revision. The [GitHub Releases page](https://github.com/kadirnacar/vscode/releases) is the canonical location for future, verified downloads. A source checkout, a `cargo tauri dev` build, an unsigned local `.app`, or an Actions artifact must not be treated as a production release.
- **Current implementation target:** macOS on Apple Silicon. The branch has a Tauri shell, a local Web/REH server package pipeline, Rust process supervision and macOS native integration. Full release build, code signing, notarization, clean-machine installation and upgrade acceptance remain outstanding.
- **Future installer formats:** macOS `.dmg`/application bundle; Windows NSIS `.exe` and possibly `.msi`; Linux `.AppImage`, `.deb` and/or `.rpm`. These are candidate distribution formats, not existing download files. Each will be published only after its platform-specific roadmap gates pass.
- **Support policy:** Tauri v2 framework support for an operating system does not mean this VS Code port supports it. Windows and Linux are future porting targets and are not currently advertised as supported.

## What this project is

This branch builds a native desktop shell around the existing VS Code web Workbench. It deliberately avoids converting the upstream repository into another long-lived Electron-shell fork:

1. **Tauri/Rust application shell** — owns the native window, menus, OS integration, application lifecycle, local server startup, secure IPC commands and process supervision.
2. **VS Code Web Workbench in the system WebView** — provides the editor, panels, browser-side extension experience and UI.
3. **Local Node.js REH server** — serves the Workbench over a loopback address and hosts the Remote Extension Host, PTY Host, file access, language/debug services and server-side extension runtime.

Tauri-specific Workbench changes live in `tauri-shell/scripts/` and `tauri-shell/workbench/`. Idempotent patchers apply them before the Tauri Web/REH build. The normal VS Code/Electron source, root `product.json` and `build/gulpfile.reh.ts` are kept outside this Tauri overlay policy; ordinary upstream build behavior is intended to remain unchanged.

## Implemented capabilities

The current source includes the following Tauri-side capabilities. “Implemented” describes source presence; operator runtime acceptance remains a separate status.

- **Native macOS integration:** MenuRegistry-driven native menu bridge, native file/folder/workspace/save dialogs, Finder open events, file associations, Dock reopen behavior, drag-and-drop, native notifications and validated external URL dispatch.
- **Workspace navigation:** folder/workspace/empty-workspace routing preserves the local Workbench connection token. The v0.0.59 Close Folder correction directs the empty-workspace transition into the current WKWebView instead of attempting to open a second browser window; operator retest is pending.
- **Managed local server:** loopback-only Workbench origin, connection token, stable port, isolated Tauri application-data directory, readiness diagnostics, per-session logs, single-instance ownership, crash recovery and managed shutdown.
- **Extension and account behavior:** the normal upstream Chat, Agents, Agent Host, Remote Agent Host, MCP and Copilot Chat packaging behavior is preserved. The operator has confirmed that Skills, MCP servers and installation receipts appear after authentication; persistence after a full application restart remains a separate acceptance item.
- **Credential storage:** the Tauri Workbench secret-storage adapter is implemented against the macOS Keychain through narrow Rust commands. It avoids putting extension secret values in WebView `localStorage` or plaintext app-data files. Full restart persistence and the actual macOS Keychain authorization prompt still require operator verification.

See the [master roadmap](tauri-shell/ROADMAP.md) for the authoritative status and evidence requirements.

## Tauri advantages and trade-offs

### Why use Tauri for this port

- **Native system WebView:** the shell uses the OS web renderer rather than shipping Electron's separate Chromium runtime. On macOS this is WKWebView; a future Windows port would use WebView2 and a Linux port WebKitGTK.
- **Rust-owned native services:** process lifecycle, file routing, native commands and application state can be implemented in a strongly typed native layer.
- **Narrow IPC permissions:** Tauri commands and capabilities make the native surface explicit. The current app grants only the commands and origins needed by the Workbench instead of enabling the broad default shell/filesystem permission set.
- **Reuse of the web Workbench:** the editor UI and browser-compatible extension bundles can be reused without reimplementing the VS Code interface.

### Costs and limitations

- **System WebView differences:** WKWebView, WebView2 and WebKitGTK do not have identical versions or behavior. Rendering, workers, browser APIs, codecs, file dialogs and GPU paths need per-OS verification.
- **Extension compatibility boundary:** this application hosts the Web/REH product, not the complete upstream Electron desktop host. Extensions that require Electron-only desktop APIs may behave differently or remain unsupported.
- **Two build products:** browser extension bundles and the Web/REH server must be built and staged separately from the Rust/Tauri executable. A Rust-only rebuild does not compile changed Workbench TypeScript.
- **Platform engineering is still required:** menus, credentials, process ownership, file associations, URL opening, notifications, packaging and signing are OS-specific. Tauri's cross-platform framework does not remove those responsibilities.
- **No measured size/performance claim:** avoiding a separately bundled Chromium runtime can reduce duplicated runtime components, but this application still ships the VS Code Workbench, Node.js and the REH server/extension payload. End-to-end package size and performance must be measured against a defined Electron baseline before making numeric claims.

## Platform compatibility matrix

| Platform | Project status | Source-level assessment |
|---|---|---|
| macOS Apple Silicon | **Active development target** | The REH build, staged Node runtime, Rust shell and release-bundle checks are specifically configured for `aarch64-apple-darwin`. Production signing/notarization and several runtime acceptance steps remain pending. |
| macOS Intel | Not supported yet | Requires a separate x64 REH/Node package, Rust target, architecture verification and native acceptance. |
| Linux x86_64 | Planned — first additional platform candidate | Unix process locking and process groups provide a useful starting point. The WebKitGTK 4.1 dependency, Linux REH build, Secret Service backend, URL opener, release verifier and desktop integration are not implemented. |
| Windows x86_64 | Planned — larger native port | The current non-Unix runtime lock returns `Unsupported`; full process-tree supervision needs Windows Job Objects. WebView2/MSVC, Windows Credential Manager, paths/ACLs, URL opening and Windows packaging need implementation. |
| Linux/Windows ARM64 | Not scheduled | Start with x86_64 platform acceptance; add ARM64 only after the corresponding platform pipeline and support matrix are stable. |

The recommended expansion order is **macOS release hardening → Linux x86_64 → Windows x86_64/MSVC → additional architectures**. The roadmap contains the detailed source blockers and acceptance gates.

## Build and compile (current macOS Apple Silicon target)

### Prerequisites

- macOS with Xcode Command Line Tools: `xcode-select --install`.
- Rust stable toolchain. The Tauri crate currently declares Rust `1.94` as its minimum.
- Node.js version pinned by the repository's `.nvmrc` (currently `24.23.0`) and pnpm version pinned in the root `package.json` (currently `12.26.0`). Always re-read these files in the checked-out commit before building.
- Tauri CLI v2: `cargo install tauri-cli --locked --version '^2'`.
- The repository's full build dependencies and a successful frozen-lockfile install.

### Build the Web/REH server

Run from the VS Code repository root:

```bash
nvm install
nvm use
corepack enable
corepack pnpm install --frozen-lockfile

./tauri-shell/scripts/validate-overlay.sh
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
```

The Web/REH script runs the Tauri-only Workbench patchers, executes `compile-web` to build browser extensions and browser typechecks, and packages `vscode-reh-web-darwin-arm64-min`. The copy script stages the matching server package under `tauri-shell/src-tauri/resources/vscode-server-web/` and checks its product identity and browser entrypoints.

### Compile and run the Rust/Tauri app

```bash
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
cd ..

cargo tauri dev
```

The Rust/Tauri build is separate from the Web/REH build. Rebuild the Web/REH package whenever a Workbench patch or browser extension changes; rebuild the Tauri app when Rust, permissions or Tauri configuration changes. For a fresh checkout without a staged server, the tracked resource placeholder allows debug Rust tests to start; after staging, the real REH package replaces that placeholder.

### Create and verify a local production-mode macOS bundle

```bash
cd tauri-shell
cargo tauri build --target aarch64-apple-darwin
cd ..

./tauri-shell/scripts/verify-release-bundle.sh \
  "tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app"
```

The release build requires a complete staged server package and checks its commit/version identity, executable files, server entrypoint, architecture and browser-extension assets. The verifier is an integrity check; it does **not** sign or notarize the app and does not replace a clean-machine installation test. Do not call the resulting local bundle a production release until the Phase 5 acceptance gates are complete.

### Windows and Linux build instructions

There are no supported Windows or Linux build scripts for this branch yet. Do not substitute a macOS REH package or run the macOS build helper on another OS.

The future Linux developer environment must provide Rust, Node/pnpm and Tauri's WebKitGTK 4.1 development dependencies. For Debian/Ubuntu, Tauri's current prerequisite list includes `libwebkit2gtk-4.1-dev`, `build-essential`, `curl`, `wget`, `file`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev` and `librsvg2-dev`.

The future Windows developer environment must provide the MSVC Rust toolchain, Visual Studio C++ Build Tools with **Desktop development with C++**, and the Microsoft Edge WebView2 runtime. The port also needs a Windows REH build, Job Object process supervisor and Windows credential backend before it can be tested as an app.

See the official [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) and the [Windows/Linux roadmap](tauri-shell/ROADMAP.md#phase-6--windows-and-linux-feasibility-porting-and-platform-acceptance) before preparing those environments.

## Security and user data

- The Workbench server binds to loopback and uses a connection token.
- Tauri data is stored in the application's own profile, separate from a normal VS Code installation.
- Native IPC permissions are scoped to the main window and local Workbench origin; no broad shell or filesystem permission is granted by default.
- On macOS, extension secrets are intended to use Keychain storage. Windows Credential Manager and Linux Secret Service integrations are roadmap work, not current functionality.
- Preserve the Tauri application-data directory when upgrading. Do not delete profile/workspace content as a generic troubleshooting step.

## Project roadmap and contribution workflow

The [Tauri master roadmap](tauri-shell/ROADMAP.md) is authoritative for implementation ordering, blockers, test evidence and release status. Before changing code:

1. Select the relevant roadmap phase/item and inspect the current source and its owning Rust/Workbench module.
2. Keep Tauri-only behavior inside `tauri-shell/` or behind an explicit Tauri build-time adapter. Preserve ordinary upstream VS Code behavior.
3. Add or update regression checks with the implementation.
4. Update the roadmap, validation evidence and overlay changelog in the same change.
5. Distinguish static validation, TypeScript/REH compilation, Rust tests, runtime acceptance and release artifact inspection. A successful compile alone does not mark a feature complete.

Useful project files:

- `tauri-shell/ROADMAP.md` — authoritative phases and acceptance.
- `tauri-shell/docs/ARCHITECTURE-MODULAR-RUST.md` — Rust module ownership.
- `tauri-shell/docs/VALIDATION.md` — operator evidence and pending checks.
- `tauri-shell/docs/RELEASE-BUNDLE-INTEGRITY.md` — packaged server identity and release verification.
- `tauri-shell/docs/SECURITY-NOTES.md` — native permissions, secrets and local-server boundaries.

## License and upstream notice

The upstream Code - OSS source tree is MIT licensed as described by `LICENSE.txt`. This Tauri port is a fork/overlay around that source and includes additional Rust/Tauri dependencies and bundled components with their own license and notice requirements. Review the applicable license and third-party notices before redistributing a production binary. This project is not an official Microsoft Visual Studio Code distribution.

---

## Upstream Code - OSS project information

### Visual Studio Code - Open Source ("Code - OSS")
[![Feature Requests](https://img.shields.io/github/issues/microsoft/vscode/feature-request.svg)](https://github.com/microsoft/vscode/issues?q=is%3Aopen+is%3Aissue+label%3Afeature-request+sort%3Areactions-%2B1-desc)
[![Bugs](https://img.shields.io/github/issues/microsoft/vscode/bug.svg)](https://github.com/microsoft/vscode/issues?utf8=✓&q=is%3Aissue+is%3Aopen+label%3Abug)

### The Repository

This repository ("`Code - OSS`") is where we (Microsoft) develop the [Visual Studio Code](https://code.visualstudio.com) product together with the community. Not only do we work on code and issues here, but we also publish our [roadmap](https://github.com/microsoft/vscode/wiki/Roadmap), [monthly iteration plans](https://github.com/microsoft/vscode/wiki/Iteration-Plans), and our [endgame plans](https://github.com/microsoft/vscode/wiki/Running-the-Endgame). This source code is available to everyone under the standard [MIT license](https://github.com/microsoft/vscode/blob/main/LICENSE.txt).

### Visual Studio Code

<p align="center">
  <img alt="VS Code in action" src="https://github.com/user-attachments/assets/56af271c-949d-454c-a3ea-16188c063414">
</p>

[Visual Studio Code](https://code.visualstudio.com) is a distribution of the `Code - OSS` repository with Microsoft-specific customizations released under a traditional [Microsoft product license](https://code.visualstudio.com/License/).

[Visual Studio Code](https://code.visualstudio.com) combines the simplicity of a code editor with what developers need for their core edit-build-debug cycle. It provides comprehensive code editing, navigation, and understanding support along with lightweight debugging, a rich extensibility model, and lightweight integration with existing tools.

Visual Studio Code is updated monthly with new features and bug fixes. You can download it for Windows, macOS, and Linux on the [Visual Studio Code website](https://code.visualstudio.com/Download). To get the latest releases every day, install the [Insiders build](https://code.visualstudio.com/insiders).

### Contributing

There are many ways in which you can participate in this project, for example:

* [Submit bugs and feature requests](https://github.com/microsoft/vscode/issues), and help us verify them as they are checked in
* Review [source code changes](https://github.com/microsoft/vscode/pulls)
* Review the [documentation](https://github.com/microsoft/vscode-docs) and make pull requests for anything from typos to new content.

If you are interested in fixing issues and contributing directly to the codebase, please see the document [How to Contribute](https://github.com/microsoft/vscode/wiki/How-to-Contribute), which covers the following:

* [How to build and run from source](https://github.com/microsoft/vscode/wiki/How-to-Contribute)
* [The development workflow, including debugging and running tests](https://github.com/microsoft/vscode/wiki/How-to-Contribute#debugging)
* [Coding guidelines](https://github.com/microsoft/vscode/wiki/Coding-Guidelines)
* [Submitting pull requests](https://github.com/microsoft/vscode/wiki/How-to-Contribute#pull-requests)
* [Finding an issue to work on](https://github.com/microsoft/vscode/wiki/How-to-Contribute#where-to-contribute)
* [Contributing to translations](https://aka.ms/vscodeloc)

### Feedback

* Ask a question on [Stack Overflow](https://stackoverflow.com/questions/tagged/vscode)
* [Request a new feature](CONTRIBUTING.md)
* Upvote [popular feature requests](https://github.com/microsoft/vscode/issues?q=is%3Aopen+is%3Aissue+label%3Afeature-request+sort%3Areactions-%2B1-desc)
* [File an issue](https://github.com/microsoft/vscode/issues)
* Connect with the extension author community on [GitHub Discussions](https://github.com/microsoft/vscode-discussions/discussions) or [Slack](https://aka.ms/vscode-dev-community)
* Follow [@code](https://x.com/code) and let us know what you think!

See our [wiki](https://github.com/microsoft/vscode/wiki/Feedback-Channels) for a description of each of these channels and information on some other available community-driven channels.

### Related Projects

Many of the core components and extensions to VS Code live in their own repositories on GitHub. For example, the [node debug adapter](https://github.com/microsoft/vscode-node-debug) and the [mono debug adapter](https://github.com/microsoft/vscode-mono-debug) repositories are separate from each other. For a complete list, please visit the [Related Projects](https://github.com/microsoft/vscode/wiki/Related-Projects) page on our [wiki](https://github.com/microsoft/vscode/wiki).

### Bundled Extensions

VS Code includes a set of built-in extensions located in the [extensions](extensions) folder, including grammars and snippets for many languages. Extensions that provide rich language support (inline suggestions, Go to Definition) for a language have the suffix `language-features`. For example, the `json` extension provides coloring for `JSON` and the `json-language-features` extension provides rich language support for `JSON`.

### Development Container

This repository includes a Visual Studio Code Dev Containers / GitHub Codespaces development container.

* For [Dev Containers](https://aka.ms/vscode-remote/download/containers), use the **Dev Containers: Clone Repository in Container Volume...** command, which creates a Docker volume for better disk I/O on macOS and Windows.
  * If you already have VS Code and Docker installed, you can also click [here](https://vscode.dev/redirect?url=vscode://ms-vscode-remote.remote-containers/cloneInVolume?url=https://github.com/microsoft/vscode) to get started. This will cause VS Code to automatically install the Dev Containers extension if needed, clone the source code into a container volume, and spin up a dev container for use.

* For Codespaces, install the [GitHub Codespaces](https://marketplace.visualstudio.com/items?itemName=GitHub.codespaces) extension in VS Code, and use the **Codespaces: Create New Codespace** command.

Docker / the Codespace should have at least **4 cores and 6 GB of RAM (8 GB recommended)** to run a full build. See the [development container README](.devcontainer/README.md) for more information.

### Code of Conduct

This project has adopted the [Microsoft Open Source Code of Conduct](https://opensource.microsoft.com/codeofconduct/). For more information, see the [Code of Conduct FAQ](https://opensource.microsoft.com/codeofconduct/faq/) or contact [opencode@microsoft.com](mailto:opencode@microsoft.com) with any additional questions or comments.

### License

Copyright (c) Microsoft Corporation. All rights reserved.

Licensed under the [MIT](LICENSE.txt) license.
