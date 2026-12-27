# New Window, shared Workbench origin and multi-process lifecycle — v0.0.76

## Behavior contract

- Keep the original VS Code `workbench.action.newWindow` Action2 and MenuRegistry command as the source of menu behavior.
- Keep the Tauri-only BrowserHostService adapter narrowly at the host-service transport boundary: the original Workbench command launches another Tauri application process.
- Every Tauri process owns one independent native app window and WKWebView. Each opens an empty workspace, leaving the originating project untouched.
- All Tauri windows share one REH server, loopback port, connection token, server-data, logs, user-data, extension installation directory and Workbench origin.
- Reusing the same Workbench origin preserves browser-side IndexedDB/localStorage state; a different port would make a new WebView appear to have a fresh profile.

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

Workspace empty-route behavior is specified separately in [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md).

Workspace empty-route behavior is specified separately in [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md).

## Operator validation

From the VS Code repository root, run the standard static validator, Rust format/tests, Web/REH build and staging commands.

Before the interactive lifecycle sequence, run the read-only snapshot tool:

```bash
./tauri-shell/scripts/inspect-multi-instance-runtime.sh
```

Capture a snapshot with both windows open, after quitting one application process, and after quitting the final process. Expected states:

- Both windows open: primary and secondary `window.lock` leases are `ACTIVE`; exactly one shared `runtime.lock` owner is `HELD`; both windows use the same `shared_origin`, port and token-file fingerprint; one REH process group/listener is present.
- After the REH-owner process quits while a sibling remains: the owner's lease and runtime lock are released, the sibling lease remains `ACTIVE`, and the same REH process group/listener remains usable.
- After the last process quits: no window lease is `ACTIVE`, the shared REH process group is gone, and no listener remains on the persisted port.

The tool only probes kernel locks and reads metadata/process tables. It never signals processes, changes lock files or prints the connection-token value. The fingerprint is a SHA-256 hash of the shared token file and may be compared across snapshots.

**Important macOS behavior:** clicking the red close button hides the native window but intentionally keeps the application process and lease alive. To test process exit and lease release, use **Code - OSS → Quit** or **Cmd+Q**, not the red close button.

Acceptance matrix:

1. Open a project in the primary instance, then use File → New Window. A second native Tauri process/window must appear while the original remains on its project.
2. Confirm both processes use the exact same Workbench origin/port and connection-token path and the second process does not start a second REH server.
3. Change a user setting and install an extension in one window; verify shared settings and extensions in the other window.
4. Confirm GitHub authentication resolves through the existing Keychain integration in each window.
5. Quit the secondary process. The primary window and shared REH connection must remain usable; repeat in the opposite direction.
6. Quit the last Tauri process and verify the shared REH process group stops and all descendants are reaped.
7. Run New Window repeatedly, then perform controlled owner-crash recovery and verify instance IDs, root lock record, server PID/PGID, port and logs.

Record the REH package commit/version, Tauri instance UUIDs, shared port/token path, owner PID/PGID and exact command/test results. The operator-supplied runtime lifecycle evidence is recorded below; it does not imply Cargo, Web/REH build, cross-window data-sharing or workspace-navigation acceptance.

## Operator-verified shared-runtime lifecycle — 2026-12-27

The operator ran `./tauri-shell/scripts/inspect-multi-instance-runtime.sh` at each transition. The script reported read-only completion and did not signal processes or modify files/locks.

**Run A — secondary exits before primary:**

- Both windows held active leases (`primary` and secondary UUID `42d94814a0a94fe88aee891ac6b2facc`). Distinct Tauri app processes `66621` and `66807` were visible.
- Exactly one shared REH owner was recorded (PID/PGID `57247`); one `server-main` listener (PID `57253`) served `http://127.0.0.1:59211/`.
- After the secondary lease became `FREE`, primary remained `ACTIVE` and the same REH owner/listener/origin/token identity remained.
- After the final primary exited, all leases were `FREE`, REH was `stopped`, `runtime.lock` was `FREE`, and the listener/processes were gone.

**Run B — REH owner/primary exits before secondary:**

- Both leases were initially `ACTIVE` (secondary UUID `90cb6831d3644d1caff7ed352275e07f`). Primary Tauri PID `68919` owned the REH launcher PID/PGID `68977`; secondary Tauri PID `69959` was a distinct process.
- Shared origin was `http://127.0.0.1:59211/`, with one listener PID `68983`. The token-file SHA-256 fingerprint was `b0180fd699c3b01ccac8a44e4b195c6c366885e0e8ac99056c7a08d11892ee06`.
- After primary/owner exit, primary lease became `FREE`, secondary remained `ACTIVE`, and the same REH PID/PGID/session `0dfbcffd6fce4654a7af9bcb2b9b1466`, listener, port, origin and token fingerprint remained. `runtime.lock` was `FREE` after owner detachment; the surviving secondary retained the shared server.
- A subsequent secondary-only snapshot confirmed the REH server and listener remained alive.
- After the final secondary exited, all leases were `FREE`, REH was `stopped`, PID/PGID were `0`, `runtime.lock` was `FREE`, and no listener or Tauri/REH process remained.

**Accepted lifecycle scope:** two processes/leases share one REH server/origin/token; secondary-first and owner-first exits both preserve the shared server for the surviving window; the last window stops the shared server cleanly.

**Not covered by these process snapshots alone:** new-window empty-workspace presentation, cross-window settings/theme/extensions/authentication visibility and independent folder workflows. These were subsequently tested and operator-confirmed FULL PASS below. Cargo checks and exact Web/REH package identity remain separate traceability items.


## Operator-verified cross-window Workbench acceptance — 2026-12-27

The operator confirms that all remaining §2.19 cross-window functional acceptance tests passed:

- New Window visibly starts with an empty Workbench while the originating project remains open and unchanged.
- Settings and theme state are available and usable in both windows.
- Installed extensions are visible and usable in both windows.
- GitHub authentication is active and usable in both windows through the shared profile/Keychain-backed session.
- Different folders can be opened and closed independently; closing one window does not disturb the other window's workspace or shared REH connection.
- Repeated empty-workspace/open-folder navigation in primary and secondary windows is separately accepted under §2.20.

**Result:** §2.19 cross-window functional acceptance is USER-VERIFIED FULL PASS. The report did not include the exact staged Web/REH package commit/version, so no package-specific identity is asserted.

## Suggested Git commit

```text
feat(tauri): retain shared-origin New Window process lifecycle

- keep New Window as a separate Tauri application process
- share one REH server, origin, user data and extension installation
- coordinate window leases and last-window shutdown
- validate process identity and orphan recovery
- update the shared-origin runtime acceptance procedure
```
