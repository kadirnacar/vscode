# Phase 5 implementation plan and release acceptance

This document is the detailed execution checklist for the active production-release phase. The only active roadmap sequence is Phase 5 → Phase 6 → Phase 7; Phase 4 security/privacy review is cancelled and removed, not pending or deferred. See `../ROADMAP.md` for authoritative phase sequencing.

## Phase 5 — Production packaging and release

### P5.1 — Resolve the frozen-lockfile pnpm NodeWorker blocker

- [ ] Record `node --version`, Corepack pnpm version, root/remote packageManager fields and the exact checkout commit.
- [x] Run `./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh`; operator reports successful completion.
- [x] Exercise the isolated CommonJS worker, minimal ESM worker and ESM worker importing the real `build/npm/pnpm/nativeBuildEnv.ts` module; the diagnostic script returned success.
- [x] The diagnostic's real remote frozen-lockfile install completed successfully. The earlier Broken pipe failure did not reproduce in that isolated run; no pnpm hook, pinned version or lockfile workaround was applied.
- [x] Record the first root `corepack pnpm install --frozen-lockfile` attempt as **FAIL** in the parallel `postinstall.ts` native-install path (`build` completed; nested `remote/.pnpmfile.mjs` hook failed). The full inner exception was not available.
- [x] Re-run `corepack pnpm install --frozen-lockfile`; operator reports **PASS** with pnpm `12.26.0`, all three project scripts completed, supply-chain lockfile checks passed and lockfile resolution skipped as up to date. The operator did not specify whether sequential mode was enabled; do not infer why the earlier failure did not recur.

**Current state:** isolated remote diagnostic matrix, standalone remote frozen-lockfile install and subsequent root `corepack pnpm install --frozen-lockfile` all report PASS (operator-reported, 2026-12-28). The earlier root `postinstall.ts`/remote hook failure did not recur. The latest root output reports all three project scripts completed and the lockfile was already up to date; the operator did not specify sequential mode and no root cause is inferred. **Next:** build the exact Web/REH runtime and stage it. **Acceptance:** root and remote installs exit zero, lockfiles remain unchanged, and the built/staged REH identity matches the exact source checkout.

### P5.2 — Build and stage the exact Web/REH runtime

- [ ] Run overlay/static validation and the Rust format/unit-test checks.
- [x] Operator ran `./tauri-shell/scripts/build-web-runtime-macos-arm64.sh`; supplied output verifies 20 browser entrypoints and both required TypeScript web assets. The excerpt omits the `compile-web`/Gulp completion summaries and explicit launcher `--help` PASS line; retain the complete log to close those individual assertions.
- [x] Operator ran `./tauri-shell/scripts/copy-server-bundle.sh`; 4,354 files were staged into Tauri resources and source/destination `product.json` identity matched at commit `4c4de530fa87e6f7391c3e7e89d96ed4446bbfaa`, version `1.152.0`. The staged `bin/code-server-oss` launcher is present and executable.
- [ ] Inspect and record the Tauri Workbench patcher changes in `git diff`.
- [x] Operator confirms a second Web/REH build and staging run passed after updating the checkout; exact checkout SHA, new REH commit/version and complete logs were not included.
- [ ] Run `./tauri-shell/scripts/validate-all-macos-no-skip.sh`; it repeats build/staging and asserts the staged and embedded REH commit matches its captured checkout HEAD before producing release bundles.
- [ ] Retain exact repository commit, REH commit/version, Node/pnpm versions and full strict-pipeline logs.

**Acceptance:** the staged REH server is built from the exact checkout commit, complete and identity-matched; no stale sibling package is selected.

### P5.3 — Build the Apple Silicon app and DMG

The production entrypoint is `./tauri-shell/scripts/validate-all-macos-no-skip.sh`. It runs the no-skip source and test gates, rebuilds/restages and checks exact checkout/REH identity, builds both `app,dmg` bundles, relies on Tauri for app signing/notarization, then separately signs/notarizes/staples the DMG and runs final artifact verification. Required preflight: valid `Developer ID Application:` certificate in `APPLE_SIGNING_IDENTITY` plus either the complete Apple API-key tuple or complete Apple ID tuple. See `STRICT-MACOS-VALIDATION.md`.

**Current blocker (operator check, 2026-12-28):** `security find-identity -v -p codesigning` returned one valid `Apple Development` identity and no `Developer ID Application` identity. The production preflight is therefore blocked. The operator must install a Developer ID Application certificate and select it through `APPLE_SIGNING_IDENTITY` before running the full pipeline. The notarization credential tuple has not yet been verified.

- [ ] Confirm the active checkout is macOS Apple Silicon and the staged REH identity matches `git rev-parse HEAD`.
- [x] Check installed signing identities; current result is **BLOCKED** because only an Apple Development identity is present.
- [ ] Create/install a valid Developer ID Application certificate and select it through `APPLE_SIGNING_IDENTITY`.
- [ ] Verify/configure one complete Apple notarization credential set: API key (`APPLE_API_KEY`, `APPLE_API_ISSUER`, readable `APPLE_API_KEY_PATH`) or Apple ID (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`). Prefer API-key authentication where available.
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
