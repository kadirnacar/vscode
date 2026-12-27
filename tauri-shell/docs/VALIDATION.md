# Validation and operator evidence

This file distinguishes verified source checks from build, signing, notarization and runtime acceptance. A PASS is never inferred from a later phase or from a successful compile alone.

## v0.0.109 source validation — 2026-12-28

The operator confirmed the following results against remote commit \`c0099375b6f5b0013f5184a012f83149b018b8d0\` on \`feat/tauri-shell-clean-start\`:

- \`bash ./tauri-shell/scripts/validate-overlay.sh\`: **PASS** — full static overlay validation, including the attribute-tolerant Rust test-facade visibility checks.
- \`cargo fmt --check\`: **PASS**.
- \`cargo test\`: **55 passed, 0 failed, 0 ignored**.

These results validate the v0.0.109 source/static and Rust unit-test baseline only. They do not establish that the full Web/REH build, production app/DMG build, Developer ID distribution signing, notarization, Gatekeeper assessment, clean-machine install or upgrade/rollback/uninstall acceptance has passed.

Last separately reported staged REH identity: commit \`8dd63f6ccfeace3ad4f52d8003ead52878ac5c23\`, version \`1.152.0\`. Treat it as a reported staging snapshot, not proof that it matches a future Phase 5 source commit.

## Current Phase 5 blocker

The remote workspace install has reported:

\`ERR_PNPM_PNPMFILE_FAIL\` / \`Broken pipe (os error 32)\`.

The direct \`.pnpmfile.mjs\` hook smoke test does not create pnpm's NodeWorker and therefore does not identify the failing boundary. The diagnostic matrix in:

\`\`\`bash
./tauri-shell/scripts/diagnose-remote-pnpm-hook.sh
\`\`\`

exercises a minimal CommonJS pnpmfile, a minimal ESM pnpmfile and an ESM worker importing the real \`nativeBuildEnv.ts\` module, followed by the real remote install. The isolated probe outcomes and log paths must be recorded before changing the hook or pinned tooling. Do not bypass the hook or alter lockfiles to conceal the failure.

## Phase 5 production acceptance — not yet claimed

The following are implementation gates, not recorded PASS results:

- Frozen-lockfile root and remote installs.
- \`compile-web\`, Web/REH package generation and exact source/REH identity.
- Apple Silicon \`.app\` and \`.dmg\` build.
- Developer ID Application signing and hardened runtime.
- Separate app and DMG notarization/stapling validation.
- Strict codesign and Gatekeeper assessment for both artifacts.
- \`hdiutil verify\`, release manifest and SHA-256 checksums.
- Clean-machine installation without a checkout/sibling REH package.
- Upgrade, downgrade/rollback, uninstall and user-data preservation.

Run the complete strict pipeline on the operator's Apple Silicon Mac:

\`\`\`bash
./tauri-shell/scripts/validate-all-macos-no-skip.sh
\`\`\`

The pipeline intentionally fails early when Developer ID signing identity or a complete Apple notarization credential set is absent. Credentials must never be committed or printed.

## Evidence policy

Each new result must include the exact source commit, overlay version, staged REH commit/version, command, exit status and relevant log/artifact path. Runtime acceptance must identify the machine and OS version. Redact tokens, passwords, API-key values and other secrets from all pasted output.
