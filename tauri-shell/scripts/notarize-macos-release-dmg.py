#!/usr/bin/env python3
"""Sign, submit, staple and Gatekeeper-check a macOS release DMG."""
from __future__ import annotations

import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path
from typing import NoReturn


def fail(message: str) -> NoReturn:
    print(f"[FAIL] {message}", file=sys.stderr)
    raise SystemExit(2)


def run(label: str, args: list[str]) -> None:
    print(f"[RUN] {label}")
    result = subprocess.run(args, check=False)
    if result.returncode:
        fail(f"{label} failed with exit code {result.returncode}")
    print(f"[PASS] {label}")


def main() -> None:
    if platform.system() != "Darwin":
        fail("DMG signing and notarization must run on macOS.")
    if platform.machine() != "arm64":
        fail("This release pipeline targets Apple Silicon (arm64).")
    if len(sys.argv) != 2:
        fail(f"Usage: {Path(sys.argv[0]).name} /path/to/release.dmg")

    dmg = Path(sys.argv[1]).expanduser().resolve()
    if not dmg.is_file() or dmg.suffix.lower() != ".dmg":
        fail(f"Not a DMG file: {dmg}")

    for tool in ("codesign", "security", "xcrun", "spctl", "hdiutil"):
        if not shutil.which(tool):
            fail(f"Required macOS tool is unavailable: {tool}")

    identity = os.environ.get("APPLE_SIGNING_IDENTITY", "").strip()
    if not identity.startswith("Developer ID Application:"):
        fail("APPLE_SIGNING_IDENTITY must name a Developer ID Application identity.")
    identities = subprocess.run(
        ["security", "find-identity", "-v", "-p", "codesigning"],
        check=False, capture_output=True, text=True,
    )
    if identities.returncode or f'"{identity}"' not in identities.stdout:
        fail("The selected Developer ID Application identity is not a valid installed codesigning identity.")

    api_key = os.environ.get("APPLE_API_KEY", "").strip()
    api_issuer = os.environ.get("APPLE_API_ISSUER", "").strip()
    api_key_path = os.environ.get("APPLE_API_KEY_PATH", "").strip()
    apple_id = os.environ.get("APPLE_ID", "").strip()
    apple_password = os.environ.get("APPLE_PASSWORD", "")
    team_id = os.environ.get("APPLE_TEAM_ID", "").strip()

    api_any = any((api_key, api_issuer, api_key_path))
    api_complete = bool(api_key and api_issuer and api_key_path and Path(api_key_path).is_file())
    apple_any = any((apple_id, apple_password, team_id))
    apple_complete = bool(apple_id and apple_password and team_id)
    if (api_any and not api_complete) or (apple_any and not apple_complete):
        fail("A partial Apple notarization credential set is configured; complete one credential tuple.")
    if not api_complete and not apple_complete:
        fail("Configure either APPLE_API_KEY/APPLE_API_ISSUER/APPLE_API_KEY_PATH or APPLE_ID/APPLE_PASSWORD/APPLE_TEAM_ID.")

    # Do not reveal credential values or command arguments.
    stapler_valid = subprocess.run(
        ["xcrun", "stapler", "validate", str(dmg)],
        check=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    ).returncode == 0

    if stapler_valid:
        print("[PASS] DMG already has a valid stapled notarization ticket; submission is skipped.")
    else:
        run("Sign final DMG with Developer ID Application", [
            "codesign", "--force", "--sign", identity, "--timestamp", str(dmg)
        ])
        run("Strictly verify DMG signature", [
            "codesign", "--verify", "--strict", "--verbose=2", str(dmg)
        ])

        args = ["xcrun", "notarytool", "submit", str(dmg)]
        if api_complete:
            args += ["--key", api_key_path, "--key-id", api_key, "--issuer", api_issuer]
        else:
            args += ["--apple-id", apple_id, "--password", apple_password, "--team-id", team_id]
        args += ["--wait"]
        run("Submit DMG to Apple notarization and wait for completion", args)
        run("Staple notarization ticket to DMG", [
            "xcrun", "stapler", "staple", str(dmg)
        ])
        run("Validate stapled DMG notarization ticket", [
            "xcrun", "stapler", "validate", str(dmg)
        ])

    run("Strictly verify final DMG signature", [
        "codesign", "--verify", "--strict", "--verbose=2", str(dmg)
    ])
    run("Assess DMG with Gatekeeper", [
        "spctl", "--assess", "--type", "open", "--context",
        "context:primary-signature", "--verbose=4", str(dmg)
    ])
    run("Verify DMG container integrity", ["hdiutil", "verify", str(dmg)])
    print(f"[PASS] Signed, notarized and verified DMG: {dmg}")


if __name__ == "__main__":
    main()
