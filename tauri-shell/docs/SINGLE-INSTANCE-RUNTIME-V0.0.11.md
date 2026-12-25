# Single-instance runtime ownership and crash recovery — v0.0.12

## Goals

- Prevent two Code - OSS (Tauri) instances from sharing one `user-data`, `server-data`, `extensions`, token and log profile simultaneously.
- Let the OS release the exclusive lock automatically if the app crashes or is terminated.
- Persist enough ownership metadata to identify the previous server process group on the next launch.
- Recover an orphan only after verifying that the process group still belongs to the recorded VS Code server installation/session.
- Fail closed when an old group exists but cannot be verified; do not start another server against potentially shared state.

## Lock implementation

The macOS/Unix implementation uses `flock(LOCK_EX | LOCK_NB)` on:

`~/Library/Application Support/com.kadirnacar.code-tauri/runtime.lock`

The lock descriptor is explicitly marked `FD_CLOEXEC`, so the code-server shell and Node descendants do not inherit it. The lock file itself remains on disk; the kernel lock, not file existence, represents ownership. The file is permission-restricted to `0600`, and its parent app-data directory is `0700`.

A second application instance receives `WouldBlock` before the connection token or shared user-data paths are changed, and exits rather than starting another server.

## Runtime record

Before spawning the launcher, `runtime.lock` contains a `starting` record with PID/PGID zero plus the unique session UUID and canonical server executable. Immediately after `spawn`, it is upgraded to:

```text
state=running
pid=<launcher pid>
pgid=<process group id>
session=<per-launch UUID>
server_executable=<canonical code-server-oss path>
```

On confirmed clean shutdown, it is rewritten with `state=stopped` and zero PID/PGID. A crash/SIGKILL skips Rust destructors, so the last `starting` or `running` record remains while the kernel releases the advisory lock.

## Crash recovery

After acquiring the OS lock, the next instance reads the previous record. It never signals a PID or PGID merely because a number appears in the lock file.

The recovery check:

1. For a `running` record, requires positive PID/PGID greater than 1 and `PID == PGID` (the launcher creates its own group with `setpgid`). For a `starting` record, it locates a process using the recorded server executable/server-main path and session UUID; this covers a crash between `spawn` and the parent writing the PID/PGID.
2. Checks whether the candidate process group still exists.
3. Inspects the process table using `ps -ww`.
4. For a `running` record, checks the recorded launcher PID and PGID against the process table and requires that exact leader row to be the recorded `code-server-oss` executable with the same session UUID. If the launcher has already exited but server descendants remain, it accepts only the exact `server-main.js` or Agent Host path in the same PGID with the same session UUID. For `starting`, it locates the launcher/server descendants by exact installation path and session UUID because PID/PGID have not yet been written.
5. Sends SIGTERM to the verified group, polls for exit, and escalates to SIGKILL only after the grace period.
6. Refuses to start a new server if the group exists but cannot be verified or cannot be stopped.

This avoids killing an unrelated process if an old PID/PGID has been reused. A legacy orphan created before v0.0.11 has no ownership record; it must be inspected and cleaned manually once before relying on automatic recovery.

## Normal shutdown

`RunEvent::ExitRequested`, `RunEvent::Exit`, and `ServerProcess::drop` use the same group-termination helper. The runtime record is marked stopped only after the process group is confirmed gone. If termination cannot be confirmed, the `running` record is retained for a future recovery attempt.

## Unit tests added

- Parses a valid running ownership record.
- Accepts a clean stopped record and rejects low-PID and PID/PGID-mismatch running records.
- Confirms a second independent lock acquisition fails with `WouldBlock`.
- Confirms the lock becomes acquirable after the first lock owner drops.
- Confirms malformed lock metadata is preserved and causes a fail-closed startup error.
- Confirms recovery matches the recorded launcher PID/PGID and session, permits a verified server descendant after launcher exit, and rejects an unrelated command with a reused PID.
- Confirms a simulated process-group shutdown failure retains the `Child` handle rather than making a later Drop appear successful.

## Operator validation

From the repository root:

```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo test
cd ..
cargo tauri dev
```

With one app running, attempt to start a second `cargo tauri dev` process. The second instance must exit and must not spawn another `code-server-oss`.

Quit the first app with Cmd+Q. Confirm no PID in its recorded PGID remains. Start the app again. Repeat startup/shutdown three times and confirm only one process group exists per live app instance.

Crash recovery is a separate test: after confirming the current lock metadata and PGID, terminate only the Tauri parent with SIGKILL (not the server group), then launch again. The new app must verify and stop the previous group before starting a new one. Do this only with a disposable test workspace and after recording the process IDs. Do not use broad `pkill node` commands.

## Known limits

- This implementation targets Unix/macOS, the current supported development target. Non-Unix builds return `Unsupported` for the crash-safe lock.
- Process-group supervision cannot control descendants that deliberately call `setsid` or `setpgid` to leave the group. The current VS Code server process evidence showed descendants staying in the launcher PGID.
- A process group that remains but cannot be matched to the recorded executable/session causes a safe startup refusal; operator inspection is required rather than speculative termination.

## Suggested Git commit

```text
fix(tauri): enforce single-instance server runtime ownership

- acquire a crash-released advisory lock for the app-data profile
- reject concurrent instances before mutating shared user data
- persist startup and running session ownership metadata
- recover orphaned server groups after verifying executable and session identity
- fail closed when an existing process group cannot be verified or stopped
- confirm process-group shutdown before marking the runtime stopped
- add lock and ownership-record unit tests
```
