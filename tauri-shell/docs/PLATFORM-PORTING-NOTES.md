# Linux and Windows platform porting notes

This document records the engineering shape of Phase 6. It intentionally describes implementation boundaries and decisions rather than per-step acceptance criteria.

## Operating mode

Linux and Windows porting is active now by operator direction. The remaining macOS Developer ID/notarization/public-distribution work is separate and continues independently. The current macOS implementation remains the behavioral reference; do not rewrite it while bringing up the additional platforms.

Initial architectures:
- Linux: x86_64 GNU/Linux with Tauri/Wry and WebKitGTK.
- Windows: x86_64 MSVC with Tauri/Wry and WebView2.

Each platform needs its own Web/REH/Node runtime package. The existing macOS arm64 package is not portable to either target.

## Existing source boundaries that require platform implementations

| Source area | Current implementation | Porting direction |
|---|---|---|
| `server/runtime/ownership.rs`, `server/runtime/windows_job.rs` | Unix uses `flock`/`fcntl`, process groups and `ps`; Windows now uses a named per-profile Job Object, suspended child assignment, per-window job handles, executable-path verification and kill-on-final-handle-close | Retain process-group verification on Linux. Windows handle lifetime follows independent Tauri window leases; crash recovery verifies the job contains the recorded REH launcher or bundled Node before termination. |
| `server/runtime/lifecycle.rs` | Unix process groups receive TERM then KILL; Windows launcher shutdown still calls `Child::kill`, while the final named Job Object handle applies `KILL_ON_JOB_CLOSE` to the full REH process tree | Use Unix group shutdown on Linux. On Windows, keep each live Tauri window's Job Object handle until its lease exits; the final handle closes after the last live window. |
| `server/file_lock.rs`, `server/instance.rs` | Shared registry and window leases use `File::lock`, `File::try_lock` and `File::unlock`; Rust maps these to `flock` on Unix and `LockFileEx` on Windows | Keep one lock contract across Linux and Windows; preserve registry and lease formats while layering platform-specific runtime ownership separately. |
| `server/profile.rs` | Unix mode bits; profile migration serialization now uses the shared file-lock module | Retain restrictive Unix permissions on Linux. Apply user-only Windows ACLs on Windows; use the shared native file-lock API for migration serialization. |
| `commands/secret_storage.rs`, `Cargo.toml` | The same `keyring` 3.6.3 account/index implementation is now configured with `apple-native` on macOS, `windows-native` on Windows and `linux-native-sync-persistent` plus `crypto-rust` on Linux | Keep the existing service/account names. macOS uses Keychain Services, Windows uses Credential Manager and Linux uses the session Secret Service; unavailable native stores surface errors and never fall back to plaintext. |
| `commands/external_url.rs` | URL scheme, user-info and active-Workbench-origin validation is common; URL opening now uses Tauri's cross-platform opener plugin | Keep the narrow HTTP/HTTPS/mailto validation and active-origin refusal common; the Tauri opener delegates to the default application on macOS, Linux and Windows. |
| `commands/window.rs` | New Window launches the current executable with a unique instance ID and optional validated payload on macOS, Linux and Windows | Preserve one independent Tauri process/window lease per invocation while each window attaches to the same app-wide REH runtime. The Windows job-handle attachment now follows that window's runtime lease. |
| `app/startup.rs`, `app/lifecycle.rs` | Linux/Windows collect existing positional file/folder paths at process startup; macOS continues using Launch Services `RunEvent::Opened`. Drag/drop and final-exit lease handling are shared; Dock Reopen is macOS-specific. | Keep path normalization and Workbench URL creation shared; add native open/reopen handling only where the platform event model needs more than process arguments. |
| `commands/native_menu.rs` / `app.rs` | macOS Application/Services/Hide menu conventions are isolated behind macOS configuration; Linux/Windows use a separate File/Edit/View/Window/Help menu layout and the same dynamic Workbench action-token bridge | Keep macOS system menu conventions separate; retain shared menu action-token mapping and per-platform native menu layout. |
| Bundle configuration and scripts | `tauri.linux.conf.json` selects Debian/AppImage, `tauri.windows.conf.json` selects per-user NSIS; Web/REH build, copy and staging scripts accept macOS ARM64, Linux x64 and Windows x64 targets | Refine target-native build host dependencies, file associations and installer integration without reusing the macOS arm64 REH package. |

## Shared runtime model

The platform ports retain these existing concepts:
- one app-wide stable loopback Workbench origin and random connection token;
- one shared REH runtime across multiple independent Tauri window processes;
- a unique lease per Tauri window process;
- the shared REH stops only after the final live lease is released;
- owner/attached startup paths use the same verified runtime record and server package identity;
- settings, profiles, workspaces, extensions and credential-backed secrets survive ordinary app replacement;
- process recovery is tied to recorded session and executable identity, never a global process-name match.

## Linux implementation shape

The Unix process-group implementation remains the starting point for Linux: `setpgid`, `flock`, `fcntl`, `ps`, TERM/KILL escalation and owner-only directory/file permissions are already used by the macOS path. These stay behind the runtime ownership boundary. The shared file-lock API now covers instance leases and profile-migration serialization. Credentials use keyring's Linux native provider with Secret Service integration and `crypto-rust`. Tauri's opener plugin handles system URL launching, and the shared New Window command starts a separate Tauri process. Linux-specific app-data path behavior and desktop integration still need native-host refinement. Target-specific REH/Node build and staging scripts and Debian/AppImage bundle overlays are already present; native package builds and desktop file-association integration have not yet been exercised on a Linux host.

## Windows implementation shape

The named Job Object implementation in `server/runtime/windows_job.rs` derives its name from the canonical app-data directory and inherits the creating user's default security descriptor. Each attached Tauri window opens its own non-inheritable handle; the job uses `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. The REH Node process is created suspended, assigned to the job, then resumed so descendants join the same process tree. Recovery queries job process IDs and checks image paths against the recorded launcher or bundled Node before taking action. The original owner may detach while other windows retain their handles; the final handle closes after the final window has exited.

Runtime and instance locks use Windows-native cross-process file locking. Credentials use Windows Credential Manager. URL opening, New Window and a separate File/Edit/View/Window/Help menu layout are now shared or platform-configured. Windows user-scoped profile ACLs, startup file/folder argument routing, target-specific REH/Node staging and per-user NSIS configuration are represented in the source. Native Windows compilation, host lifecycle behavior and installer generation have not yet been run. Packaging uses the MSVC toolchain and WebView2.

## Current implementation focus

Shared file locks, native credential stores, URL opening, independent New Window processes, desktop-specific menu layouts, Windows Job Object supervision, Windows user-scoped ACLs, target-specific REH build/staging and Linux/Windows startup path routing are represented in the source. Current development continues with native-host build details, lifecycle behavior and desktop integration refinements. No formal acceptance-criteria checklist is maintained.


## Initial shared file-lock implementation

The native code now has `server/file_lock.rs`. It centralizes blocking and non-blocking exclusive locks through Rust's stable `std::fs::File` locking API. The standard library currently maps these calls to `flock` on Unix and `LockFileEx` on Windows. `server/instance.rs` uses the common lock operations for the registry and per-window leases; `server/profile.rs` uses them for profile-migration serialization. The Unix runtime-owner lock now shares the same helper while retaining its Unix-specific process-group recovery path. This removes the previous no-lock behavior for instance leases and profile migration on Windows. The Windows REH startup path is now wired to the Job Object backend; native Windows compilation and runtime work still remain.


## Native credential-store integration

The SecretStorage command keeps the existing service name `com.kadirnacar.code-tauri.vscode-secrets`, index account `__vscode_secret_storage_index_v1__` and `secret:` account prefix. `Cargo.toml` now selects keyring 3.6.3's native provider per target: Apple Keychain on macOS, Windows Credential Manager on Windows, and the synchronous persistent Secret Service provider with `crypto-rust` on Linux. The implementation shares the same index and get/set/delete logic across these providers. Credentials remain local to each operating system's credential store; this does not copy Keychain data between machines or operating systems. If the native provider is unavailable, the command returns the provider error instead of writing a plaintext fallback.

The target-specific dependencies have been added to `Cargo.toml`; `Cargo.lock` still needs to be regenerated by Cargo in a platform development environment before a locked build can be used.


## Cross-platform desktop command integration

The Rust `open_external_url` command now uses Tauri's opener plugin after retaining the common URL validation and local-Workbench-origin guard. The plugin resolves the URL through the operating system's default application on macOS, Linux and Windows. `commands/window.rs` now uses `current_exe()` and a per-window instance UUID on all three desktop targets; it retains the optional validated Workbench payload and reaps the spawned Tauri process from a waiter thread. This makes the commands platform-neutral. Windows Job Object ownership, user-scoped profile ACLs, and separate Linux/Windows menu layouts are now represented in the code; native lifecycle and platform package behavior continue as platform-specific work.


## Windows runtime ownership implementation

A per-profile named Job Object is created with the current user's default object security descriptor and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. The process launcher is created suspended, assigned to the job before it can launch descendants, then resumed. The runtime owner keeps one job handle; every Tauri window that attaches to the shared Workbench opens a separate query-only job handle. Owner exit releases only its own handle, so the REH process tree remains alive while another Tauri window still holds a lease/handle. The final window releases the last handle and Windows terminates the job's remaining processes. Crash recovery checks the recorded runtime state and verifies that a process in the named job has the expected REH launcher or bundled Node image before terminating the job. The Windows branch uses the Job Object process list rather than scanning/terminating by process name.

Windows app-data directories now apply an ACL restricted to the current user's SID using the system `whoami` and `icacls` utilities. Windows build/staging scripts verify `node.exe --version` without running `server-main.js`, so packaging does not accidentally start a long-lived REH server. Target-aware build and staging entry points cover `darwin-arm64`, `linux-x64` and `win32-x64`; Windows package metadata uses `bin/code-server-oss.cmd`, while the Rust supervisor starts bundled `node.exe` directly with `out/server-main.js`. Linux/Windows configuration overlays select Debian/AppImage and per-user NSIS packages. `Cargo.lock` still requires a Cargo refresh after adding the target-specific credential/Windows API dependencies and Tauri opener plugin; native Linux and Windows builds have not yet been run.


## Linux/Windows startup file and folder opening

On Linux and Windows, `app/startup.rs` collects existing file and directory paths from positional process arguments. Command-line switches are not treated as paths; path collection stops at the first switch so its following values are not mistaken for documents. The paths are converted by the existing `build_open_target_url` helper, preserving `.code-workspace`, folder and multi-file Workbench navigation. Windows drive-letter folder/workspace paths are normalized to `/C:/...`, which Workbench's `WorkspaceProvider` recognizes as a remote absolute path. Startup metadata and file-open entries are merged into one Workbench `payload` parameter. macOS continues to receive file opens through Launch Services `RunEvent::Opened`.


## Linux/Windows native menu compatibility

The non-macOS bootstrap menu uses ordinary menu items for Close Window and Quit, which route through `WebviewWindow::close` and `AppHandle::exit` so normal Tauri lifecycle handling releases the window lease. It intentionally avoids Tauri predefined `undo`/`redo` roles (unsupported on both Windows and Linux) and predefined `minimize`/`maximize`/`close_window` roles that are unsupported on Linux. Cut/Copy/Paste/Select All remain native menu-builder actions; Workbench-synchronized actions replace/update the bootstrap tree after startup. See Tauri's current [`SubmenuBuilder` API](https://docs.rs/tauri/latest/tauri/menu/struct.SubmenuBuilder.html) for the platform availability of predefined roles.
