#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SHELL_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
TAURI_ROOT="$SHELL_ROOT/src-tauri"
REPO_ROOT="$(cd "$SHELL_ROOT/.." && pwd)"
PATCH_ROOT="$REPO_ROOT/patches"

fail() { echo "[FAIL] $*" >&2; exit 1; }
pass() { echo "[PASS] $*"; }

command -v python3 >/dev/null 2>&1 || fail 'python3 is required'

for script in "$SCRIPT_DIR"/*.sh; do
  [[ -x "$script" ]] || fail "Shell script is not executable: $script"
  bash -n "$script" || fail "Shell syntax: $script"
done
pass 'Shell script syntax and executable permissions'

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

RESOURCE_PLACEHOLDER="$TAURI_ROOT/resources/vscode-server-web/README-placeholder.txt"
[[ -f "$RESOURCE_PLACEHOLDER" ]] || fail 'Tauri server resource directory placeholder is missing; fresh-checkout cargo test cannot start.'
grep -Fqx '!/resources/vscode-server-web/README-placeholder.txt' "$TAURI_ROOT/.gitignore" || fail 'Tauri resource placeholder is ignored by Git.'
pass 'Tauri resource directory placeholder keeps debug Rust tests buildable before server staging'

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
import sys
cargo = Path(sys.argv[1]).read_text(encoding="utf-8")
rust_root = Path(sys.argv[2])
rust = "\n".join(path.read_text(encoding="utf-8") for path in sorted(rust_root.rglob("*.rs")))
checks = {
    "tauri-plugin-dialog dependency": 'tauri-plugin-dialog = "2"' in cargo,
    "dialog plugin registration": '.plugin(tauri_plugin_dialog::init())' in rust,
    "external URL and native-menubar invoke handlers": 'generate_handler![open_external_url, sync_native_menubar]' in rust,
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
    "persistent Workbench port selection": 'fn load_or_create_server_port' in rust and 'TcpListener::bind(("127.0.0.1", 0))' in rust,
    "server no longer requests a fresh port every launch": '.arg("--port")\n                .arg(server_port.to_string())' in rust and '.arg("--port")\n                .arg("0")' not in rust,
    "port collision fails closed": 'refusing to change the browser origin' in rust,
    "stable port regression tests": 'workbench_server_port_is_allocated_once_and_reused' in rust and 'occupied_persisted_workbench_port_fails_without_rotating_origin' in rust and 'invalid_persisted_workbench_port_fails_closed' in rust,
    "stdout and stderr share ready detection": 'stream_server_output("stdout"' in rust and 'stream_server_output("stderr"' in rust,
    "server bound marker parser": 'Server bound to ' in rust,
    "web UI URL marker parser": 'Web UI available at ' in rust,
    "unique startup log sessions": 'latest-session.txt' in rust and 'create_new(true)' in rust,
    "startup failure stops managed server": 'stop_managed_server(&app_handle)' in rust,
    "process group graceful shutdown": 'wait_for_process_group_exit' in rust and 'libc::SIGTERM' in rust and 'libc::SIGKILL' in rust,
    "single-instance advisory lock": 'libc::flock' in rust and 'libc::LOCK_EX' in rust and 'libc::LOCK_NB' in rust,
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
    "exclusive lock unit test": 'runtime_lock_is_exclusive_and_released_on_drop' in rust,
    "corrupt lock fails closed test": 'malformed_runtime_lock_is_not_silently_overwritten' in rust,
    "Tauri profile has a one-time migration to restore built-in Chat": 'restore_tauri_chat_features(&user_data_dir)?' in rust and 'chat.disableAIFeatures' in rust,
    "one-time Chat profile migration preserves user changes": 'restores_chat_once_then_leaves_later_user_changes_untouched' in rust and 'preserves_comments_and_trailing_comma' in rust,
    "ServerProcess encapsulates runtime state": 'pub(crate) fn publish_workbench_url' in rust and 'pub(crate) fn workbench_url_or_queue' in rust and 'pub(crate) fn stop(&self)' in rust,
    "feature-owned Rust modules exist": all((rust_root / path).is_file() for path in ('app.rs','commands.rs','workspace.rs','server/mod.rs','server/bundle.rs','server/profile.rs','server/runtime.rs','server/runtime/ownership.rs','server/runtime/process.rs','server/runtime/readiness.rs','server/runtime/lifecycle.rs','commands/external_url.rs','commands/native_menu.rs','tests.rs')),
    "ServerProcess owns its external URL and readiness accessors": 'pub(crate) fn current_workbench_url' in rust and 'pub(crate) fn try_wait' in rust,
    "runtime stream output is exported across module boundary": 'pub(crate) fn stream_server_output' in rust,
    "Unix process-group helpers are platform-gated": '#[cfg(unix)]\nuse super::lifecycle::wait_for_process_group_exit' in rust and '#[cfg(unix)]\nuse super::ownership::terminate_owned_process_group' in rust,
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
[[ -x "$SCRIPT_DIR/register-macos-associations.sh" ]] || fail 'macOS Launch Services registration helper is missing or not executable'
pass 'macOS Launch Services registration helper present'

python3 - "$(cd "$SHELL_ROOT/.." && pwd)/patches/apply-workbench-integration.py" <<'PY'
import ast, hashlib, pathlib, subprocess, sys, tempfile
patch = pathlib.Path(sys.argv[1])
ast.parse(patch.read_text(encoding="utf-8"))
print("[PASS] Workbench integration patch script syntax")

with tempfile.TemporaryDirectory(prefix="tauri-workbench-patch-") as temp:
    root = pathlib.Path(temp)
    files = root / "src/vs/workbench/services/dialogs/browser"
    window = root / "src/vs/workbench/browser/window.ts"
    files.mkdir(parents=True)
    window.parent.mkdir(parents=True)
    (files / "fileDialogService.ts").write_text("""import { FileFilter } from '../../../../platform/dialogs/common/dialogs.js';
import { basename } from '../../../../base/common/resources.js';
export class FileDialogService {
async pickFileFolderAndOpen(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
protected override addFileSchemaIfNeeded(schema: string, isFolder: boolean) { return []; }
async pickFileAndOpen(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
async pickFolderAndOpen(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
async pickWorkspaceAndOpen(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
async pickFileToSave(defaultUri: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
private getFilePickerTypes(filters?: FileFilter[]) { return basename('x'); }
async showSaveDialog(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
async showOpenDialog(options: any) { const schema = 'file'; if (this.shouldUseSimplified(schema)) {} }
protected getFilePickerWindow() { return window; }
private shouldUseSimplified(schema: string) { return true; }
}
""", encoding="utf-8")
    (files / "abstractFileDialogService.ts").write_text(
        "export class AbstractFileDialogService { constructor(@IPathService private readonly pathService: IPathService) {} }\n",
        encoding="utf-8")
    window.write_text("""class URLService {
setup() { this.openerService.setDefaultExternalOpener({
openExternal: async (href: string) => {
    let isAllowedOpener = false;
    return false;
}
}); }
private setupOpenHandlers(): void {
}
}
""", encoding="utf-8")
    subprocess.run([sys.executable, str(patch), str(root)], check=True, capture_output=True, text=True)
    paths = [files / "fileDialogService.ts", files / "abstractFileDialogService.ts", window]
    first_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in paths]
    patched = [path.read_text(encoding="utf-8") for path in paths]
    assert "TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13" in patched[0]
    assert "pickNativeResources" in patched[0]
    assert "TAURI_EXTERNAL_URL_BRIDGE_V0_0_13" in patched[2]
    assert "open_external_url" in patched[2]
    assert "TAURI_NATIVE_NOTIFICATION_BRIDGE_V0_0_15" not in patched[2]
    assert "TauriWorkbenchNotification" not in patched[2]
    subprocess.run([sys.executable, str(patch), str(root)], check=True, capture_output=True, text=True)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in paths]
    assert first_hashes == second_hashes, "Workbench patch is not idempotent"
print("[PASS] Workbench native dialog / URL patch fixture and idempotence")
PY

python3 "$PATCH_ROOT/validate-v0.0.20.py" || fail 'v0.0.20 MenuRegistry/Rust test-scope/README static validation failed'
python3 "$PATCH_ROOT/validate-v0.0.21.py" || fail 'v0.0.21 native menu actionToken serde regression validation failed'
python3 "$PATCH_ROOT/validate-v0.0.22.py" || fail 'v0.0.22 debug Web Inspector menu integration validation failed'
python3 "$PATCH_ROOT/validate-v0.0.23.py" || fail 'v0.0.23 native menu event ACL validation failed'
python3 "$PATCH_ROOT/validate-v0.0.24.py" || fail 'v0.0.24 native menu accelerator API validation failed'
python3 "$PATCH_ROOT/validate-v0.0.25.py" || fail 'v0.0.25 server bundle identity validation failed'

python3 - "$REPO_ROOT/build/gulpfile.reh.ts" "$SCRIPT_DIR/build-web-runtime-macos-arm64.sh" "$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$SCRIPT_DIR/copy-server-bundle.sh" "$SHELL_ROOT/docs/ARCHITECTURE-MODULAR-RUST.md" "$REPO_ROOT/src/vs/workbench/contrib/chat/browser/chatSetup/chatSetupContributions.ts" "$REPO_ROOT/src/vs/base/common/product.ts" "$REPO_ROOT/src/vs/code/browser/workbench/workbench.ts" "$REPO_ROOT/src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts" "$REPO_ROOT/src/vs/workbench/services/host/test/browser/browserHostService.test.ts" <<'PY'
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

checks = {
    "Tauri build opts into Copilot exclusion": "export VSCODE_TAURI_DISABLE_COPILOT=1" in build,
    "Tauri build leaves built-in Chat metadata untouched": "VSCODE_TAURI_DISABLE_CHAT" not in build and "tauriDisableBuiltInChat" not in gulp,
    "REH packaging excludes only the Copilot workspace extension": "tauriDisableCopilot && extensionName === 'copilot'" in gulp,
    "Tauri package removes default chat agent metadata": "delete json.defaultChatAgent" in gulp,
    "Tauri package removes Copilot Chat auth trust grants": "trustedExtensionAuthAccess" in gulp and "github.copilot-chat" in gulp,
    "packaged extension verifier rejects Copilot folder": 'extensions / "copilot"' in verify,
    "packaged extension verifier rejects defaultChatAgent": '"defaultChatAgent" in product' in verify,
    "packaged extension verifier rejects Copilot Chat auth trust": '"trustedExtensionAuthAccess"' in verify and 'github.copilot-chat' in verify,
    "server staging validates Copilot policy before copying": 'Source package excludes Copilot Chat' in copy and 'trustedExtensionAuthAccess' in copy,
    "architecture note lists feature boundaries": all(name in architecture for name in ('server/runtime.rs','commands.rs','workspace.rs')),
    "architecture note preserves upstream Chat and Agents feature behavior": 'built-in Chat, Agents' in architecture,
    "Tauri REH workspace provider uses token-preserving navigation": "buildTauriWorkspaceNavigationUrl" in workbench_entry and "__TAURI__" in workbench_entry,
    "Tauri workspace route decodes remote paths before URL encoding": "decodeURIComponent(this.encodeWorkspacePath" in workbench_entry,
    "Tauri empty/folder/workspace routes preserve unrelated query state": all(value in workspace_navigation for value in ("searchParams.delete(key)", "searchParams.set('ew'", "searchParams.set(route.kind", "searchParams.set('payload'")),
    "Tauri workspace navigation regression tests cover empty/folder/workspace": all(value in workspace_navigation_tests for value in ("Tauri close-workspace route", "Tauri folder route", "Tauri workspace route")),
}
failed = [name for name, ok in checks.items() if not ok]
for name, ok in checks.items():
    print(f"[{'PASS' if ok else 'FAIL'}] {name}")
if failed:
    raise SystemExit(1)
PY

python3 - "$TAURI_ROOT/Cargo.toml" "$TAURI_ROOT/build.rs" "$TAURI_ROOT/src/main.rs" "$TAURI_ROOT/tauri.conf.json" "$SCRIPT_DIR/verify-release-bundle.sh" <<'PY'
import json
from pathlib import Path
import sys

cargo = Path(sys.argv[1]).read_text(encoding="utf-8")
build = Path(sys.argv[2]).read_text(encoding="utf-8")
rust = Path(sys.argv[3]).read_text(encoding="utf-8")
config = json.loads(Path(sys.argv[4]).read_text(encoding="utf-8"))
release_verifier = Path(sys.argv[5]).read_text(encoding="utf-8")

build_dependencies = cargo.split("[build-dependencies]", 1)[1].split("[dependencies]", 1)[0]
checks = {
    "build script can parse staged product metadata": 'serde_json = "1"' in build_dependencies,
    "release build requires staged product.json": 'if release' in build and 'release builds require a staged server package' in build,
    "build captures server commit and version": 'cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_COMMIT=' in build and 'cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_VERSION=' in build,
    "release build is restricted to macOS Apple Silicon": 'target_os != "macos" || target_arch != "aarch64"' in build,
    "release build verifies Node arm64 architecture": 'require_architecture(&node, "arm64")' in build,
    "build rejects missing server entrypoint": 'server-main.js is missing' in build,
    "build rejects bundled Copilot Chat": 'GitHub Copilot Chat must not be bundled' in build,
    "runtime compares package commit and version": 'EXPECTED_SERVER_COMMIT' in rust and 'EXPECTED_SERVER_VERSION' in rust and 'server commit mismatch' in rust and 'server version mismatch' in rust,
    "runtime verifies launcher and Node executables": 'require_server_executable(&directory.join("bin").join(SERVER_EXECUTABLE))' in rust and 'require_server_executable(&directory.join("node"))' in rust,
    "release runtime rejects external server override": 'VSCODE_TAURI_SERVER_DIR is disabled in production' in rust,
    "release runtime selects app resource directory": 'handle.path().resource_dir()' in rust and '.join("resources")' in rust and '.join(SERVER_DIRECTORY_NAME)' in rust,
    "release runtime prevents resource path escape": 'canonical_packaged.starts_with(&canonical_resource_dir)' in rust,
    "runtime rejects default Copilot metadata": 'product.get("defaultChatAgent").is_some()' in rust,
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

pass 'Overlay static validation complete'
echo 'NOTE: This does not compile Rust or the VS Code TypeScript bundle. Run the operator acceptance steps on macOS.'

