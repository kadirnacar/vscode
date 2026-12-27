# macOS Keychain access without repeated password prompts

## Why the prompt repeats

The Tauri shell stores GitHub and other extension secrets as generic-password items in the macOS login Keychain. The current `keyring` backend uses Apple's legacy Keychain Services API. A new item trusts the application code identity that created it. macOS checks that trusted-application ACL when the secret is read; an application it does not recognize requires approval.

A Cargo development executable is ordinarily ad-hoc signed. Its designated requirement can change when Rust relinks the executable, even though its path and bundle identifier stay the same. macOS can then treat the rebuilt executable as a different caller and ask again. Apple's Keychain documentation describes this trusted-application check; it is not a VS Code or GitHub password failure.

The fix in v0.0.70 signs the Tauri macOS development executable with a stable identity before Cargo launches it. If the executable already has the expected valid signature, the runner leaves it untouched and does not access the signing private key again.

## One-time local setup

Use an existing **Apple Development** or **Developer ID Application** code-signing identity when available. Check first:

```bash
security find-identity -v -p codesigning
```

If exactly one valid identity is installed, the Tauri runner selects it automatically.

If there is no suitable identity, create a local-only self-signed code-signing identity:

1. Open **Keychain Access** and select the **login** keychain.
2. Choose **Keychain Access → Certificate Assistant → Create a Certificate…**.
3. Use the name `Code Tauri Local Development`.
4. Select **Self Signed Root** for Identity Type and **Code Signing** for Certificate Type. Create the certificate and keep its private key in the login keychain.
5. Open the new certificate, expand **Trust**, and set **Code Signing** to **Always Trust**. Leave the other trust purposes unchanged.
6. Confirm that `security find-identity -v -p codesigning` lists `Code Tauri Local Development` as a valid identity.

This self-signed identity is for this Mac's development build only. It does not make a distributable app notarized or Gatekeeper-trusted. Public releases must use a stable Apple Developer ID Application identity and the normal Tauri signing/notarization process.

## Run

When the login keychain contains more than one valid signing identity, choose the local development identity explicitly in the terminal:

```bash
export APPLE_SIGNING_IDENTITY="Code Tauri Local Development"
cd tauri-shell/src-tauri
cargo tauri dev
```

You can add the export to your private shell profile (for example, `~/.zshrc`) if you use the same identity consistently. Do not commit a certificate, private key, Keychain password or identity-specific local configuration to Git.

The macOS-only Tauri config routes `cargo tauri dev` through a Cargo runner that sets Cargo's target runner. Immediately before the application starts, that runner checks the identity, signs the executable only when it is unsigned or changed, verifies the signature, then starts the executable. Normal restarts with an unchanged executable reuse its existing signature. The runner does not change the Keychain ACL to allow every application.

## Existing Keychain entries

The secrets already saved by an earlier ad-hoc development binary were created under that binary's old code identity. The first run using the new stable identity may therefore show a one-time macOS approval prompt for those existing items. Confirm that the requester is **Code - OSS (Tauri)** and choose **Always Allow** for this application. The login Keychain may ask for its password once to update that item's trusted-application ACL.

Do not choose an option such as **Allow all applications** and do not run `security add-generic-password -A`; that removes the per-application protection. After the existing items trust the stable app identity, restarting the app without rebuilding should not ask again.

If the app is rebuilt with the same signing identity, the designated requirement remains stable and Keychain access continues to match. Changing the signing identity or deleting/recreating the certificate changes that trust relationship and can require authorization again.

## If a prompt still appears

- Confirm the app binary's signer with `codesign -dv --verbose=4 tauri-shell/src-tauri/target/debug/vscode-tauri-shell 2>&1 | grep -E '^(Identifier|Authority)='`.
- Confirm the signing identity remains available with `security find-identity -v -p codesigning`.
- If the login Keychain itself is locked, unlock it through macOS Keychain Access. Do not put the Keychain password in a script or environment variable.
- If the dialog is for the **codesign** tool's private-key access rather than the app reading an extension secret, authorize Apple's `/usr/bin/codesign` tool once in Keychain Access. The runner signs only after a real executable rebuild; it deliberately skips signing on ordinary restarts.



## Operator acceptance — Rust relink and stable signature reuse (2026-12-27)

The operator confirms the complete relink/restart acceptance passed:

- A forced Rust source relink caused the macOS Cargo runner to sign the rebuilt Tauri executable with the installed stable **Apple Development** identity.
- A subsequent launch without another source relink emitted `[PASS] Reusing the existing stable macOS app signature`.
- `codesign --verify --strict tauri-shell/src-tauri/target/debug/vscode-tauri-shell` completed successfully.
- Signature details confirmed bundle identifier `com.kadirnacar.code-tauri`, an Apple Development certificate chain and CDHash `d06dd6bc4d1e7eac8552dcd6abe730d4e134cf85`.
- The operator reports GitHub authentication remained active and no application Keychain permission/password dialog appeared.

**Acceptance:** §2.17 is USER-VERIFIED FULL PASS. The per-application Keychain access boundary remains unchanged; no broad ACL, allow-all setting, plaintext secret store or committed signing material was introduced.
