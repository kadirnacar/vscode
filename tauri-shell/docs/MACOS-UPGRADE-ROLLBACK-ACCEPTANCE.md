# macOS upgrade, rollback and uninstall acceptance — local Ad-Hoc build

## Scope and decisions

The operator explicitly skipped installation on a separate clean Apple Silicon Mac for the current local Ad-Hoc package (2026-12-28). This is a waived test for this local build, **not a PASS**. Continue with lifecycle acceptance on the existing development Mac.

The current `.app` and `.dmg` are locally Ad-Hoc signed. They are not Developer ID signed or notarized. This runbook tests replacement of the app bundle and preservation of this app's user state; it does not establish Gatekeeper/public-distribution acceptance.

## Durable app data and Keychain ownership

Application Support root:

```text
~/Library/Application Support/com.kadirnacar.code-tauri/
├── user-data/          # VS Code settings, profiles, global/workspace state
├── extensions/         # installed extensions
├── server-data/        # REH server data
├── logs/               # REH session logs
├── connection-token    # persistent Workbench connection token
├── server-port         # stable localhost Workbench port
├── runtime.lock        # shared REH ownership record/lock
├── window.lock         # primary app window lease
└── instances/          # secondary window leases
```

Extension secrets are stored separately in macOS Keychain under service `com.kadirnacar.code-tauri.vscode-secrets`; the index account is `__vscode_secret_storage_index_v1__`. Do not delete these Keychain items during upgrade, rollback or an app-only uninstall. Do not export or print secret values.

## Safety rules

- Quit every Code - OSS (Tauri) window with **Cmd+Q** before copying/replacing an app bundle. The red close button only hides the window.
- Never run `reset-macos-first-run.sh --execute` during upgrade or rollback. That script is a destructive first-run reset: it removes app data and app-specific Keychain items as well as installed app bundles.
- The default `reset-macos-first-run.sh` mode is a read-only dry run. It is used below only to discover the installed app bundle path and confirm that no managed runtime is still active.
- Keep the backup directory private (`0700`). It contains the connection token and user profile data.
- Preserve the login Keychain. If the app asks for access to an existing extension secret, approve only the Code - OSS (Tauri) requester; never choose an allow-all-applications option.

## Step 1 — read-only preflight and backup

From the repository root, quit the app and run:

```bash
bash ./tauri-shell/scripts/reset-macos-first-run.sh
```

Do **not** pass `--execute`. The dry-run output lists the app-owned data paths, the exact installed app bundle path(s), and the number of indexed secrets in the dedicated Keychain service. It also refuses to proceed while the app/managed REH or runtime locks are active.

Create a private backup of the durable profile:

```bash
BACKUP_ROOT="$HOME/Code-Tauri-lifecycle-backup-$(date +%Y%m%d-%H%M%S)"
APP_DATA="$HOME/Library/Application Support/com.kadirnacar.code-tauri"
mkdir -m 700 -p "$BACKUP_ROOT"
chmod 700 "$BACKUP_ROOT"
if [ -d "$APP_DATA" ]; then
  ditto "$APP_DATA" "$BACKUP_ROOT/Application-Support"
fi
printf 'Backup: %s\n' "$BACKUP_ROOT"
```

The initial pre-install dry run on 2026-12-28 found **no installed app bundle** in the standard user/system Applications locations and **no app-specific Keychain secret index** under the dedicated service. The operator then installed the current Ad-Hoc artifact as a same-Mac baseline, preserving both Application Support and an app-bundle backup. A subsequent dry run discovers `~/Applications/Code - OSS (Tauri).app` and `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app`. The first is the intended installation; the second is the private archived backup, not a second active installation. The latest dry run reports **2 app-specific indexed Keychain entries plus the index item**. This is a non-empty SecretStorage baseline; no secret values were inspected or shared. It does not, by itself, prove that authentication survives app removal or that the app can read the entries after reinstall.

The baseline app-bundle copy is now present at the intended path, but a genuine upgrade/rollback comparison still requires a distinguishable later app build. Do not copy the current app to `Previous-Code-Tauri.app` and call it an old version. Keep the original build output and private backup untouched until lifecycle acceptance is complete.

Optionally record non-secret profile counts before upgrade:

```bash
for name in user-data extensions server-data; do
  path="$APP_DATA/$name"
  if [ -d "$path" ]; then
    printf '%s: ' "$name"
    find "$path" -type f | wc -l
  else
    printf '%s: absent\n' "$name"
  fi
done
```

Do not print the contents of `connection-token`, settings databases, or Keychain items into chat.

## Step 1b — same-Mac baseline installation — bundle presence PASS

The operator completed the first installation on the existing development Mac, **not an upgrade**. A subsequent read-only dry run confirms the bundle at `~/Applications/Code - OSS (Tauri).app` and also lists the archived `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app` copy. Treat only the first as the active per-user installation; the second is a backup discovered by the helper. The latest dry run now reports **2 indexed Keychain entries plus the index item** under the dedicated service. This establishes that the secret store has a non-empty baseline; it does not establish post-removal continuity until the entries survive app-only uninstall/reinstall and the reinstalled app can use them. Keep the app launch/profile-continuity UI checks distinct from bundle-presence evidence.

From the repository root, with all app processes quit:

```bash
REPO_ROOT="$PWD"
APP_SOURCE="$REPO_ROOT/tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app"
APP_DEST="$HOME/Applications/Code - OSS (Tauri).app"
APP_DATA="$HOME/Library/Application Support/com.kadirnacar.code-tauri"
BACKUP_ROOT="$HOME/Code-Tauri-lifecycle-backup-$(date +%Y%m%d-%H%M%S)"

test -d "$APP_SOURCE" || { echo "[FAIL] Built app not found: $APP_SOURCE"; exit 1; }
test -d "$APP_DATA" || { echo "[FAIL] App data directory not found: $APP_DATA"; exit 1; }
mkdir -m 700 -p "$BACKUP_ROOT" "$HOME/Applications"
chmod 700 "$BACKUP_ROOT"
ditto "$APP_DATA" "$BACKUP_ROOT/Application-Support"
ditto "$APP_SOURCE" "$BACKUP_ROOT/AdHoc-Baseline.app"
ditto "$APP_SOURCE" "$APP_DEST"
codesign --verify --deep --strict --verbose=2 "$APP_DEST"
printf 'Backup: %s\nInstalled baseline: %s\n' "$BACKUP_ROOT" "$APP_DEST"
```

This preserves a backup of the current profile and current app bundle before any later build. Launch the installed baseline:

```bash
open "$HOME/Applications/Code - OSS (Tauri).app"
```

Verify the existing settings, theme, workspace/recent projects, installed extensions and REH startup. Check GitHub sign-in and the relevant secret-backed feature in the app. The latest dry run already reports 2 indexed Keychain entries plus the index item; do not print or export secret values. Record the exact in-app authentication result separately. Keychain continuity remains pending until app-only uninstall/reinstall proves the index and entries remain and the reinstalled app can use them.

Keep `$BACKUP_ROOT` and the original `target/.../Code - OSS (Tauri).app` untouched. Do not call this first installation an upgrade. A genuine upgrade/rollback run begins only after there is a distinguishable prior app binary and a subsequent build to replace it.

 ## Step 2 — upgrade the installed app bundle

Use the newly verified bundle:

```text
tauri-shell/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/Code - OSS (Tauri).app
```

Replace the exact installed bundle path found by the dry run with this new bundle. First preserve the old bundle in the private backup. Copy the new app with `ditto` so resource forks and extended attributes are retained. Do not touch `~/Library/Application Support/com.kadirnacar.code-tauri/` or the app-specific Keychain service.

Open the upgraded app and verify:

1. Existing user settings and theme are retained.
2. Existing workspaces/recent projects and workspace state remain available.
3. Previously installed extensions remain installed and activate.
4. GitHub authentication is still active; the app can read its existing Keychain-backed extension secrets.
5. The REH starts from the embedded app resource and the existing shared profile is reused.

Compare the profile directory/file counts with the pre-upgrade record. A count match is a supporting signal, not a substitute for opening the settings/workspace/extensions and verifying authentication in the UI.

## Step 3 — rollback

Quit all app windows with Cmd+Q. Restore the previous `.app` bundle from `$BACKUP_ROOT/Previous-Code-Tauri.app` to the same installed location using `ditto`. Keep the current Application Support directory and Keychain entries untouched for the first rollback launch.

Launch the previous app and verify that it can open the existing profile, workspace and extensions. If the older build cannot read state modified by the newer build, quit the app and preserve the current profile separately before restoring the pre-upgrade `Application-Support` snapshot. Do not overwrite the only copy of the current profile.

Record separately whether rollback of the app binary succeeded and whether profile rollback was required. A data restore is not equivalent to a successful in-place downgrade.

## Step 4 — app-only uninstall and reinstall — bundle/inventory PASS; UI secret access pending

**Operator evidence (2026-12-28):** The operator created a fresh profile snapshot at `~/Code-Tauri-app-only-20261228-020910` using `ditto` from Application Support. The pre-removal read-only dry run discovered the installed baseline and backup bundles and reported **2 indexed app-specific Keychain entries plus the index item**. The operator removed only `~/Applications/Code - OSS (Tauri).app`; the command verified that the exact bundle path no longer existed. No Application Support path or Keychain item was targeted by the removal command.

The operator restored the preserved `~/Code-Tauri-lifecycle-backup-20261228-020321/AdHoc-Baseline.app` with `ditto`. Strict signature verification passed: the app is valid on disk and satisfies its Designated Requirement. The subsequent read-only dry run again discovered `~/Applications/Code - OSS (Tauri).app` and reported **2 indexed entries plus the index item**. No destructive reset was run and no secret values were inspected or shared.

**Accepted separately:** (a) app-bundle removal, (b) reinstall of the archived baseline, (c) strict signature verification, and (d) unchanged Keychain inventory count across uninstall/reinstall. The equal count is inventory evidence, not proof of exact item identity or successful decryption/use.

**Still pending:** the operator launched the reinstalled app, but has not yet reported whether existing settings/theme, workspaces/recent projects, extensions and REH work, whether GitHub remains signed in, or whether a secret-backed feature successfully reads its existing secret. Verify those items in the UI and report outcomes without exposing secret values.

A full data purge is a separate destructive operation and is **not** part of this app-only uninstall test. The reset helper's `--execute` mode deletes app data, app-specific Keychain secrets, caches and app bundles; use it only after a separate explicit decision and a verified backup.

## Evidence to report

- Dry-run output's installed app bundle path and Keychain indexed-entry count (do not include secret values).
- Backup directory path and whether the previous app bundle existed.
- Upgrade result for settings, workspace, extensions, GitHub/Keychain and embedded REH startup.
- Rollback result, including whether the old app read the upgraded profile.
- App-only uninstall/reinstall result and confirmation that Application Support and Keychain state survived.
- Any relevant app/REH log path. Redact tokens and personal workspace paths.

**Acceptance rule:** mark each operation independently. Clean-Mac installation remains skipped by operator decision for this local build. App-only bundle removal/reinstall and unchanged Keychain inventory count have operator PASS; app-level data continuity and successful secret retrieval remain pending. True upgrade and binary rollback require a distinguishable later app build.