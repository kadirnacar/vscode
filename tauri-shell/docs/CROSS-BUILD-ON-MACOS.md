# macOS-hosted Linux and Windows builds

This project keeps the native macOS build unchanged and provides two macOS-hosted cross-build entry points.

## Linux x64

The full Linux build runs in an Ubuntu 22.04 linux/amd64 Docker container. This keeps the REH build, Node runtime, WebKitGTK development libraries, Rust build and Tauri bundling on Linux rather than trying to link Linux binaries on macOS.

Install and start Docker Desktop. From the VS Code repository root run:

```bash
./tauri-shell/scripts/build-linux-x64-on-macos.sh
```

The wrapper checks the Dockerfile SHA-256 label and skips the image build entirely when the existing image matches. The first updated image adds libkrb5-dev, which provides gssapi/gssapi.h required by the kerberos@2.1.1 native install. It synchronizes the checkout into a persistent Docker volume mounted at /work; rsync refreshes source files while preserving node_modules, the REH Gulp output and the Tauri target directory. The pnpm dependency fingerprint covers package manifests, lockfiles, workspace files, pnpm hooks, Node and pnpm versions. pnpm install runs only when that fingerprint changes or a required dependency directory is missing. The host checkout's node_modules and macOS build products are not reused or modified.

Artifacts are exported to:

```text
.build/tauri-cross/linux-x64/bundle/deb/
.build/tauri-cross/linux-x64/bundle/appimage/
.build/tauri-cross/linux-x64/build-info.txt
```

The image pins Node 24.23.0 and pnpm 12.26.0, uses Ubuntu 22.04 as the glibc/WebKitGTK baseline, and installs the current stable Rust toolchain plus Tauri CLI. The persistent Docker volumes retain the complete /work workspace, Cargo registry/git downloads, pnpm content-addressed store and /root/.cache (including node-gyp headers and Playwright browsers). The Docker image itself is rebuilt only when its Dockerfile hash changes; Docker reuses unchanged image layers. On Apple Silicon, linux/amd64 runs under Docker's x86_64 emulation and can be substantially slower than a native Linux x64 build.

## Windows x64

The Windows build runs on the macOS host without Wine. The upstream REH Gulp pipeline normally uses the Windows-only rcedit utility to update descriptive VERSIONINFO fields and strips Authenticode signatures before that metadata rewrite. Those fields are not used at runtime. For this macOS cross-build only, a Tauri patcher makes that optional metadata task skippable; the original vendor PE resources and signatures are retained. Native Windows builds keep the original upstream metadata rewrite enabled.

Install the macOS cross-build tools:

```bash
brew install nsis llvm lld
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
```

The wrapper also prepends Cargo's configured install-root `bin` directory (or the default `$HOME/.cargo/bin`) to `PATH` before checking `cargo-xwin`, so no separate shell-profile PATH configuration is needed. It respects `CARGO_INSTALL_ROOT` and `CARGO_HOME` overrides. Before compiling browser extensions or packaging REH, it runs `corepack pnpm@<packageManager-version> install --frozen-lockfile` to synchronize root and remote workspace links with the exact repository pin. It then checks the installed `@microsoft/copilot-sdk` `copilotCliVersion` against `copilotRuntimeVersion`; a stale or mismatched SDK fails with a targeted diagnostic before Gulp starts. The root postinstall clears inherited `npm_config_arch` overrides for its separate `build` dependency install and lets pnpm select the host Node architecture; the build pnpmfile does not try to overwrite pnpm's architecture environment through `extraEnv`. Before spawning either nested install root, it also prepends the directory of its active Node executable to PATH so pnpm's NodeWorker resolves the same Node runtime rather than a project-local `node` shim. This keeps native build tools host-runnable while the REH/Tauri output targets Windows.

Homebrew separates LLVM and LLD: LLVM provides the resource compiler/Clang tools used by the build, while the separate LLD formula provides `lld-link`. The wrapper resolves both formula prefixes explicitly and adds their `bin` directories to PATH. NSIS, LLVM, LLD and cargo-xwin provide the required macOS-hosted Windows MSVC cross-build tools. Rosetta, Wine and osslsigncode are not required. Confirm that the macOS Tauri CLI is available and that the VS Code root checkout has its Node 24.23.0 / pnpm 12.26.0 dependencies installed. The REH wrapper invokes the repository's Gulp CLI directly through Node, matching the `gulp` package script and avoiding a nested Corepack/pnpm version-selection conflict during builds. Dependency installation remains governed by the root `packageManager` pin and the workspace's `pmOnFail: download` setting. Then run:

```bash
./tauri-shell/scripts/build-windows-x64-on-macos.sh
```

The wrapper builds the Windows x64 REH package, verifies the foreign Node executable's PE32+/x86-64 headers without launching it, stages the Windows bundle, and cross-compiles the Tauri application for the MSVC target with cargo-xwin. NSIS creates the per-user setup executable at:

```text
tauri-shell/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/
```

The resulting installer is unsigned. This path does not provide Authenticode signing, Windows runtime testing or a Windows-native build. Tauri documents macOS/Linux-to-Windows NSIS cross-compilation as possible but less tested than a native Windows build; use this route because macOS-hosted generation is the requested workflow, not as a claim of native Windows equivalence.

## Target-specific bundle validation

The Rust build script checks the staged filenames for each target: macOS/Linux use bin/code-server-oss and node; Windows uses bin/code-server-oss.cmd and node.exe. Release builds validate the embedded Node architecture from its native Mach-O, ELF or PE header. Windows PE and Linux ELF validation does not attempt to execute foreign binaries on the macOS host.

Both wrappers include the checkout commit in the produced product.json/build metadata. A dirty tracked worktree is included in the build copy, but the recorded source commit remains HEAD; inspect local changes before treating the result as a release artifact. The Windows cross-build caches the downloaded Windows SDK under $HOME/Library/Caches/code-tauri-xwin.


The first run after the Kerberos header correction may need to finish the previously failed pnpm installation and download caches that were lost with the earlier disposable container. Once the new persistent workspace/cache volumes have been populated, later runs with unchanged dependency fingerprints skip pnpm install and reuse the Docker image and downloaded assets. Do not remove the named volumes with Docker volume-prune commands if you want to retain those caches.
