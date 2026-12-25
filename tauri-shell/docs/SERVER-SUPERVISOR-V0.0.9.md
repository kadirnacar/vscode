# Server supervisor design — v0.0.9

## Startup event sources

The launcher/server's startup text is read concurrently from stdout and stderr. Both readers write to separate files within the same unique session directory and share a single port sender. This removes the previous assumption that readiness text must be emitted on stdout.

Recognized readiness forms:

- `Web UI available at http://localhost:<port>?...`
- `Server bound to 127.0.0.1:<port> (IPv4)`
- `Extension host agent listening on <port>`

A port is accepted only when it parses as a nonzero `u16`. After a port event, a loopback TCP connect check must succeed before WebView navigation.

## Session-isolated logs

Each launch creates:

```text
logs/sessions/<uuid-simple>/server-stdout.log
logs/sessions/<uuid-simple>/server-stderr.log
```

The session ID is written to `logs/latest-session.txt`. The app-data and session directories are set to mode `0700`; the connection token file is set to `0600` on Unix.

## Startup failure modes

The startup monitor distinguishes:

- launcher exit before readiness (includes `ExitStatus`),
- both stdout and stderr ending before readiness,
- startup timeout,
- reported port not accepting a loopback TCP connection.

Any startup failure calls the managed shutdown path so the server does not remain orphaned after an unsuccessful Workbench launch.

## Process group ownership

On Unix, `pre_exec` calls `setpgid(0, 0)`, making the launcher PID the process-group ID. Shutdown signals the negative PGID:

1. SIGTERM to the complete process group;
2. poll with `kill(-pgid, 0)` for up to three seconds;
3. SIGKILL if the group remains;
4. poll again, then `wait()` the direct launcher child.

Cleanup runs on startup failure, `RunEvent::ExitRequested`, and `RunEvent::Exit`. The process listing must still be inspected after testing; the code's presence is not runtime proof.

## Known boundary

This process-group strategy manages descendants that remain in the process group. A future production-hardening stage should verify that no child deliberately calls `setsid`/`setpgid` to escape the group and consider a dedicated supervisor/launchd integration if needed. Current VS Code server process evidence supplied by the user showed descendants sharing the launcher PGID.


## Operator diagnostics portability (v0.0.10)

`diagnose-server-startup.sh` is invoked using the system Bash selected by `#!/usr/bin/env bash`. macOS commonly provides Bash 3.2, which does not support Bash 4 uppercase parameter expansion (`${name^^}`). Stream labels therefore use a portable `case` statement. `validate-overlay.sh` includes a runtime smoke test with fixture session logs to catch this class of error.
