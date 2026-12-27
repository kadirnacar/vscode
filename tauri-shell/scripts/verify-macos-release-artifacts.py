#!/usr/bin/env python3
"""Verify a signed/notarized macOS Tauri app+DMG pair and write release manifest."""
from __future__ import annotations

import hashlib
import json
import os
import platform
import plistlib
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import NoReturn


BUNDLE_ID = "com.kadirnacar.code-tauri"
SERVER_RELATIVE = Path("Contents/Resources/resources/vscode-server-web")


def fail(message: str) -> NoReturn:
    print(f"[FAIL] {message}", file=sys.stderr)
    raise SystemExit(2)


def run(label: str, args: list[str]) -> str:
    result = subprocess.run(args, check=False, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        fail(f"{label} failed with exit code {result.returncode}")
    print(f"[PASS] {label}")
    return (result.stdout or "") + (result.stderr or "")


def read_json(path: Path) -> dict:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:
        fail(f"Invalid JSON metadata at {path}: {exc}")
    if not isinstance(value, dict):
        fail(f"Expected a JSON object in {path}")
    return value


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def signature_details(path: Path, label: str) -> dict[str, str]:
    details = run(f"Read {label} signature metadata", [
        "codesign", "-dv", "--verbose=4", str(path)
    ])
    authority = next((line.split("=", 1)[1] for line in details.splitlines()
                      if line.startswith("Authority=")), "")
    team = next((line.split("=", 1)[1] for line in details.splitlines()
                 if line.startswith("TeamIdentifier=")), "")
    cdhash = next((line.split("=", 1)[1] for line in details.splitlines()
                   if line.startswith("CDHash=")), "")
    if not authority.startswith("Developer ID Application:"):
        fail(f"{label} is not signed by a Developer ID Application identity (authority={authority!r}).")
    if not team or team == "not set":
        fail(f"{label} signature has no TeamIdentifier.")
    if label == "app" and not any("CodeDirectory" in line and "runtime" in line
                                  for line in details.splitlines()):
        fail("App signature does not show the hardened-runtime CodeDirectory flag.")
    return {"authority": authority, "teamIdentifier": team, "cdhash": cdhash}


def main() -> None:
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        fail("Artifact verification must run on macOS Apple Silicon (arm64).")
    if len(sys.argv) not in (3, 4):
        fail("Usage: verify-macos-release-artifacts.py APP_PATH DMG_PATH [STAGED_REH_DIR]")

    script_dir = Path(__file__).resolve().parent
    repo_root = script_dir.parents[1]
    app_path = Path(sys.argv[1]).expanduser().resolve()
    dmg_path = Path(sys.argv[2]).expanduser().resolve()
    staged_dir = (Path(sys.argv[3]).expanduser().resolve() if len(sys.argv) == 4
                  else repo_root / "tauri-shell" / "src-tauri" / "resources" / "vscode-server-web")

    for tool in ("codesign", "spctl", "xcrun", "hdiutil", "lipo", "git"):
        if not shutil.which(tool):
            fail(f"Required macOS tool is unavailable: {tool}")
    if not app_path.is_dir() or app_path.suffix != ".app":
        fail(f"Not an application bundle: {app_path}")
    if not dmg_path.is_file() or dmg_path.suffix.lower() != ".dmg":
        fail(f"Not a DMG file: {dmg_path}")
    if not staged_dir.is_dir():
        fail(f"Staged REH directory is missing: {staged_dir}")

    info_plist = app_path / "Contents" / "Info.plist"
    try:
        info = plistlib.loads(info_plist.read_bytes())
    except Exception as exc:
        fail(f"Cannot parse app Info.plist: {exc}")
    bundle_id = info.get("CFBundleIdentifier", "")
    app_version = info.get("CFBundleShortVersionString", "")
    build_version = info.get("CFBundleVersion", "")
    executable = info.get("CFBundleExecutable", "")
    if bundle_id != BUNDLE_ID:
        fail(f"Unexpected bundle identifier: {bundle_id!r}")
    if not app_version or not build_version or not executable:
        fail("App Info.plist must include version, build version and executable.")

    app_binary = app_path / "Contents" / "MacOS" / executable
    embedded_server = app_path / SERVER_RELATIVE
    embedded_node = embedded_server / "node"
    if not app_binary.is_file() or not os.access(app_binary, os.X_OK):
        fail(f"App executable is missing or not executable: {app_binary}")
    if not embedded_server.is_dir() or not embedded_node.is_file():
        fail(f"Embedded REH runtime is incomplete: {embedded_server}")

    def require_arm64(path: Path, label: str) -> None:
        architectures = run(f"Inspect {label} architecture", ["lipo", "-archs", str(path)])
        if "arm64" not in architectures.split():
            fail(f"{label} does not contain arm64 (found {architectures.strip()!r}).")

    require_arm64(app_binary, "Tauri app executable")
    require_arm64(embedded_node, "embedded REH Node runtime")

    source_product = read_json(staged_dir / "product.json")
    embedded_product = read_json(embedded_server / "product.json")
    for label, product in (("staged", source_product), ("embedded", embedded_product)):
        if not all(isinstance(product.get(k), str) and product[k].strip()
                   for k in ("commit", "version")):
            fail(f"{label} REH product.json must contain commit and version strings.")

    source_commit = run("Read exact source checkout commit", [
        "git", "-C", str(repo_root), "rev-parse", "HEAD"
    ]).strip()
    source_branch = run("Read source checkout branch", [
        "git", "-C", str(repo_root), "branch", "--show-current"
    ]).strip()
    if source_product["commit"] != source_commit:
        fail(f"Staged REH commit {source_product['commit']} does not match checkout HEAD {source_commit}.")
    if (source_product["commit"], source_product["version"]) != (
        embedded_product["commit"], embedded_product["version"]
    ):
        fail("Embedded REH package identity differs from the staged source package.")

    required_executables = [
        embedded_server / "bin" / "code-server-oss",
        embedded_node,
    ]
    for path in required_executables:
        if not path.is_file() or not os.access(path, os.X_OK):
            fail(f"Required REH executable is missing or not executable: {path}")
    for path in (
        embedded_server / "out" / "server-main.js",
        embedded_server / "product.json",
    ):
        if not path.is_file():
            fail(f"Required REH file is missing: {path}")
    for path in (embedded_server / "node_modules", embedded_server / "extensions"):
        if not path.is_dir():
            fail(f"Required REH directory is missing: {path}")

    run("Verify packaged browser extension entrypoints", [
        "bash", str(script_dir / "verify-packaged-web-extensions.sh"), str(embedded_server)
    ])

    run("Strictly verify app code signature", [
        "codesign", "--verify", "--deep", "--strict", "--verbose=2", str(app_path)
    ])
    app_signature = signature_details(app_path, "app")
    run("Strictly verify DMG code signature", [
        "codesign", "--verify", "--strict", "--verbose=2", str(dmg_path)
    ])
    dmg_signature = signature_details(dmg_path, "DMG")

    expected_identity = os.environ.get("APPLE_SIGNING_IDENTITY", "").strip()
    if expected_identity and expected_identity not in app_signature["authority"]:
        fail("App signing authority does not match APPLE_SIGNING_IDENTITY.")
    if expected_identity and expected_identity not in dmg_signature["authority"]:
        fail("DMG signing authority does not match APPLE_SIGNING_IDENTITY.")
    if app_signature["teamIdentifier"] != dmg_signature["teamIdentifier"]:
        fail("App and DMG TeamIdentifier values differ.")

    run("Validate app notarization ticket", ["xcrun", "stapler", "validate", str(app_path)])
    run("Validate DMG notarization ticket", ["xcrun", "stapler", "validate", str(dmg_path)])
    run("Assess app execution with Gatekeeper", [
        "spctl", "--assess", "--type", "execute", "--verbose=4", str(app_path)
    ])
    run("Assess DMG opening with Gatekeeper", [
        "spctl", "--assess", "--type", "open", "--context",
        "context:primary-signature", "--verbose=4", str(dmg_path)
    ])
    run("Verify DMG container integrity", ["hdiutil", "verify", str(dmg_path)])

    dmg_hash = sha256(dmg_path)
    app_hash = sha256(app_binary)
    manifest = {
        "schemaVersion": 1,
        "generatedAtUtc": datetime.now(timezone.utc).isoformat(),
        "source": {
            "repository": "https://github.com/kadirnacar/vscode",
            "branch": source_branch,
            "commit": source_commit,
        },
        "target": "aarch64-apple-darwin",
        "application": {
            "bundleIdentifier": bundle_id,
            "version": app_version,
            "buildVersion": build_version,
            "executable": executable,
            "executableSha256": app_hash,
        },
        "reh": {
            "commit": embedded_product["commit"],
            "version": embedded_product["version"],
            "resourcePath": str(SERVER_RELATIVE).replace("\\", "/"),
            "identityMatchesStagedSource": True,
        },
        "signing": {
            "application": app_signature,
            "dmg": dmg_signature,
            "hardenedRuntime": True,
        },
        "notarization": {
            "applicationTicket": "validated",
            "dmgTicket": "validated",
        },
        "gatekeeper": {
            "applicationExecution": "accepted",
            "dmgOpening": "accepted",
        },
        "diskImage": {
            "filename": dmg_path.name,
            "sizeBytes": dmg_path.stat().st_size,
            "sha256": dmg_hash,
            "hdiutil": "verified",
        },
    }

    manifest_path = dmg_path.parent / "release-manifest.json"
    manifest_bytes = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode("utf-8")
    temp_path = manifest_path.with_suffix(manifest_path.suffix + ".tmp")
    temp_path.write_bytes(manifest_bytes)
    os.replace(temp_path, manifest_path)
    manifest_hash = sha256(manifest_path)
    dmg_checksum = dmg_path.with_name(dmg_path.name + ".sha256")
    manifest_checksum = manifest_path.with_name(manifest_path.name + ".sha256")
    dmg_checksum.write_text(f"{dmg_hash}  {dmg_path.name}\n", encoding="utf-8")
    manifest_checksum.write_text(f"{manifest_hash}  {manifest_path.name}\n", encoding="utf-8")

    print(f"[PASS] Release manifest: {manifest_path}")
    print(f"[PASS] DMG SHA-256: {dmg_hash}")
    print(f"[PASS] Manifest SHA-256: {manifest_hash}")
    print("[PASS] macOS release artifact verification complete.")


if __name__ == "__main__":
    main()
