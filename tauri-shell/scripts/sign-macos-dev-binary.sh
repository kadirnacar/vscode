#!/usr/bin/env bash
set -euo pipefail
BUNDLE_IDENTIFIER="com.kadirnacar.code-tauri"
KEYCHAIN_SETUP_DOC="tauri-shell/docs/KEYCHAIN-ACCESS-SETUP.md"
fail() { printf '[FAIL] %s\n' "$*" >&2; exit 2; }

[[ $# -ge 1 ]] || fail 'Cargo did not pass the application executable path.'
APP_EXECUTABLE="$1"
shift
[[ -x "$APP_EXECUTABLE" ]] || fail "Application executable is missing or not executable: $APP_EXECUTABLE"
command -v security >/dev/null 2>&1 || fail 'macOS security command is unavailable.'
command -v codesign >/dev/null 2>&1 || fail 'macOS codesign command is unavailable.'

identity_output="$(security find-identity -v -p codesigning 2>/dev/null || true)"
identity="${APPLE_SIGNING_IDENTITY:-}"
if [[ -z "$identity" ]]; then
  available_identities="$(printf '%s\n' "$identity_output" | sed -nE 's/^[[:space:]]*[0-9]+\) [[:xdigit:]]+ "([^"]+)"$/\1/p')"
  identity_count="$(printf '%s\n' "$available_identities" | awk 'NF { count++ } END { print count + 0 }')"
  if [[ "$identity_count" == "1" ]]; then
    identity="$(printf '%s\n' "$available_identities" | sed -n '1p')"
  else
    fail "A stable macOS code-signing identity is required for Keychain persistence. Install one or set APPLE_SIGNING_IDENTITY; see $KEYCHAIN_SETUP_DOC. Found $identity_count valid identities."
  fi
fi
if ! printf '%s\n' "$identity_output" | grep -F "\"$identity\"" >/dev/null 2>&1; then
  fail "APPLE_SIGNING_IDENTITY is not a valid identity in the login Keychain: $identity. See $KEYCHAIN_SETUP_DOC."
fi

# An unchanged executable already has the durable identity. Do not touch its
# signing private key again during ordinary app restarts.
signature_details="$(codesign -dv --verbose=4 "$APP_EXECUTABLE" 2>&1 || true)"
if codesign --verify --strict "$APP_EXECUTABLE" >/dev/null 2>&1 \
  && printf '%s\n' "$signature_details" | grep -F "Identifier=$BUNDLE_IDENTIFIER" >/dev/null 2>&1 \
  && printf '%s\n' "$signature_details" | grep -F "Authority=$identity" >/dev/null 2>&1; then
  printf '[PASS] Reusing the existing stable macOS app signature (%s).\n' "$identity" >&2
else
  printf '[INFO] Signing the rebuilt Tauri development executable with the stable identity (%s).\n' "$identity" >&2
  codesign --force --sign "$identity" --identifier "$BUNDLE_IDENTIFIER" --timestamp=none "$APP_EXECUTABLE"
  codesign --verify --strict "$APP_EXECUTABLE" || fail 'The signed Tauri executable did not pass codesign verification.'
fi
exec "$APP_EXECUTABLE" "$@"
