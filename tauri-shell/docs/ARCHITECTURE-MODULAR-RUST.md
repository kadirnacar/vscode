# Tauri Rust architecture

The native shell uses feature-first, fractal module boundaries. Each top-level feature owns cohesive subdomains and can evolve independently without turning the entry point into a service locator.

```text
src/
├── main.rs
├── app.rs
├── app/
│   ├── lifecycle.rs
│   └── startup.rs
├── commands.rs
├── commands/
│   ├── external_url.rs
│   ├── native_menu.rs
│   └── window.rs
├── server/
│   ├── mod.rs
│   ├── file_lock.rs
│   ├── bundle.rs
│   ├── error.rs
│   ├── instance.rs
│   ├── profile.rs
│   ├── runtime.rs
│   └── runtime/
│       ├── ownership.rs
│       ├── process.rs
│       ├── readiness.rs
│       └── lifecycle.rs
├── workspace.rs
└── tests.rs
```

## Explicit feature boundary map

The canonical source boundaries checked by `validate-overlay.sh` are:

- `app/startup.rs`: shared REH endpoint discovery/adoption, app-wide profile preparation, per-window lease acquisition, owner-versus-attached startup, persistent token/port setup and readiness-driven Workbench navigation.
- `commands.rs` and `commands/`: Tauri command registration and native platform operations; `commands/window.rs` starts an independent Tauri process for New Window.
- `server/error.rs`: typed package/process boundary errors; preserves source errors and records stable operation/resource context while exposing sanitized UI messages.
- `server/file_lock.rs`: cross-platform blocking/non-blocking exclusive file-lock operations using Rust's standard library; the platform maps those operations to its native file-lock mechanism.
- `server/instance.rs`: UUID window identity, per-window leases, registry locking, active-window detection, legacy-runtime migration and startup-payload validation.
- `server/runtime.rs` and `server/runtime/`: one shared REH process lifecycle, TCP readiness, process identity verification, ownership and crash recovery. Process spawn/readiness errors use the typed boundary error contract in `server/error.rs`.
- `workspace.rs`: Finder and drag/drop path conversion into authenticated Workbench navigation.

These source paths are listed explicitly as an operator-facing map as well as in the tree above, so a documentation drift failure identifies the module boundary that needs review.

## Dependency direction

- `main.rs` delegates to `app::run`; it is only the composition root.
- `app.rs` is the thin Tauri builder/composition root. `app::startup::StartupContext` prepares the server package, shared durable profile, per-window lease and shared REH owner/attachment state before navigating the Workbench; its explicit preparation outcome distinguishes owner/attached startup from a handled setup state.
- Each New Window is a separate Tauri process and WKWebView with its own window lease (primary `window.lock` at the app-data root; secondary `instances/<uuid>/window.lock`), but all windows attach to the same app-wide REH process, persistent localhost origin, token, server-data, user-data and extensions directories.
- `app::lifecycle` owns Tauri RunEvent/WindowEvent routing (Finder open, Dock reopen, drag/drop, close-to-hide and registry-aware shared-server cleanup). It releases a window lease only on committed application exit and holds the registry guard through the final REH stop decision.
- `commands` is the native platform boundary. External URL opening and native menu synchronization are separate sub-features.
- `workspace` translates Finder and drag/drop events into Workbench URLs.
- `server::bundle`, `server::profile` and `server::runtime` separate package identity, private profile management and process supervision.
- Runtime ownership/recovery, process state, TCP endpoint readiness and shutdown are separate nested slices with explicit APIs. A new window adopts an existing listener only after PID/PGID, session ID and canonical server executable verification. The REH child writes stdout/stderr to durable per-session files rather than through readers owned by the first Tauri process, allowing that process to exit while the shared server remains alive.

## Production visibility and test-only helper boundaries (v0.0.109)

Production pub(crate) APIs are reserved for operations consumed across the crate's feature boundaries. Helpers used only inside one feature remain private or pub(super), so implementation details do not become general crate APIs.

- server/bundle.rs keeps ServerBundleIdentity and validate_server_bundle_directory within the server module. A small cfg(test) facade in server/mod.rs exposes the validator result to crate-level unit tests without making the bundle identity a production API.
- server/instance.rs keeps the serialized initial-payload parser within server; crate-level tests reach it through a cfg(test) adapter.
- server/runtime/ownership.rs keeps RuntimeRecord, its parser and process-entry matcher within the runtime module. server/runtime.rs provides test-only adapters, including a test representation of RuntimeRecord, for the existing recovery regression tests.
- server/runtime/lifecycle.rs keeps the child-handle shutdown helper and process-group wait operation within the runtime module. The crate-level test facade exposes only the child-handle helper under cfg(test).
- server/runtime/readiness.rs keeps readiness parsers test-only and visible only to their runtime parent; test adapters preserve the existing root-level test call sites.
- server/profile.rs limits the private-file-permission primitive to the server module and its descendants. ServerProcess::current_workbench_url is compiled only for tests because production consumers use the publish/queue/stop operations instead.

These changes narrow compile-time visibility only. They do not change lock ownership, process supervision, shared-origin routing, payload validation, file permissions, or shutdown behavior. The static overlay validator checks these visibility constraints so accidental widening is detected. Its test-only struct matcher permits intervening Rust attributes such as derive after cfg(test), and a positive/negative fixture guards against both false negatives and unguarded production structs.

## Object-oriented boundaries in idiomatic Rust


Rust does not use class inheritance. This design uses encapsulated state and behavior instead. `ServerProcess` owns its child handle, Workbench origin, pending native-open requests and runtime lock. Its methods publish the Workbench URL, queue requests until readiness and stop/reap the owned process. Callers no longer mutate its mutex fields directly. `RuntimeLock` encapsulates advisory-lock acquisition, state transitions and crash recovery. Native menu state similarly keeps its action-token map private.

Traits are reserved for real substitution points, such as a second runtime backend or a test double, rather than empty abstraction layers.

## Upstream Workbench feature parity (v0.0.39)

The Tauri shell does not alter the fork's Workbench entry points or product configuration to hide or suppress built-in Chat, Agents, Agent Host, Remote Agent Host or MCP. Those features remain owned by the normal VS Code Workbench registration graph and the user's settings.

Older Tauri profile code repeatedly wrote `chat.disableAIFeatures: true`. The current shell replaces that behavior with a one-time migration: it writes `false` once in the Tauri-owned profile and creates a marker, after which it no longer manages that setting. This restores profiles previously affected by the opt-out without overriding later user preferences.

Copilot Chat extension packaging and product metadata follow the upstream fork unchanged. No Tauri-only exclusion is applied, and the built-in Workbench Chat, Agents, Agent Host, Remote Agent Host and MCP remain under the normal Workbench behavior.

## Rust build feedback correction (v0.0.38)

The command modules remain feature-owned, but their command handlers are registered from app.rs by fully qualified module path. This preserves the feature boundary while making the Tauri-generated command glue visible to generate_handler!; importing a re-exported function under an alias is not a substitute for the command's module path. The native menu feature depends on the workspace routing API through an explicit crate::workspace::open_paths_or_queue import. Server bundle executable-bit validation imports PermissionsExt only on Unix. ServerProcess::workbench_url_or_queue takes a borrowed path slice and copies it only when the Workbench URL is not ready and the request must be queued.

This correction was prompted by operator compiler output. The code has not yet been recompiled after this change; cargo fmt --check and cargo test remain required.

## Validation

```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri && cargo fmt --check && cargo test
```


## Application lifecycle adapter (v0.0.41)

The Tauri event callback is isolated in `app/lifecycle.rs`. The app composition module registers it with `app.run(lifecycle::handle_event)` and no longer owns platform event matching. The adapter depends inward on the workspace-open and managed-server APIs; it does not own process state or mutate server internals. Finder opens with no file URLs remain no-ops, and non-macOS builds retain the same conditional handling for macOS-only events.

This is a structural extraction only. It intentionally introduces no runtime trait or service container because there is still one concrete Tauri runtime and the existing `ServerProcess`/workspace APIs already provide the required boundaries. Native event behavior still requires operator-side macOS acceptance.


## Production and test API boundaries (v0.0.42)

Test-only server validators, runtime-record parsers and process helper functions are re-exported from `server` only under `cfg(test)`. Native menu DTOs are imported by tests from their owning feature module rather than being re-exported as general command APIs. Internal process-group waiting remains private to the runtime ownership implementation. This keeps production module surfaces limited to APIs consumed by the application composition while retaining the same unit-test coverage.

The v0.0.42 pass also removes stale unused imports from process shutdown, ownership and readiness modules. A clean compiler-warning result remains pending confirmation from the operator's new build.


## Lifecycle inference and test-only runtime exports (v0.0.43)

The macOS Finder-open adapter explicitly collects `Vec<PathBuf>`, avoiding ambiguous `collect()` inference when the empty-path guard is evaluated before passing the collection into the workspace adapter. Runtime test helpers (record parsers, package/runtime test types, readiness parsers and the child-handle shutdown test helper) are re-exported only under `cfg(test)`; production composition sees only the runtime APIs it actually consumes.

## Startup coordinator boundary (v0.0.64)

The Tauri builder in app.rs now delegates its setup hook to app::startup::initialize. The startup module owns an explicit StartupContext with two stages:

1. prepare resolves and validates the REH package, prepares the private profile and persistent loopback port, acquires the per-instance runtime lock, creates per-session log files and a token file, and records the starting session.
2. launch configures and spawns the server, registers its ServerProcess owner, starts stdout/stderr readiness readers and monitors HTTP readiness before navigating the Workbench.

StartupPreparation::Handled represents the two existing non-error paths (missing development package and an already-owned profile). The refactor preserves their existing user-visible behavior and does not move process ownership out of server::runtime. The lifecycle adapter remains independent.

The overlay validator requires the setup delegation, explicit preparation state, split prepare/launch methods and thin app composition root. Run the macOS validator and Rust test suite after pulling; the source refactor is not runtime-accepted merely because it is committed.


## Default Wry startup window type (v0.0.66)

The startup coordinator uses Tauri's default Wry runtime consistently with the existing server APIs. In particular, `StartupContext.window` stores a plain `WebviewWindow`; it must not retain a `WebviewWindow<R>` type parameter after `StartupContext` itself is made non-generic. The overlay validator checks this invariant and also rejects unresolved generic `AppHandle<R>` and `<R: Runtime>` references in `app/startup.rs`.
