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

Copy the previously installed accepted app bundle identified by the dry-run output to `$BACKUP_ROOT/Previous-Code-Tauri.app` using `ditto`. If no previously installed app bundle exists, record that an upgrade-from-previous-install test cannot yet be performed; do not label it passed by copying the current build onto itself.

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

## Step 4 — app-only uninstall and reinstall

Quit the app with Cmd+Q. Remove only the exact `.app` bundle whose `CFBundleIdentifier` is `com.kadirnacar.code-tauri`. Leave the Application Support directory and dedicated Keychain service untouched. This models normal macOS app-only removal while preserving user state for a later reinstall.

Verify that the app bundle is absent but the Application Support profile and app-specific Keychain index still exist. Reinstall the same Ad-Hoc app bundle with `ditto`, launch it, and confirm settings, workspace, extensions and GitHub authentication are available.

A full data purge is a separate destructive operation and is **not** part of this app-only uninstall test. The reset helper's `--execute` mode deletes app data, app-specific Keychain secrets, caches and app bundles; use it only after a separate explicit decision and a verified backup.

## Evidence to report

- Dry-run output's installed app bundle path and Keychain indexed-entry count (do not include secret values).
- Backup directory path and whether the previous app bundle existed.
- Upgrade result for settings, workspace, extensions, GitHub/Keychain and embedded REH startup.
- Rollback result, including whether the old app read the upgraded profile.
- App-only uninstall/reinstall result and confirmation that Application Support and Keychain state survived.
- Any relevant app/REH log path. Redact tokens and personal workspace paths.

**Acceptance rule:** mark each operation independently. Clean-Mac installation remains skipped by operator decision for this local build; upgrade, rollback and app-only uninstall/reinstall are not PASS until the operator reports the results above.