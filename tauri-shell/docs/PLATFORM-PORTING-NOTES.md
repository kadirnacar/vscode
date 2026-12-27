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
| `server/runtime/ownership.rs` | Unix `flock`, `fcntl`, process groups, `kill(2)`, and `ps`; non-Unix runtime lock currently returns Unsupported and active-runtime verification returns false | Keep the Unix implementation for Linux. Add a Windows lock/process-ownership backend with explicit ownership identity and safe crash recovery. |
| `server/runtime/lifecycle.rs` | Unix process-group termination; non-Unix path only calls `Child::kill` on the launcher | Keep process-group shutdown on Linux. Windows needs process-tree supervision with Job Objects; do not use broad process-name kills. |
| `server/file_lock.rs`, `server/instance.rs` | Shared registry and window leases use `File::lock`, `File::try_lock` and `File::unlock`; Rust maps these to the native Unix and Windows file-lock primitives | Keep one lock contract across Linux and Windows; preserve registry and lease formats while layering platform-specific runtime ownership separately. |
| `server/profile.rs` | Unix mode bits; profile migration serialization now uses the shared file-lock module | Retain restrictive Unix permissions on Linux. Apply user-only Windows ACLs on Windows; use the shared native file-lock API for migration serialization. |
| `commands/secret_storage.rs`, `Cargo.toml` | The same `keyring` 3.6.3 account/index implementation is now configured with `apple-native` on macOS, `windows-native` on Windows and `linux-native-sync-persistent` plus `crypto-rust` on Linux | Keep the existing service/account names. macOS uses Keychain Services, Windows uses Credential Manager and Linux uses the session Secret Service; unavailable native stores surface errors and never fall back to plaintext. |
| `commands/external_url.rs` | URL scheme, user-info and active-Workbench-origin validation is common; URL opening now uses Tauri's cross-platform opener plugin | Keep the narrow HTTP/HTTPS/mailto validation and active-origin refusal common; the Tauri opener delegates to the default application on macOS, Linux and Windows. |
| `commands/window.rs` | New Window launches the current executable with a unique instance ID and optional validated payload on macOS, Linux and Windows | Preserve one independent Tauri process/window lease per invocation while each window attaches to the same app-wide REH runtime. This command is now common; Windows job ownership still needs to fit the shared lifetime. |
| `app/lifecycle.rs` | Finder Open and Dock Reopen are macOS-specific; drag/drop and final-exit lease handling are shared | Map supported file-open, reopen, close and exit behavior to Linux desktop and Windows shell events without changing lease ownership. |
| `commands/native_menu.rs` / `app.rs` | Menu composition includes macOS application-menu conventions and is installed unconditionally | Split macOS-specific menu conventions from cross-platform File/Edit/View/Window commands; use native Tauri menus on Linux/Windows. |
| Bundle configuration and scripts | Shared Tauri config carries macOS-oriented file type metadata; helper scripts are macOS-specific | Add Linux/Windows config overlays and target-specific runtime staging/package scripts. Keep common resource identity and app-data contracts consistent. |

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

The Unix process-group implementation is the starting point for Linux, but process inspection and signal behavior should live behind the runtime ownership boundary rather than leaking into common lifecycle code. Linux profile handling uses restrictive owner-only permissions. Secret Service access is mediated by the selected credential backend. Desktop integration uses the Linux desktop opener, Tauri dialog/notification facilities, file associations and the selected AppImage or Debian packaging route.

## Windows implementation shape

Windows process descendants are assigned to a Job Object owned by the shared runtime supervisor. The lifetime of that Job Object must match the shared REH lease model: closing the original window must not kill REH while another Tauri window remains attached. Runtime and instance locks use Windows-native cross-process synchronization and preserve the current registry semantics. Profile directories/files receive user-scoped ACLs. Credentials use Windows Credential Manager. Native shell integration covers URL opening, file associations, dialogs and notifications. Packaging uses the MSVC toolchain and WebView2.

## First code area

Start at the runtime ownership boundary:
- separate the platform-neutral runtime record and state transitions from OS lock/process operations;
- retain the existing Unix backend for Linux and macOS;
- introduce a Windows backend for lock ownership, child-tree tracking, health verification and shutdown;
- then connect profile/instance locks and credential storage to the same platform boundary.

No per-platform acceptance-criteria checklist is maintained for this work.


## Initial shared file-lock implementation

The native code now has `server/file_lock.rs`. It centralizes blocking and non-blocking exclusive locks through Rust's stable `std::fs::File` locking API. The standard library currently maps these calls to `flock` on Unix and `LockFileEx` on Windows. `server/instance.rs` uses the common lock operations for the registry and per-window leases; `server/profile.rs` uses them for profile-migration serialization. The Unix runtime-owner lock now shares the same helper while retaining its Unix-specific process-group recovery path. This removes the previous no-lock behavior for instance leases and profile migration on non-Unix builds; it does not yet make Windows REH startup available because Windows process-tree ownership and runtime recovery are separate work.


## Native credential-store integration

The SecretStorage command keeps the existing service name `com.kadirnacar.code-tauri.vscode-secrets`, index account `__vscode_secret_storage_index_v1__` and `secret:` account prefix. `Cargo.toml` now selects keyring 3.6.3's native provider per target: Apple Keychain on macOS, Windows Credential Manager on Windows, and the synchronous persistent Secret Service provider with `crypto-rust` on Linux. The implementation shares the same index and get/set/delete logic across these providers. Credentials remain local to each operating system's credential store; this does not copy Keychain data between machines or operating systems. If the native provider is unavailable, the command returns the provider error instead of writing a plaintext fallback.

The target-specific dependencies have been added to `Cargo.toml`; `Cargo.lock` still needs to be regenerated by Cargo in a platform development environment before a locked build can be used.


## Cross-platform desktop command integration

The Rust `open_external_url` command now uses Tauri's opener plugin after retaining the common URL validation and local-Workbench-origin guard. The plugin resolves the URL through the operating system's default application on macOS, Linux and Windows. `commands/window.rs` now uses `current_exe()` and a per-window instance UUID on all three desktop targets; it retains the optional validated Workbench payload and reaps the spawned Tauri process from a waiter thread. This makes the commands platform-neutral, while process-tree ownership, app lifecycle events, filesystem permissions and native menu conventions remain platform-specific work.
