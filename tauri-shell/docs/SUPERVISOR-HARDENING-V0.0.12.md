# Server supervisor hardening — v0.0.12

## Review findings

The v0.0.11 review exposed two concrete issues before controlled crash-recovery acceptance:

1. `RuntimeRecord.pid` was parsed and validated but not read by production recovery matching. The process-table matcher discarded the PID column and accepted any process in the recorded PGID whose command contained the session UUID and one recognized server path. This caused a dead-code warning and made the recorded launcher identity weaker than the persisted metadata intended.
2. `stop_server` called `child_guard.take()` before attempting process-group termination. If termination timed out or otherwise failed, the `Child` handle was dropped while the runtime record remained running. A later call with an empty `Option<Child>` returned `true`, which could incorrectly allow `Drop` to mark the record stopped.

## v0.0.12 changes

### Process identity

- Parse PID and PGID from each `ps -ww` row.
- For `state=running`, require the recorded PID/PGID identity when matching the launcher row; the launcher row must include the canonical `code-server-oss` path and session UUID.
- If the launcher has exited, permit recovery only through `server-main.js` or Agent Host descendants in the same recorded PGID, from the same server installation and session.
- For `state=starting`, where PID/PGID have not yet been persisted, locate the launcher or known server descendants using the exact server installation path and unique session UUID.
- Reject a reused leader PID whose command line does not match the recorded server launcher.

### Child ownership on shutdown

- The `Child` remains in `ServerProcess` while termination is attempted.
- A failed process-group termination returns `false` without clearing the child slot.
- A failed launcher wait/reap also leaves ownership metadata intact.
- The child slot is cleared only after process-group termination and launcher wait/reap succeed.
- `ServerProcess::drop` therefore cannot convert a previous failed stop into success merely because an earlier function consumed the `Child`.

## Regression tests added

- Exact running launcher PID/PGID/session match.
- Verified `server-main.js` descendant recovery after launcher exit.
- Reused leader PID with unrelated command rejection.
- `starting` record recovery using session-scoped launcher identity.
- Simulated shutdown failure retains the `Child` handle.
- Successful shutdown clears the handle only after the wait/reap path.

## Operator validation

Run on macOS from the VS Code checkout root:

```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo test
cd ..
cargo tauri dev
```

After Cargo tests, rerun the three normal lifecycle cycles before performing a controlled crash test. Crash testing must use a disposable workspace and must terminate only the Tauri parent process, not the recorded server PGID. On the next launch, confirm the supervisor logs the verified orphan session, terminates the old group, and starts one new server.

## Validation scope

This package was source-reviewed and statically validated in the packaging environment. It was not compiled with Cargo here. Native compilation, the expanded Rust test suite, warning-free build, and crash-recovery behavior require verification on the user's macOS machine.
