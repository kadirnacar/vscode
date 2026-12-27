# New Window, shared Workbench origin and multi-process lifecycle — v0.0.76

## Behavior contract

- Keep the original VS Code `workbench.action.newWindow` Action2 and MenuRegistry command as the source of menu behavior.
- Keep the Tauri-only BrowserHostService adapter narrowly at the host-service transport boundary: the original Workbench command launches another Tauri application process.
- Every Tauri process owns one independent native app window and WKWebView. Each opens an empty workspace, leaving the originating project untouched.
- All Tauri windows share one REH server, loopback port, connection token, server-data, logs, user-data, extension installation directory and Workbench origin.
- Reusing the same Workbench origin preserves browser-side IndexedDB/localStorage state; a different port would make a new WebView appear to have a fresh profile.
- File → Close Folder remains a same-WebView transition to the empty-workspace route. Its Tauri route bypasses the stale initial-workspace early return because `WorkspaceProvider.workspace` is initialized from the original page URL rather than tracking later folder changes.

## Data layout

```text
~/Library/Application Support/com.kadirnacar.code-tauri/
├── runtime.lock                 # one shared REH owner record/flock
├── window.lock                  # primary Tauri application-window lease
├── server-port                  # one persistent Workbench origin
├── connection-token             # stable across REH restarts
├── server-data/                 # shared REH server data
├── logs/                        # shared server sessions
├── user-data/                   # durable VS Code settings/profiles/UI state
├── extensions/                  # installed extension packages
├── .instance-registry.lock      # serializes window lease registration/shutdown checks
└── instances/
    └── <uuid>/window.lock       # independent lease for each secondary app window
```

The primary process keeps the legacy root data layout; its lease is `window.lock` at the app-data root. Secondary processes receive a fresh UUID in `VSCODE_TAURI_INSTANCE_ID`; that UUID selects only the independent `instances/<uuid>/window.lock` lease.

## Startup and attachment

1. Tauri resolves and validates the same packaged/development REH server bundle.
2. It creates a per-process window lease under the app-wide registry lock.
3. It safely reclaims verified inactive per-instance runtimes from the earlier v0.0.74/v0.0.75 layout. A still-live legacy secondary process blocks the new shared-origin startup rather than being terminated.
4. It opens the shared `runtime.lock` without immediate recovery.
5. If a healthy shared port/token endpoint exists, it adopts or attaches to that existing REH server and navigates the new WKWebView to the same origin. Before attaching, the implementation verifies the recorded PID/PGID, session UUID and canonical server executable/server-main path.
6. If no healthy server exists and the process owns the shared runtime lock, it safely recovers any recorded orphan, reuses the persistent port and connection token, then starts one REH process against the shared app-data directories.
7. A process that sees another new-version runtime-lock owner waits for that endpoint rather than starting a second server.

The new window does not get its own REH port. A different port is a different browser origin and would split Workbench storage. The connection token is also persistent so already-open windows can reconnect when the shared REH process is restarted.

## Shutdown and crash recovery

Each native process holds its window lease for its lifetime: the primary uses root `window.lock`, and each secondary uses `instances/<uuid>/window.lock`. The global `.instance-registry.lock` serializes lease creation with the last-window shutdown scan.

- A startup-error cleanup can stop/detach the REH backend without releasing the lease of the still-open native app; only committed application exit releases that lease.
- On application exit, the process releases its own lease before scanning siblings.
- If another live window exists, the closing process detaches its local Child/runtime-lock handles without terminating the shared REH process.
- If no other lease exists, the process retains the registry guard through the complete shared-server stop/recovery decision. This prevents two simultaneous quits from both leaving the shared server behind.
- The last live window stops the owned REH process group, or acquires the shared runtime lock and performs the existing executable/session-verified orphan recovery when the original owner has already exited.
- After a successful stop, the shared root runtime lock is released before the registry guard, allowing a new window to start immediately.
- If registry inspection or shutdown verification fails, fail closed and preserve unverified processes. The next launch can adopt or recover the recorded runtime after checking process identity.
- Do not use broad process-name termination such as `pkill node`.

REH stdout/stderr are attached directly to per-session log files, not pipes owned by the first Tauri application. This lets the shared server continue writing logs after the original owner process exits.

## Upgrade boundary from v0.0.74/v0.0.75

Before the first v0.0.76 run, quit all Tauri processes built from the earlier per-window-REH model. Startup reclaims verified inactive legacy secondary REH groups. If an older secondary process still holds its private runtime lock, or an older primary process holds the shared root lock without a v0.0.76 window lease, startup fails closed and asks the operator to quit the older windows; it will not attach a new window to a backend that an old process might terminate independently.

## Close Folder behavior

`WorkspaceProvider.workspace` is the state parsed from the initial URL. It is not a live mirror of the active workspace after later in-WebView folder changes. An initially empty Workbench can therefore later have a folder open while `this.workspace` remains undefined. Upstream's same-workspace fast path could incorrectly treat Close Folder as a no-op. The Tauri-only patch makes that fast path conditional on the target being non-empty; empty Tauri transitions proceed through the authenticated `ew=true` route in the active WKWebView.

Normal browser targets are unchanged.

## Operator validation

From the VS Code repository root:

```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
cd ../..
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
cd tauri-shell
cargo tauri dev
```

Acceptance matrix:

1. Launch the primary Tauri app, open Folder A, then File → Close Folder. The same window must show the empty Welcome workbench.
2. Open Folder B in the same window without restarting; repeat Close Folder and folder reopen.
3. Open Folder A, use File → New Window, and verify a second native Tauri application process opens an empty workbench while the original remains on Folder A.
4. Verify both processes report the exact same Workbench origin/port and connection-token path; verify the second does not launch a second REH process.
5. Change theme, an editor setting and Workbench layout in one window. Verify the other window sees the same settings/UI persistence; verify installed extensions and Keychain authentication in both.
6. Open different folders in the two windows and confirm navigation is independent while settings/storage are shared.
7. Quit one Tauri application process. The other window and its REH connection must remain usable.
8. Quit the last Tauri application process. Verify the shared REH process group stops and no Extension Host/PTY Host descendants remain.
9. Run New Window more than twice; then test owner-crash recovery with exact instance IDs, root lock record, server PID/PGID, port and logs.

Record the REH package commit/version, Tauri instance UUIDs, shared port/token path, owner PID/PGID, exact command output and runtime results. No Cargo, Web/REH build or macOS runtime PASS is claimed for v0.0.76 until the operator supplies the results.

## Suggested Git commit

```text
fix(tauri): restore Close Folder and shared New Window state semantics

- bypass the stale initial-workspace guard for Tauri Close Folder
- preserve the upstream VS Code New Window command and use a Tauri process bridge
- attach every native app window to one shared REH origin and profile
- coordinate per-window leases and last-window shared-server shutdown
- persist the Workbench connection token and file-back shared REH logs
- add runtime ownership, token, lease and Workbench patcher regression coverage
- update the roadmap, architecture and macOS acceptance procedure
```
