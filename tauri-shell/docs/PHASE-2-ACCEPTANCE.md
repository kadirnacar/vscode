# Accepted runtime capabilities — historical Phase 2 record

This file preserves completed operator acceptance evidence from the earlier implementation phases. It is not an active checklist and does not reopen Phases 0–3. Production packaging and release acceptance belong to Phase 5 in \`../ROADMAP.md\`.

## User-verified capabilities

- **Native macOS menubar:** operator explicitly confirmed the complete menu interaction tests passed, including the Workbench-driven native menu sections/actions.
- **Stable Keychain signing identity:** after a Rust source relink, the development app was signed with its stable Apple Development identity; subsequent launches reused the signature, strict codesign verification passed for \`com.kadirnacar.code-tauri\`, GitHub authentication remained active and no repeated app Keychain prompt appeared. No broad Keychain ACL was introduced.
- **Shared REH multi-instance lifecycle:** two distinct Tauri application processes hold independent window leases while sharing one REH process, localhost origin/listener, connection-token identity, server-data, user-data and installed extensions.
- **Secondary-first shutdown:** closing the secondary window releases only its lease; the primary window and shared REH remain available.
- **Owner-first shutdown:** the Tauri process that originally started the shared REH can exit while the secondary lease remains active; the same REH PID/PGID/session, listener, origin and token fingerprint remain usable.
- **Last-window shutdown:** after the final lease is released, the REH runtime stops, \`runtime.lock\` becomes available and no owned listener/Tauri/REH process remains.
- **Cross-window Workbench state:** New Window starts with an empty Workbench and does not disturb the source window. Settings, theme, installed extensions and GitHub authentication are usable from both windows; separate folders can be opened and closed independently.
- **Reload Window:** both Command Palette and extension API reload paths restore the current workspace and reconnect to the same REH process/origin; the operator confirmed normal storage flush without a timeout warning.
- **Repeated workspace navigation:** File → Close Folder → empty Workbench → open-folder cycles pass repeatedly in both primary and secondary windows.
- **GitHub authentication and Agent Host:** sign-in, provider activation and Agent Host execution were operator-confirmed; the post-authentication Skills/MCP installation inventory is visible.
- **Web/REH extension smoke tests:** operator-confirmed JavaScript/TypeScript debugging, third-party Node.js VSIX activation and Open VSX discovery/installation. These are evidence for the tested extensions and workflows, not a universal compatibility claim.

## Source validation evidence

The v0.0.109 source baseline at commit \`c0099375b6f5b0013f5184a012f83149b018b8d0\` was operator-validated:

- Overlay static validator: PASS.
- \`cargo fmt --check\`: PASS.
- \`cargo test\`: 55 passed, 0 failed, 0 ignored.

See \`VALIDATION.md\` for the command scope and explicit release limitations.

## Shared runtime architecture

Each Tauri window is a separate native application process with its own window lease. All active windows attach to one verified shared REH runtime and stable Workbench origin. The shared runtime owner and its lock/token/server state remain alive until the final window lease is released. This supersedes the historical single-instance and per-window-REH experiments.

Diagnostic commands:

\`\`\`bash
./tauri-shell/scripts/inspect-multi-instance-runtime.sh
./tauri-shell/scripts/diagnose-server-startup.sh
\`\`\`

Do not use broad \`pkill node\` commands to manage the runtime. See \`MULTI-INSTANCE-RUNTIME-V0.0.76.md\` for detailed lifecycle evidence.

## Scope boundary

This acceptance record does not claim a production \`.app\`/DMG, Developer ID distribution signature, notarization, Gatekeeper assessment, clean-machine installation or data-preserving upgrade/rollback/uninstall PASS. Those are Phase 5 gates.
