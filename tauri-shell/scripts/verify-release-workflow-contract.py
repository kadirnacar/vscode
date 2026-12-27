#!/usr/bin/env python3
"""Static contract checks for the macOS signing/notarization release path."""
from pathlib import Path
import sys


def main() -> None:
    if len(sys.argv) != 5:
        raise SystemExit("Usage: verify-release-workflow-contract.py VERIFIER NOTARIZER STRICT_RUNNER OVERLAY_VALIDATOR")
    verifier, notarizer, runner, overlay = (Path(p).read_text(encoding="utf-8") for p in sys.argv[1:])
    checks = {
        "app and DMG are strictly signature-verified": (
            "codesign" in verifier and "--deep" in verifier and "--strict" in verifier
        ),
        "Developer ID authority and hardened runtime are required": (
            "Developer ID Application:" in verifier and "CodeDirectory" in verifier and "runtime" in verifier
        ),
        "app and DMG notarization tickets are validated": (
            "stapler" in verifier and '"applicationTicket": "validated"' in verifier
            and '"dmgTicket": "validated"' in verifier
        ),
        "Gatekeeper checks app execution and DMG opening": (
            '"execute"' in verifier and '"open"' in verifier and "spctl" in verifier
        ),
        "DMG integrity and checksums are generated": (
            '"hdiutil", "verify"' in verifier and "hashlib.sha256" in verifier
            and "release-manifest.json" in verifier
        ),
        "staged and embedded REH identity match checkout source": (
            'source_product["commit"] != source_commit' in verifier
            and 'embedded_product["commit"], embedded_product["version"]' in verifier
        ),
        "DMG is independently signed and submitted to notarization": (
            "codesign" in notarizer and "notarytool" in notarizer
            and "stapler" in notarizer and '"--wait"' in notarizer
        ),
        "strict pipeline requires Developer ID and notarization credentials": (
            "validate_release_signing_environment" in runner
            and "APPLE_SIGNING_IDENTITY" in runner
            and "APPLE_API_KEY_PATH" in runner and "APPLE_PASSWORD" in runner
        ),
        "strict pipeline builds app and DMG for Apple Silicon": (
            "aarch64-apple-darwin" in runner and "--bundles app,dmg" in runner
        ),
        "strict runner invokes the non-executable overlay validator through Bash": (
            'bash "$SCRIPT_DIR/validate-overlay.sh"' in runner
            and 'if [[ "$file" != "$1/validate-overlay.sh" ]]' in runner
            and 'if [[ "$script" != "$SCRIPT_DIR/validate-overlay.sh" ]]' in overlay
        ),
        "strict pipeline invokes DMG notarizer and final artifact verifier": (
            "notarize-macos-release-dmg.py" in runner
            and "verify-macos-release-artifacts.py" in runner
        ),
    }
    for label, passed in checks.items():
        print(f"[{'PASS' if passed else 'FAIL'}] {label}")
    if not all(checks.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
