#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SHELL_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
TAURI_ROOT="$SHELL_ROOT/src-tauri"
REPO_ROOT="$(cd "$SHELL_ROOT/.." && pwd)"

fail() { echo "[FAIL] $*" >&2; exit 1; }
pass() { echo "[PASS] $*"; }

command -v python3 >/dev/null 2>&1 || fail 'python3 is required'

for script in "$SCRIPT_DIR"/*.sh; do
  if [[ "$script" != "$SCRIPT_DIR/validate-overlay.sh" ]]; then
    [[ -x "$script" ]] || fail "Operator shell script is not executable: $script"
  fi
  bash -n "$script" || fail "Shell syntax: $script"
done
pass 'Shell script syntax and operator executable permissions (validator is Bash-invoked)'

# Keep operator scripts compatible with the system Bash 3.2 shipped by macOS.
if grep -Eq '\$\{[A-Za-z_][A-Za-z0-9_]*\^\^\}' "$SCRIPT_DIR/diagnose-server-startup.sh"; then
  fail 'diagnose-server-startup.sh contains Bash 4-only uppercase expansion'
fi
pass 'macOS Bash 3.2-compatible startup diagnostics syntax'

# Exercise the diagnostics script against isolated fixture logs. This catches
# runtime-only shell expansions that `bash -n` cannot detect.
DIAG_FIXTURE="$(mktemp -d)"
trap 'rm -rf "$DIAG_FIXTURE"' EXIT
mkdir -p "$DIAG_FIXTURE/logs/sessions/overlay-validation"
printf '%s\n' 'overlay-validation' > "$DIAG_FIXTURE/logs/latest-session.txt"
printf '%s\n' 'fixture stdout' > "$DIAG_FIXTURE/logs/sessions/overlay-validation/server-stdout.log"
printf '%s\n' 'fixture stderr' > "$DIAG_FIXTURE/logs/sessions/overlay-validation/server-stderr.log"
VSCODE_TAURI_APP_DATA="$DIAG_FIXTURE" "$SCRIPT_DIR/diagnose-server-startup.sh" >/dev/null
rm -rf "$DIAG_FIXTURE"
trap - EXIT
pass 'startup diagnostics runtime smoke test'

MULTI_INSTANCE_FIXTURE="$(mktemp -d)"
python3 - "$SCRIPT_DIR/inspect-multi-instance-runtime.sh" "$MULTI_INSTANCE_FIXTURE" <<'PY'
import fcntl
import hashlib
import os
from pathlib import Path
import subprocess
import sys

script = Path(sys.argv[1])
root = Path(sys.argv[2])
instances = root / "instances" / "fixture-secondary"
instances.mkdir(parents=True)
runtime = root / "runtime.lock"
primary_lease = root / "window.lock"
secondary_lease = instances / "window.lock"
for path in (runtime, primary_lease, secondary_lease):
    path.touch()
(runtime).write_text(
    "state=running\npid=999999\npgid=999999\nsession=fixture-session\n"
    "server_executable=/fixture/bin/code-server-oss\n",
    encoding="utf-8",
)
(root / "server-port").write_text("52991\n", encoding="utf-8")
token = "fixture-token-must-not-appear-in-output"
(root / "connection-token").write_text(token, encoding="utf-8")
original = {path: path.read_bytes() for path in (
    runtime, primary_lease, secondary_lease, root / "server-port", root / "connection-token"
)}

held = []
try:
    for path in (runtime, primary_lease, secondary_lease):
        fd = os.open(path, os.O_RDWR)
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        held.append(fd)

    result = subprocess.run(
        [str(script)],
        env={**os.environ, "VSCODE_TAURI_APP_DATA": str(root)},
        check=True,
        capture_output=True,
        text=True,
    )
    output = result.stdout
    assert f"Application data: {root}" in output, output
    for expected in (
        "state=running",
        "pid=999999",
        "pgid=999999",
        "session=fixture-session",
        "server_executable=/fixture/bin/code-server-oss",
    ):
        assert expected in output, output
    assert "primary: ACTIVE" in output, output
    assert "fixture-secondary: ACTIVE" in output, output
    assert "Active window leases: 2" in output, output
    assert "runtime.lock kernel lock: HELD" in output, output
    assert "shared_origin=http://127.0.0.1:52991/" in output, output
    assert hashlib.sha256(token.encode()).hexdigest() in output, output
    assert token not in output, "the token value must never be printed"
    assert "Read-only snapshot complete" in output, output
finally:
    for fd in held:
        try:
            fcntl.flock(fd, fcntl.LOCK_UN)
        finally:
            os.close(fd)

current = {path: path.read_bytes() for path in original}
assert current == original, "runtime inspection must not modify lock or identity files"
print("[PASS] multi-instance runtime inspector reports live leases, shared origin and token fingerprint without exposing or modifying state")
PY
rm -rf "$MULTI_INSTANCE_FIXTURE"
pass 'multi-instance runtime inspector fixture'

python3 - "$SCRIPT_DIR/tauri-macos-cargo-runner.sh" "$SCRIPT_DIR/sign-macos-dev-binary.sh" "$TAURI_ROOT/tauri.macos.conf.json" <<'PY'
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

cargo_runner = Path(sys.argv[1]).resolve()
signing_runner = Path(sys.argv[2]).resolve()
mac_config = json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))
assert mac_config["build"]["runner"]["cmd"] == "../scripts/tauri-macos-cargo-runner.sh"
assert mac_config["build"]["runner"]["cwd"] == "."
assert "CARGO_TARGET_" in cargo_runner.read_text(encoding="utf-8")
assert "codesign --force --sign" in signing_runner.read_text(encoding="utf-8")
assert "codesign --verify --strict" in signing_runner.read_text(encoding="utf-8")
assert "security find-identity -v -p codesigning" in signing_runner.read_text(encoding="utf-8")

with tempfile.TemporaryDirectory(prefix="tauri-keychain-signing-fixture-") as temp:
    root = Path(temp)
    mock_bin = root / "bin"
    mock_bin.mkdir()
    cargo_env = root / "cargo-runner-env.txt"
    cargo_args = root / "cargo-args.txt"

    (mock_bin / "rustc").write_text(r'''#!/bin/sh
printf '%s\n' 'host: aarch64-apple-darwin'
''', encoding="utf-8")
    (mock_bin / "cargo").write_text(r'''#!/bin/sh
printf '%s' "${CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER:-}" > "$MOCK_CARGO_ENV"
printf '%s\n' "$@" > "$MOCK_CARGO_ARGS"
''', encoding="utf-8")
    for executable in (mock_bin / "rustc", mock_bin / "cargo"):
        executable.chmod(0o755)

    env = os.environ.copy()
    env["PATH"] = str(mock_bin) + os.pathsep + env["PATH"]
    env["MOCK_CARGO_ENV"] = str(cargo_env)
    env["MOCK_CARGO_ARGS"] = str(cargo_args)
    env.pop("CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER", None)
    subprocess.run(
        [str(cargo_runner), "run", "--target", "aarch64-apple-darwin", "--features", "fixture", "--", "--probe"],
        env=env, check=True, capture_output=True, text=True,
    )
    assert cargo_env.read_text(encoding="utf-8") == str(signing_runner)
    assert cargo_args.read_text(encoding="utf-8").splitlines() == [
        "run", "--target", "aarch64-apple-darwin", "--features", "fixture", "--", "--probe"
    ]

    env.pop("CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER", None)
    subprocess.run(
        [str(cargo_runner), "build", "--release"],
        env=env, check=True, capture_output=True, text=True,
    )
    assert cargo_env.read_text(encoding="utf-8") == "", "cargo build must not set a dev signing runner"
    assert cargo_args.read_text(encoding="utf-8").splitlines() == ["build", "--release"]

    (mock_bin / "security").write_text(r'''#!/bin/sh
echo '  1) ABCDEF0123456789 "Fixture Signing Identity"'
echo '  1 valid identities found'
''', encoding="utf-8")
    codesign_calls = root / "codesign-calls.txt"
    signed_marker = root / "signed.marker"
    (mock_bin / "codesign").write_text(r'''#!/bin/sh
case "$1" in
  -dv)
    if [ -f "$MOCK_SIGNED_MARKER" ]; then
      echo 'Identifier=com.kadirnacar.code-tauri' >&2
      echo 'Authority=Fixture Signing Identity' >&2
      exit 0
    fi
    exit 1
    ;;
  --verify)
    [ -f "$MOCK_SIGNED_MARKER" ] && exit 0 || exit 1
    ;;
  --force)
    printf '%s\n' "$*" >> "$MOCK_CODESIGN_CALLS"
    touch "$MOCK_SIGNED_MARKER"
    exit 0
    ;;
esac
exit 2
''', encoding="utf-8")
    for executable in (mock_bin / "security", mock_bin / "codesign"):
        executable.chmod(0o755)

    app_args = root / "app-args.txt"
    app = root / "fixture-app"
    app.write_text(r'''#!/bin/sh
printf '%s\n' "$@" >> "$MOCK_APP_ARGS"
''', encoding="utf-8")
    app.chmod(0o755)
    env["MOCK_SIGNED_MARKER"] = str(signed_marker)
    env["MOCK_CODESIGN_CALLS"] = str(codesign_calls)
    env["MOCK_APP_ARGS"] = str(app_args)
    env["APPLE_SIGNING_IDENTITY"] = "Fixture Signing Identity"

    for _ in range(2):
        subprocess.run(
            [str(signing_runner), str(app), "--fixture-arg"],
            env=env, check=True, capture_output=True, text=True,
        )

    assert codesign_calls.read_text(encoding="utf-8").count("--force") == 1
    assert app_args.read_text(encoding="utf-8").splitlines() == [
        "--fixture-arg", "--fixture-arg"
    ]

print("[PASS] macOS Keychain signing runner preserves Cargo args and reuses stable signatures across restarts")
PY

python3 - "$SCRIPT_DIR/configure-open-vsx-gallery.py" <<'PY'
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

patcher = Path(sys.argv[1])
with tempfile.TemporaryDirectory(prefix="tauri-open-vsx-gallery-fixture-") as temp:
    server = Path(temp)
    product_path = server / "product.json"
    fixture = {
        "nameShort": "Tauri Fixture",
        "commit": "fixture-commit",
        "version": "1.152.0",
        "builtInExtensions": [{"name": "GitHub.copilot-chat"}],
        "extensionsGallery": {"controlUrl": "https://fixture.invalid/control"},
    }
    product_path.write_text(json.dumps(fixture, ensure_ascii=False, indent="\t") + "\n", encoding="utf-8")

    first = subprocess.run([sys.executable, str(patcher), str(server)], capture_output=True, text=True)
    if first.returncode != 0:
        raise SystemExit(first.stdout + first.stderr)
    configured = json.loads(product_path.read_text(encoding="utf-8"))
    gallery = configured["extensionsGallery"]
    expected = {
        "serviceUrl": "https://open-vsx.org/vscode/gallery",
        "itemUrl": "https://open-vsx.org/vscode/item",
        "resourceUrlTemplate": "https://open-vsx.org/vscode/unpkg/{publisher}/{name}/{version}/{path}",
        "extensionUrlTemplate": "https://open-vsx.org/vscode/gallery/{publisher}/{name}/latest",
    }
    assert all(gallery.get(key) == value for key, value in expected.items()), gallery
    assert gallery["controlUrl"] == "https://fixture.invalid/control"
    assert configured["commit"] == fixture["commit"] and configured["version"] == fixture["version"]
    assert configured["builtInExtensions"] == fixture["builtInExtensions"]

    digest = hashlib.sha256(product_path.read_bytes()).hexdigest()
    second = subprocess.run([sys.executable, str(patcher), str(server)], capture_output=True, text=True)
    if second.returncode != 0:
        raise SystemExit(second.stdout + second.stderr)
    assert hashlib.sha256(product_path.read_bytes()).hexdigest() == digest, "Open VSX patcher is not idempotent"
print("[PASS] Tauri REH Open VSX gallery configuration, metadata preservation and idempotence")
PY

python3 - "$TAURI_ROOT/tauri.conf.json" "$TAURI_ROOT/capabilities/default.json" "$TAURI_ROOT/permissions/external-url.toml" <<'PY'
import json, pathlib, sys
config = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
capability = json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))
command_permission = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
assert config["app"]["withGlobalTauri"] is True
assert capability["windows"] == ["main"]
assert capability["remote"]["urls"] == ["http://127.0.0.1:*"]
assert "core:default" not in capability["permissions"]
assert "allow-open-external-url" in capability["permissions"]
assert 'commands.allow = ["open_external_url"]' in command_permission
for permission in ("dialog:allow-open", "dialog:allow-save", "dialog:allow-message", "notification:default"):
    assert permission in capability["permissions"], permission
assert config["app"]["windows"][0].get("dragDropEnabled") is True
assert config["app"]["windows"][0].get("acceptFirstMouse") is True
associations = config["bundle"]["fileAssociations"]
workspace = next(item for item in associations if item.get("name") == "VS Code Workspace")
assert "code-workspace" in workspace["ext"] and workspace["rank"] == "Owner"
assert workspace["exportedType"]["identifier"] == "com.kadirnacar.code-workspace"
folder = next(item for item in associations if item.get("name") == "Folder")
assert "public.folder" in folder["contentTypes"]
source = next(item for item in associations if item.get("name") == "Source Code and Text")
for extension in ("ts", "py", "rs", "js", "json", "md", "ipynb", "vue"):
    assert extension in source["ext"], extension
print("[PASS] Tauri config, native dialogs, document associations, drag/drop, notifications, and narrow external URL permission")
PY

"$SCRIPT_DIR/prepare-icons.sh"

RESOURCE_DIRECTORY="$TAURI_ROOT/resources/vscode-server-web"
RESOURCE_PLACEHOLDER="$RESOURCE_DIRECTORY/README-placeholder.txt"
RESOURCE_PRODUCT="$RESOURCE_DIRECTORY/product.json"

if [[ -f "$RESOURCE_PRODUCT" ]]; then
  # copy-server-bundle.sh uses rsync --delete, so a complete staged REH
  # package correctly replaces the fresh-checkout placeholder. Validate the
  # real package instead of requiring a file that staging intentionally removes.
  [[ -x "$RESOURCE_DIRECTORY/bin/code-server-oss" ]] || fail 'Staged Tauri server package is missing its executable bin/code-server-oss launcher.'
  [[ -x "$RESOURCE_DIRECTORY/node" ]] || fail 'Staged Tauri server package is missing its executable Node runtime.'
  [[ -f "$RESOURCE_DIRECTORY/out/server-main.js" ]] || fail 'Staged Tauri server package is missing out/server-main.js.'
  [[ -d "$RESOURCE_DIRECTORY/node_modules" ]] || fail 'Staged Tauri server package is missing node_modules/.'
  [[ -d "$RESOURCE_DIRECTORY/extensions" ]] || fail 'Staged Tauri server package is missing extensions/.'
  [[ -x "$SCRIPT_DIR/verify-packaged-web-extensions.sh" ]] || fail 'Packaged web-extension verifier is missing or not executable.'
  "$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$RESOURCE_DIRECTORY"
  pass 'Staged Tauri server package replaces the fresh-checkout resource placeholder'
else
  [[ -f "$RESOURCE_PLACEHOLDER" ]] || fail 'Tauri server resource directory is missing both the fresh-checkout placeholder and a staged VS Code server package.'
  pass 'Tauri resource placeholder keeps fresh-checkout debug Rust tests buildable before server staging'
fi

grep -Fqx '!/resources/vscode-server-web/README-placeholder.txt' "$TAURI_ROOT/.gitignore" || fail 'Tauri resource placeholder is ignored by Git.'
pass 'Tauri resource placeholder remains Git-trackable for fresh checkouts'

python3 - "$TAURI_ROOT/.gitignore" "$SCRIPT_DIR/prepare-icons.sh" <<'PY'
from pathlib import Path
import sys

ignore = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
prepare = Path(sys.argv[2]).read_text(encoding="utf-8")
ignored_icons = [
    line for line in ignore
    if line.startswith("/icons/") and line.endswith((".png", ".icns", ".ico"))
]
assert not ignored_icons, f"Tauri bundle icons must be trackable by Git: {ignored_icons}"
assert 'cargo tauri icon ui/icon.svg' in prepare
assert all(name in prepare for name in ("32x32.png", "128x128.png", "128x128@2x.png", "icon.icns", "icon.ico"))
print("[PASS] Tauri icon generation and Git tracking")
PY

python3 - "$TAURI_ROOT/Cargo.toml" "$TAURI_ROOT/src" <<'PY'
from pathlib import Path
import re
import sys
cargo = Path(sys.argv[1]).read_text(encoding="utf-8")
rust_root = Path(sys.argv[2])
rust = "\n".join(path.read_text(encoding="utf-8") for path in sorted(rust_root.rglob("*.rs")))
app_source = (rust_root / "app.rs").read_text(encoding="utf-8")
startup_source = (rust_root / "app" / "startup.rs").read_text(encoding="utf-8")
lifecycle_source = (rust_root / "server" / "runtime" / "lifecycle.rs").read_text(encoding="utf-8")
app_lifecycle_source = (rust_root / "app" / "lifecycle.rs").read_text(encoding="utf-8")
process_source = (rust_root / "server" / "runtime" / "process.rs").read_text(encoding="utf-8")
bundle_source = (rust_root / "server" / "bundle.rs").read_text(encoding="utf-8")
server_source = (rust_root / "server" / "mod.rs").read_text(encoding="utf-8")
instance_source = (rust_root / "server" / "instance.rs").read_text(encoding="utf-8")
profile_source = (rust_root / "server" / "profile.rs").read_text(encoding="utf-8")
runtime_source = (rust_root / "server" / "runtime.rs").read_text(encoding="utf-8")
ownership_source = (rust_root / "server" / "runtime" / "ownership.rs").read_text(encoding="utf-8")
readiness_source = (rust_root / "server" / "runtime" / "readiness.rs").read_text(encoding="utf-8")

def has_test_only_crate_struct(source, struct_name):
    pattern = (
        r"#\[cfg\(test\)\]\s*"
        r"(?:#\[[^\]]+\]\s*)*"
        rf"pub\(crate\)\s+struct\s+{re.escape(struct_name)}\b"
    )
    return re.search(pattern, source) is not None


matcher_fixture_with_derive = has_test_only_crate_struct(
    "#[cfg(test)]\n#[derive(Debug, Clone)]\npub(crate) struct Fixture;",
    "Fixture",
)
matcher_fixture_rejects_production_struct = not has_test_only_crate_struct(
    "pub(crate) struct Fixture;",
    "Fixture",
)

checks = {
    "tauri-plugin-dialog dependency": 'tauri-plugin-dialog = "2"' in cargo,
    "dialog plugin registration": '.plugin(tauri_plugin_dialog::init())' in rust,
    "Tauri REH process enables scoped notification IPC CSP sources": '.env("VSCODE_TAURI_ENABLE_IPC_CSP", "1")' in rust,
    "external URL and native-menubar invoke handlers": all(symbol in rust for symbol in ('crate::commands::external_url::open_external_url', 'crate::commands::native_menu::sync_native_menubar')) and '.invoke_handler(tauri::generate_handler![' in rust,
    "validated external URL command": 'fn open_external_url' in rust and 'unsupported external URL scheme' in rust,
    "macOS default URL handler": 'Command::new("/usr/bin/open")' in rust,
    "active Workbench origin protected": 'refusing to open the active Workbench origin externally' in rust,
    "native Open File picker": '.pick_file(' in rust,
    "native folder picker": '.pick_folder(' in rust,
    "native workspace picker": '.add_filter("VS Code Workspace"' in rust and '"code-workspace"' in rust,
    "Finder Opened event handler": 'RunEvent::Opened { urls }' in rust,
    "Dock reopen lifecycle": 'RunEvent::Reopen { .. }' in rust and 'window.set_focus()' in rust,
    "close-window hides macOS app": 'api.prevent_close()' in rust and 'window.hide()' in rust,
    "native drag-drop handler": 'WindowEvent::DragDrop(DragDropEvent::Drop' in rust and 'open_paths_or_queue(app_handle, paths)' in rust,
    "file opens through VS Code Web payload": 'append_pair("payload", &payload)' in rust and '"openFile"' in rust and 'vscode-remote' in rust,
    "Finder multi-file payload support": 'let files: Vec<&PathBuf>' in rust and 'for file in &files' in rust and 'finder_multi_file_payload_keeps_files_from_different_directories' in rust,
    "multi-file common parent context": 'finder_multi_file_payload_preserves_common_parent_context' in rust,
    "workspace query uses remote absolute path": '.append_pair("workspace", &workspace_path)' in rust and 'workspace_url_preserves_token_and_uses_workspace_query' in rust,
    "folder query uses remote absolute path": '.append_pair("folder", &folder_path)' in rust and 'folder_url_preserves_token_and_encodes_special_path_characters' in rust,
    "common-parent context uses remote absolute path": '.append_pair("folder", &parent_path)' in rust and 'finder_multi_file_payload_preserves_common_parent_context' in rust,
    "single-file payload parent uses remote path": 'let canonical_parent = fs::canonicalize(&parent)' in rust and 'let expected_parent = canonical_parent.to_string_lossy().into_owned()' in rust,
    "Finder folder query rejects file URI form": 'folder_query_uses_absolute_remote_path_not_file_uri' in rust and '!query.get("folder").unwrap().starts_with("file://")' in rust,
    "Finder workspace query rejects file URI form": '!query.get("workspace").unwrap().starts_with("file://")' in rust,
    "workspace wins mixed Finder open batch": 'workspace_is_preferred_in_a_mixed_finder_open_batch' in rust,
    "native menu keyboard accelerators": 'CmdOrCtrl+O' in rust and 'CmdOrCtrl+Alt+O' in rust and 'CmdOrCtrl+Alt+Shift+O' in rust and 'CmdOrCtrl+R' in rust,
    "notification plugin registered": 'tauri-plugin-notification = "2"' in cargo and '.plugin(tauri_plugin_notification::init())' in rust,
    "notification plugin MSRV": 'rust-version = "1.94"' in cargo,
    "notification test menu action": 'test-system-notification' in rust and 'api.sendNotification' in rust,
    "Finder startup opens are queued": 'pending_open_requests' in rust and 'pending_requests.into_iter().flatten()' in rust,
    "non-exhaustive Tauri WindowEvent pattern": 'RunEvent::WindowEvent { label, event, .. }' in rust,
    "no unused uuid import": 'use uuid::Uuid;' not in rust and 'uuid::Uuid::new_v4()' in rust,
    "JSON-safe file open payload": 'serde_json::to_string' in rust,
    "remote file URI reconstructed without illegal file-scheme mutation": 'format!("vscode-remote://{authority}{}", file_url.path())' in rust and '.set_scheme("vscode-remote")' not in rust,
    "IPv6 Workbench host remains bracketed in remote URI": "host.contains(':') && !host.starts_with('[')" in rust,
    "macOS canonical temp paths used in folder/workspace tests": 'let canonical_folder = fs::canonicalize(&folder)' in rust and 'let canonical_workspace = fs::canonicalize(&workspace)' in rust and 'let canonical_root = fs::canonicalize(&root)' in rust,
    "remote URI preserves encoded UTF-8 path test": 'Tauri%20Source%20Folder%20%C3%A7' in rust,
    "Workbench token preserved in base URL": 'connection-token-file' in rust,
    "stable Workbench origin port file": 'SERVER_PORT_FILE: &str = "server-port"' in rust,
    "shared REH connection token is persisted across server restarts": 'load_or_create_connection_token' in rust and 'CONNECTION_TOKEN_FILE' in rust and 'connection_token_is_stable_across_server_restarts' in rust,
    "persistent Workbench port selection": 'fn load_or_create_server_port' in rust and 'TcpListener::bind(("127.0.0.1", 0))' in rust,
    "server uses the persisted Workbench port": '.arg("--port")' in startup_source and '.arg(server_port.to_string())' in startup_source and '.arg("0")' not in startup_source,
    "port collision fails closed": 'refusing to change the browser origin' in rust,
    "stable port regression tests": 'workbench_server_port_is_allocated_once_and_reused' in rust and 'occupied_persisted_workbench_port_fails_without_rotating_origin' in rust and 'invalid_persisted_workbench_port_fails_closed' in rust,
    "shared REH output is file-backed and survives Tauri owner exit": '.stdout(Stdio::from(stdout_log))' in rust and '.stderr(Stdio::from(stderr_log))' in rust and 'Stdio::piped()' not in rust,
    "shared Workbench port gates server readiness": 'wait_for_tcp_listener(server_port, STARTUP_TIMEOUT)' in rust and 'read_persisted_server_port' in rust,
    "server bound marker parser regression tests remain": 'Server bound to ' in rust and 'parses_server_bound_port' in rust,
    "web UI URL marker parser regression tests remain": 'Web UI available at ' in rust and 'parses_web_ui_url_port' in rust,
    "unique startup log sessions": 'latest-session.txt' in rust and 'create_new(true)' in rust,
    "startup failure stops managed server": 'stop_managed_server(&app_handle)' in rust,
    "process group graceful shutdown": 'wait_for_process_group_exit' in rust and 'libc::SIGTERM' in rust and 'libc::SIGKILL' in rust,
    "independent Tauri windows hold distinct window leases": 'InstanceLease::acquire' in rust and 'INSTANCE_LEASE_FILE' in rust and 'has_live_other_instances' in rust and 'libc::flock' in rust,
    "all Tauri windows attach to one shared REH runtime lock and origin": 'RuntimeLock::acquire_without_recovery' in rust and 'ServerMode::Attached' in rust and 'wait_for_shared_server' in rust,
    "shared Workbench listener is verified against the recorded server process identity": 'verify_active_runtime_lock' in rust and 'process_group_has_workbench_server' in rust,
    "shared REH server data, logs, token and port are app-wide": 'app_data_dir.join("server-data")' in rust and 'app_data_dir.join("logs")' in rust and 'app_data_dir.join("connection-token")' in rust and 'load_or_create_server_port(app_data_dir)' in rust,
    "durable VS Code user data and extensions remain app-wide": 'app_data_dir.join("user-data")' in rust and 'app_data_dir.join("extensions")' in rust,
    "closing one window detaches shared REH while siblings remain": 'state.detach()' in rust and 'has_live_other_instances' in rust and 'ServerProcess::attached' in rust,
    "exiting window releases its lease before the sibling scan": 'lease.release()' in lifecycle_source and lifecycle_source.index('lease.release()') < lifecycle_source.index('acquire_if_last_live_instance(&app_data_dir'),
    "only committed app exit releases the window lease": 'shutdown_managed_server(app_handle)' in app_lifecycle_source and 'stop_managed_server(&app_handle)' in startup_source,
    "last-window shutdown holds the registry lock through REH stop": 'let _registry_guard' in lifecycle_source and 'New windows cannot register between the last-window check' in lifecycle_source,
    "successful server stop releases the shared runtime lock immediately": 'drop(guard.take())' in process_source and 'lock.mark_stopped()' in process_source,
    "last live window recovers and stops the shared REH process group": 'RuntimeLock::acquire(&lock_path)' in rust and 'recover_previous_session()' in rust and 'stop_managed_server' in rust,
    "legacy per-window REH orphans are recovered and active old windows are detected": 'recover_inactive_instance_runtimes' in rust and 'has_live_legacy_instance' in rust,
    "new-window payload rejects unknown keys and control characters": 'validate_initial_payload' in rust and 'new_window_payload_accepts_only_known_vs_code_window_metadata' in rust,
    "close-on-exec runtime lock descriptor": 'libc::FD_CLOEXEC' in rust,
    "runtime ownership metadata": 'runtime.lock' in rust and 'mark_starting' in rust and 'mark_running' in rust and 'mark_stopped' in rust,
    "spawn-to-PID crash window recovery": 'find_process_group_for_record' in rust and 'state=starting' in rust,
    "stale-session process identity verification": 'process_group_matches_record' in rust and 'server-main.js' in rust,
    "recorded launcher PID participates in recovery identity": 'process_pid == record.pid' in rust,
    "fail-closed stale process recovery": 'refusing to start another server against the same user data' in rust,
    "failed shutdown preserves Child ownership": 'fn stop_child_preserving_handle' in rust and 'return false;' in rust and '*child_guard = None;' in rust,
    "shutdown ownership regression test": 'failed_group_shutdown_retains_child_handle_for_retry' in rust,
    "launcher PID recovery regression test": 'recovery_matches_exact_running_launcher_pid_and_session' in rust,
    "launcher reaped during group wait": 'launcher.try_wait()' in rust,
    "exclusive shared REH lock unit test": 'runtime_lock_is_exclusive_and_released_on_drop' in rust,
    "multi-window lease and shared REH ownership regression test": 'new_tauri_windows_share_one_reh_runtime_and_hold_independent_window_leases' in rust and 'secondary_lease.release()' in rust,
    "New Window child processes are explicitly reaped": 'child.wait()' in rust and 'Could not reap a New Window Tauri application process' in rust,
    "attached Workbench window reuses the shared origin regression test": 'attached_tauri_window_reuses_the_shared_workbench_origin' in rust,
    "shared REH attachment validates runtime process ownership before reuse": 'shared_workbench_attachment_rejects_stopped_and_malformed_runtime_records' in rust and 'verify_active_runtime_lock' in rust,
    "corrupt lock fails closed test": 'malformed_runtime_lock_is_not_silently_overwritten' in rust,
    "Tauri profile has a one-time migration to restore built-in Chat": 'restore_tauri_chat_features(&user_data_dir)?' in rust and 'chat.disableAIFeatures' in rust,
    "one-time Chat profile migration preserves user changes": 'restores_chat_once_then_leaves_later_user_changes_untouched' in rust and 'preserves_comments_and_trailing_comma' in rust,
    "ServerProcess encapsulates runtime state": 'pub(crate) fn publish_workbench_url' in rust and 'pub(crate) fn workbench_url_or_queue' in rust and 'pub(crate) fn stop(&self)' in rust,
    "feature-owned Rust modules exist": all((rust_root / path).is_file() for path in ('app.rs','app/startup.rs','commands.rs','commands/window.rs','workspace.rs','server/mod.rs','server/instance.rs','server/bundle.rs','server/profile.rs','server/runtime.rs','server/runtime/ownership.rs','server/runtime/process.rs','server/runtime/readiness.rs','server/runtime/lifecycle.rs','commands/external_url.rs','commands/native_menu.rs','tests.rs')),
    "ServerProcess owns shared runtime attachment and detachment state": 'pub(crate) fn current_workbench_url' in rust and 'pub(crate) fn attached' in rust and 'pub(crate) fn detach' in rust,
    "app builder delegates setup to startup coordinator": "mod startup;" in app_source and ".setup(|app| startup::initialize(app))" in app_source,
    "startup coordinator exposes explicit preparation states": "enum StartupPreparation" in startup_source and "Ready(Box<StartupContext>)" in startup_source and "Handled" in startup_source and "StartupPreparation::Ready(Box::new(Self {" in startup_source and "StartupPreparation::Ready(context) => (*context).launch(app)" in startup_source,
    "startup coordinator uses the default Wry runtime expected by server APIs": "use tauri::{App, Manager, WebviewWindow};" in startup_source and "<R: Runtime>" not in startup_source,
    "startup coordinator contains no unresolved runtime generic": all(marker not in startup_source for marker in ("WebviewWindow<R>", "AppHandle<R>", "<R: Runtime>")),
    "startup context separates preparation from process launch": "struct StartupContext" in startup_source and "fn prepare(" in startup_source and "fn launch(" in startup_source,
    "app.rs remains a thin application composition root": len(app_source.splitlines()) <= 60,
    "shared REH output is file-backed and survives Tauri owner exit": '.stdout(Stdio::from(stdout_log))' in startup_source and '.stderr(Stdio::from(stderr_log))' in startup_source and 'Stdio::piped()' not in startup_source,
    "Unix process-group helpers are platform-gated": '#[cfg(unix)]\nuse super::lifecycle::wait_for_process_group_exit' in rust and '#[cfg(unix)]\nuse super::ownership::terminate_owned_process_group' in rust,
    "test-only struct matcher accepts derived cfg(test) facades and rejects unguarded production structs": matcher_fixture_with_derive and matcher_fixture_rejects_production_struct,
    "bundle validation data remains server-scoped with a test-only crate facade": 'pub(super) struct ServerBundleIdentity' in bundle_source and 'pub(super) fn validate_server_bundle_directory' in bundle_source and has_test_only_crate_struct(server_source, "ServerBundleIdentity") and '#[cfg(test)]\npub(crate) fn validate_server_bundle_directory' in server_source,
    "initial payload parser is server-scoped with a test-only crate facade": 'pub(super) fn parse_initial_payload' in instance_source and '#[cfg(test)]\npub(crate) fn parse_initial_payload' in server_source,
    "runtime ownership record and parser are runtime-scoped": 'pub(super) struct RuntimeRecord' in ownership_source and 'pub(super) fn parse_runtime_record' in ownership_source and has_test_only_crate_struct(runtime_source, "RuntimeRecord") and '#[cfg(test)]\npub(crate) fn parse_runtime_record' in runtime_source,
    "process identity matcher is exposed to crate tests only": 'pub(super) fn process_entry_matches_record' in ownership_source and '#[cfg(all(test, unix))]\npub(crate) fn process_entry_matches_record' in runtime_source,
    "child shutdown test helper is exposed to crate tests only": 'pub(super) fn stop_child_preserving_handle' in lifecycle_source and '#[cfg(test)]\npub(crate) fn stop_child_preserving_handle' in runtime_source,
    "readiness parsers are test-only and runtime-scoped": '#[cfg(test)]\npub(super) fn parse_listening_port' in readiness_source and '#[cfg(test)]\npub(super) fn parse_port_token' in readiness_source,
    "private file permission helper is limited to server descendants": 'pub(super) fn set_file_permissions_private' in profile_source,
    "process-group coordination helpers are runtime-scoped": 'pub(super) fn wait_for_process_group_exit' in lifecycle_source and 'pub(super) fn terminate_owned_process_group' in ownership_source,
    "Workbench URL observation accessor is test-only": '#[cfg(test)]\n    pub(crate) fn current_workbench_url' in process_source,
    "main.rs is a thin composition root": len((rust_root / 'main.rs').read_text(encoding='utf-8').splitlines()) <= 12,
}
for name, ok in checks.items():
    print(f"[{'PASS' if ok else 'FAIL'}] {name}")
if not all(checks.values()):
    raise SystemExit(1)
PY

[[ -x "$SCRIPT_DIR/build-web-runtime-macos-arm64.sh" ]] || fail 'Web runtime build script is missing or not executable'
pass 'Web runtime build script present'
[[ -x "$SCRIPT_DIR/diagnose-server-startup.sh" ]] || fail 'Server startup diagnostics script is missing or not executable'
pass 'Server startup diagnostics script present'
[[ -x "$SCRIPT_DIR/inspect-runtime-ownership.sh" ]] || fail 'Runtime ownership inspection script is missing or not executable'
pass 'Runtime ownership inspection script present'
[[ -x "$SCRIPT_DIR/verify-packaged-web-extensions.sh" ]] || fail 'Packaged web-extension verifier is missing or not executable'
pass 'Packaged web-extension verifier present'

python3 - "$SCRIPT_DIR/verify-packaged-web-extensions.sh" <<'PY'
import json
from pathlib import Path
import subprocess
import sys
import tempfile

verifier = Path(sys.argv[1])
with tempfile.TemporaryDirectory(prefix="tauri-web-extension-fixture-") as temp:
    server = Path(temp)
    extension = server / "extensions" / "fixture-browser-extension"
    browser_asset = extension / "dist" / "browser" / "extension.js"
    browser_asset.parent.mkdir(parents=True)
    browser_asset.write_text("// fixture browser entry\\n", encoding="utf-8")
    (extension / "package.json").write_text(
        json.dumps({"name": "fixture-browser-extension", "browser": "./dist/browser/extension"}),
        encoding="utf-8",
    )
    ts_dir = server / "extensions" / "typescript-language-features" / "dist" / "browser"
    ts_dir.joinpath("typescript").mkdir(parents=True)
    (ts_dir / "extension.js").write_text("// fixture TypeScript extension\\n", encoding="utf-8")
    (ts_dir / "typescript" / "tsserver.web.js").write_text("// fixture web tsserver\\n", encoding="utf-8")
    result = subprocess.run([str(verifier), str(server)], capture_output=True, text=True)
    print(result.stdout, end="")
    if result.stderr:
        print(result.stderr, file=sys.stderr, end="")
    if result.returncode != 0:
        raise SystemExit(result.returncode)
    if "Browser entrypoints checked: 1" not in result.stdout:
        raise SystemExit("Verifier fixture did not report its browser entrypoint count.")
print("[PASS] packaged web-extension verifier parses JSON manifests and resolves browser assets")
PY
[[ -x "$SCRIPT_DIR/register-macos-associations.sh" ]] || fail 'macOS Launch Services registration helper is missing or not executable'
pass 'macOS Launch Services registration helper present'

python3 "$SCRIPT_DIR/validate-workbench-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/verify-native-menubar-contract.py" "$REPO_ROOT"

python3 - "$REPO_ROOT/build/gulpfile.reh.ts" "$SCRIPT_DIR/build-web-runtime-macos-arm64.sh" "$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$SCRIPT_DIR/copy-server-bundle.sh" "$SHELL_ROOT/docs/ARCHITECTURE-MODULAR-RUST.md" "$REPO_ROOT/src/vs/workbench/contrib/chat/browser/chatSetup/chatSetupContributions.ts" "$REPO_ROOT/src/vs/base/common/product.ts" "$REPO_ROOT/src/vs/code/browser/workbench/workbench.ts" "$REPO_ROOT/src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts" "$SHELL_ROOT/workbench/tests/tauriWorkspaceNavigation.test.ts" <<'PY'
from pathlib import Path
import sys

gulp = Path(sys.argv[1]).read_text(encoding="utf-8")
build = Path(sys.argv[2]).read_text(encoding="utf-8")
verify = Path(sys.argv[3]).read_text(encoding="utf-8")
copy = Path(sys.argv[4]).read_text(encoding="utf-8")
architecture = Path(sys.argv[5]).read_text(encoding="utf-8")
chat_setup = Path(sys.argv[6]).read_text(encoding="utf-8")
product_types = Path(sys.argv[7]).read_text(encoding="utf-8")
workbench_entry = Path(sys.argv[8]).read_text(encoding="utf-8")
workspace_navigation = Path(sys.argv[9]).read_text(encoding="utf-8")
workspace_navigation_tests = Path(sys.argv[10]).read_text(encoding="utf-8")

architecture_boundaries = ("app/startup.rs", "server/instance.rs", "server/runtime.rs", "commands.rs", "commands/window.rs", "workspace.rs")
missing_architecture_boundaries = [path for path in architecture_boundaries if path not in architecture]

checks = {
    "Tauri REH build preserves upstream Copilot packaging": "VSCODE_TAURI_DISABLE_COPILOT" not in build,
    "upstream Gulp has no Tauri-specific Copilot transform": "tauriDisableCopilot" not in gulp and "github.copilot-chat" not in gulp,
    "browser verifier validates assets without Copilot exclusion policy": 'extensions / "copilot"' not in verify and '"defaultChatAgent"' not in verify and "github.copilot-chat" not in verify,
    "packaged browser verifier imports the JSON parser": "import json" in verify,
    "server staging preserves upstream Copilot files and metadata": 'extensions", "copilot"' not in copy and "defaultChatAgent" not in copy and "github.copilot-chat" not in copy,
    "Tauri build leaves built-in Chat metadata untouched": "VSCODE_TAURI_DISABLE_CHAT" not in build and "tauriDisableBuiltInChat" not in gulp,
    "Tauri REH build applies the scoped server CSP adapter": "apply-server-csp-integration.py" in build,
    "Tauri REH build applies server-distro auth activation ordering": "apply-server-distro-auth-activation.py" in build,
    "Tauri REH build refreshes Marketplace inventories after authentication": "apply-server-distro-marketplace-auth-refresh.py" in build,
    "architecture note lists feature boundaries": not missing_architecture_boundaries,
    "architecture note preserves upstream Chat and Agents feature behavior": 'built-in Chat, Agents' in architecture,
    "Tauri REH workspace provider uses token-preserving navigation": "buildTauriWorkspaceNavigationUrl" in workbench_entry and "__TAURI__" in workbench_entry,
    "Tauri workspace route decodes remote paths before URL encoding": "decodeURIComponent(this.encodeWorkspacePath" in workbench_entry,
    "Tauri empty/folder/workspace routes preserve unrelated query state": all(value in workspace_navigation for value in ("searchParams.delete(key)", "searchParams.set('ew'", "searchParams.set(route.kind", "searchParams.set('payload'")),
    "Tauri workspace navigation regression tests cover empty/folder/workspace": all(value in workspace_navigation_tests for value in ("Tauri close-workspace route", "Tauri folder route", "Tauri workspace route")),
}
failed = [name for name, ok in checks.items() if not ok]
for name, ok in checks.items():
    print(f"[{'PASS' if ok else 'FAIL'}] {name}")
if missing_architecture_boundaries:
    print("[INFO] Architecture note missing required module paths: " + ", ".join(missing_architecture_boundaries))
if failed:
    raise SystemExit(1)
PY

python3 - "$TAURI_ROOT/Cargo.toml" "$TAURI_ROOT/build.rs" "$TAURI_ROOT/tauri.conf.json" "$SCRIPT_DIR/verify-release-bundle.sh" "$TAURI_ROOT/src/server/bundle.rs" <<'PY'
import json
from pathlib import Path
import sys

cargo = Path(sys.argv[1]).read_text(encoding="utf-8")
build = Path(sys.argv[2]).read_text(encoding="utf-8")
config = json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))
release_verifier = Path(sys.argv[4]).read_text(encoding="utf-8")
bundle_validator = Path(sys.argv[5]).read_text(encoding="utf-8")

build_dependencies = cargo.split("[build-dependencies]", 1)[1].split("[dependencies]", 1)[0]
checks = {
    "build script can parse staged product metadata": 'serde_json = "1"' in build_dependencies,
    "release build requires staged product.json": 'if release' in build and 'release builds require a staged server package' in build,
    "build captures server commit and version": 'cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_COMMIT=' in build and 'cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_VERSION=' in build,
    "release build is restricted to macOS Apple Silicon": 'target_os != "macos" || target_arch != "aarch64"' in build,
    "release build verifies Node arm64 architecture": 'require_architecture(&node, "arm64")' in build,
    "build rejects missing server entrypoint": 'server-main.js is missing' in build,
    "build and runtime package validators preserve upstream Copilot behavior": all(token not in build and token not in bundle_validator for token in ("defaultChatAgent", "github.copilot-chat", "builtInExtensionsEnabledWithAutoUpdates", "trustedExtensionAuthAccess")),
    "runtime compares package commit and version": 'EXPECTED_SERVER_COMMIT' in bundle_validator and 'EXPECTED_SERVER_VERSION' in bundle_validator and 'server commit mismatch' in bundle_validator and 'server version mismatch' in bundle_validator,
    "runtime verifies launcher and Node executables": 'require_server_executable(&directory.join("bin").join(SERVER_EXECUTABLE))' in bundle_validator and 'require_server_executable(&directory.join("node"))' in bundle_validator,
    "release runtime rejects external server override": 'VSCODE_TAURI_SERVER_DIR is disabled in production' in bundle_validator,
    "release runtime selects app resource directory": 'handle.path().resource_dir()' in bundle_validator and '.join("resources")' in bundle_validator and '.join(SERVER_DIRECTORY_NAME)' in bundle_validator,
    "release runtime prevents resource path escape": 'canonical_packaged.starts_with(&canonical_resource_dir)' in bundle_validator,
    "release resource path is included by Tauri bundle": 'resources/vscode-server-web/' in config["bundle"]["resources"],
    "release bundle verifier checks app and Node architectures": 'check_arm64 "$APP_BINARY"' in release_verifier and 'check_arm64 "$APP_SERVER_DIR/node"' in release_verifier,
    "release verifier applies executable-bit checks only to launcher and Node": 'required_executables = [' in release_verifier and 'server / "bin" / "code-server-oss"' in release_verifier and 'server / "node"' in release_verifier,
    "release verifier checks server-main.js as a regular file": 'required_files = [' in release_verifier and 'server / "out" / "server-main.js"' in release_verifier and 'if not path.is_file()' in release_verifier,
    "release bundle verifier compares staged and packaged identities": 'source["commit"], source["version"]' in release_verifier and 'packaged["commit"], packaged["version"]' in release_verifier,
    "release bundle verifier reuses browser extension checks": 'verify-packaged-web-extensions.sh' in release_verifier,
}
failed = [name for name, ok in checks.items() if not ok]
for name, ok in checks.items():
    print(f"[{'PASS' if ok else 'FAIL'}] {name}")
if failed:
    raise SystemExit(1)
PY

python3 "$SCRIPT_DIR/verify-release-workflow-contract.py" "$SCRIPT_DIR/verify-macos-release-artifacts.py" "$SCRIPT_DIR/notarize-macos-release-dmg.py" "$SCRIPT_DIR/validate-all-macos-no-skip.sh" "$SCRIPT_DIR/validate-overlay.sh"

pass 'Overlay static validation complete'
echo 'NOTE: This does not compile Rust or the VS Code TypeScript bundle. Run the operator acceptance steps on macOS.'

