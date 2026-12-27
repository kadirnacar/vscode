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
| `server/instance.rs` | File-backed registry guarded by Unix `flock` | Preserve registry data format and lease semantics; supply a cross-process Windows lock implementation with abandoned-owner behavior. |
| `server/profile.rs` | Unix mode bits and `flock` for private files/directories and migration serialization | Retain restrictive Unix permissions on Linux. Apply user-only Windows ACLs and native locking on Windows. |
| `commands/secret_storage.rs`, `Cargo.toml` | SecretStorage is implemented only on macOS; `keyring` is currently a macOS-only dependency with `apple-native` | Use Linux Secret Service and Windows Credential Manager backends. Keep the existing service/account names and fail explicitly when secure storage is unavailable; no plaintext fallback. |
| `commands/external_url.rs` | Validated URLs launch only through macOS `/usr/bin/open` | Keep URL validation common; use the native desktop opener on Linux and Windows shell URL activation on Windows. |
| `commands/window.rs` | New Window launches another application process only on macOS | Enable equivalent independent Tauri process creation on Linux and Windows while retaining one shared REH runtime and one lease per window process. |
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
