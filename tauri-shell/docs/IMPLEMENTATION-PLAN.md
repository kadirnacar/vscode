# Phase 5 implementation plan and release acceptance

This document is the detailed execution checklist for the active production-release phase. The only active roadmap sequence is Phase 5 → Phase 6 → Phase 7; Phase 4 security/privacy review is cancelled and removed, not pending or deferred. See `../ROADMAP.md` for authoritative phase sequencing.

## Phase 5 — Production packaging and release

### P5.1 — Resolve the frozen-lockfile pnpm NodeWorker blocker

- [ ] Record `node --version`, Corepack pnpm version, root/remote packageManager fields and the exact checkout commit.
- [x] Run `./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh`; operator reports successful completion.
- [x] Exercise the isolated CommonJS worker, minimal ESM worker and ESM worker importing the real `build/npm/pnpm/nativeBuildEnv.ts` module; the diagnostic script returned success.
- [x] The diagnostic's real remote frozen-lockfile install completed successfully. The earlier Broken pipe failure did not reproduce in that isolated run; no pnpm hook, pinned version or lockfile workaround was applied.
- [x] Attempt the root `corepack pnpm install --frozen-lockfile`; operator result: **FAIL** in `postinstall.ts` while the `build` and `remote` native installs were running in parallel. The `build` install completed; the nested `remote/.pnpmfile.mjs` hook failed with `ERR_PNPM_PNPMFILE_FAIL`. This records the attempt only; it does not satisfy the gate.
- [ ] Retry with `VSCODE_SEQUENTIAL_NATIVE_INSTALLS=1 PNPM_CONFIG_FROZEN_LOCKFILE=true corepack pnpm install --frozen-lockfile`; verify root and nested installs exit zero and committed lockfiles remain unchanged.

**Current state:** isolated remote diagnostic matrix and standalone remote frozen-lockfile install PASS (operator-reported, 2026-12-28). The root frozen-lockfile attempt then **failed** inside `postinstall.ts` during parallel native installs: `build` succeeded and nested `remote` failed in its pnpmfile hook. The full inner exception was not included, so the cause is still unknown. Next: retry root installation sequentially with nested frozen-lockfile propagation. **Acceptance:** root and nested locked installs exit zero without changing lockfiles; the actual root-postinstall worker path is exercised.

### P5.2 — Build and stage the exact Web/REH runtime

- [ ] Run overlay/static validation and the Rust format/unit-test checks.
- [ ] Apply the Tauri Workbench patchers and inspect the tracked diff.
- [ ] Run `pnpm run compile-web` before `pnpm run gulp vscode-reh-web-darwin-arm64-min`.
- [ ] Confirm browser extension entrypoints, including TypeScript `dist/browser/extension.js` and `dist/browser/typescript/tsserver.web.js`, exist in the generated package.
- [ ] Run the REH launcher `--help` smoke test and package verifier.
- [ ] Stage with `scripts/copy-server-bundle.sh`; verify source/staged `product.json` commit and version, launcher, Node runtime, `server-main.js`, `node_modules`, `extensions` and executable bits.
- [ ] Record exact repository commit, REH commit/version, Node/pnpm versions and complete build logs.

**Acceptance:** the staged REH server is built from the exact checkout commit, complete and identity-matched; no stale sibling package is selected.

### P5.3 — Build the Apple Silicon app and DMG

- [ ] Confirm the active checkout is macOS Apple Silicon and the staged REH identity matches `git rev-parse HEAD`.
- [ ] Confirm a valid Developer ID Application certificate is installed and selected through `APPLE_SIGNING_IDENTITY`.
- [ ] Configure one complete Apple notarization credential set: API key (`APPLE_API_KEY`, `APPLE_API_ISSUER`, readable `APPLE_API_KEY_PATH`) or Apple ID (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`). Prefer API-key authentication where available.
- [ ] Run `./tauri-shell/scripts/validate-all-macos-no-skip.sh`.
- [ ] Build for `aarch64-apple-darwin` with both `app` and `dmg` bundles from the same checkout and staged REH package.
- [ ] Verify the `.app` resource layout, bundle ID/version, embedded REH identity and app/Node arm64 architecture.
- [ ] Verify Developer ID authority, team identifier and hardened runtime; strictly verify the app signature.
- [ ] Confirm the Tauri build's app notarization and stapled ticket.
- [ ] Sign the final DMG separately, submit it with `notarytool`, staple and validate the DMG ticket.
- [ ] Run Gatekeeper assessment for app and DMG, `hdiutil verify`, and final artifact verification.
- [ ] Generate SHA-256 checksum files and a JSON release manifest containing source/REH identity, target, signature/notarization state and artifact hashes.

**Acceptance:** both app and DMG pass strict signature verification, app and DMG have independently validated notarization tickets, Gatekeeper accepts both, the DMG verifies, and the manifest/checksums are generated without embedding secrets.

### P5.4 — Clean-machine and data-preservation acceptance

- [ ] Install and launch the app on the development machine and a clean Apple Silicon Mac without the source checkout or sibling REH build output.
- [ ] Verify the app starts solely from `Contents/Resources/resources/vscode-server-web/`.
- [ ] Exercise Finder/Launch Services, native menu/dialog actions, normal editor/terminal workflow, Dock/window behavior and Cmd+Q cleanup.
- [ ] Upgrade from the previous accepted build; verify settings, workspaces, extensions, GitHub session and Keychain-backed secrets remain available.
- [ ] Test downgrade/rollback and uninstall. Record the expected retention/removal of app-owned settings and user data; never delete workspace files or unrelated VS Code profiles.
- [ ] Retain OS version, hardware, artifact SHA-256, source/REH identity, logs and acceptance result.

**Acceptance:** a clean Mac installs and runs without development files; upgrade, rollback and uninstall behavior is documented and does not unexpectedly destroy user data.

### P5.5 — Release notes and maintenance handoff

- [ ] Verify distributed third-party notices and license materials.
- [ ] Document the update and rollback strategy; do not claim an in-app updater unless it exists and is accepted.
- [ ] Prepare release notes and supported platform claims from completed acceptance evidence only.
- [ ] Confirm release manifest, checksum files and final artifact filenames match.

**Phase 5 exit:** P5.1–P5.5 acceptance evidence is complete. A successful compile or a development-machine launch alone is insufficient.

---

## Not active in this plan

- Phases 0–3 are implementation history, not a reopened backlog.
- Phase 4 security/privacy review is **cancelled and removed**. It is not a deferred or release-prerequisite item.
- Linux/Windows porting is Phase 6 work.
- GitHub Release publication is Phase 7 work.
