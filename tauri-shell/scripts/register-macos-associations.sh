#!/usr/bin/env bash
set -euo pipefail

APP_PATH="${1:-}"
if [[ -z "$APP_PATH" ]]; then
  echo "Usage: $0 '/Applications/Code - OSS (Tauri).app'" >&2
  exit 2
fi

if [[ ! -d "$APP_PATH" || ! -f "$APP_PATH/Contents/Info.plist" ]]; then
  echo "[FAIL] Not a macOS .app bundle: $APP_PATH" >&2
  exit 1
fi

PLIST="$APP_PATH/Contents/Info.plist"
/usr/bin/plutil -lint "$PLIST" >/dev/null
/usr/libexec/PlistBuddy -c 'Print :CFBundleDocumentTypes' "$PLIST" >/dev/null || {
  echo "[FAIL] CFBundleDocumentTypes missing; rebuild the .app with v0.0.16 bundle.fileAssociations." >&2
  exit 1
}
/usr/libexec/PlistBuddy -c 'Print :UTExportedTypeDeclarations' "$PLIST" >/dev/null || {
  echo "[FAIL] UTExportedTypeDeclarations missing; .code-workspace exported type is not bundled." >&2
  exit 1
}

LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [[ ! -x "$LSREGISTER" ]]; then
  echo "[FAIL] Launch Services registration utility not found: $LSREGISTER" >&2
  exit 1
fi

BUNDLE_ID=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$PLIST")
"$LSREGISTER" -f "$APP_PATH"
echo "[PASS] Registered $BUNDLE_ID with macOS Launch Services."
echo "[INFO] Finder Open With and .code-workspace associations are now available for this installed app bundle."
