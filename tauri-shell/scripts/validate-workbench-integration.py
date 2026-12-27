#!/usr/bin/env python3
"""Validate Tauri Workbench patch assets, current upstream anchors and native-menu IPC."""
from __future__ import annotations
import ast, hashlib, json, re, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
SHELL = ROOT / "tauri-shell"
SCRIPTS = SHELL / "scripts"
DIALOG_PATCHER = SCRIPTS / "apply-workbench-integration.py"
MENU_PATCHER = SCRIPTS / "apply-menubar-integration.py"
CSP_PATCHER = SCRIPTS / "apply-server-csp-integration.py"
AUTH_PATCHER = SCRIPTS / "apply-server-distro-auth-activation.py"
MARKETPLACE_AUTH_PATCHER = SCRIPTS / "apply-server-distro-marketplace-auth-refresh.py"
WORKBENCH_NAVIGATION_PATCHER = SCRIPTS / "apply-tauri-workbench-navigation.py"
WORKBENCH_STARTUP_PATCHER = SCRIPTS / "apply-tauri-workbench-startup-diagnostics.py"
KEYCHAIN_SECRET_STORAGE_PATCHER = SCRIPTS / "apply-tauri-keychain-secret-storage.py"
REMOTE_AGENT_HOST_SOURCE = ROOT / "src/vs/workbench/contrib/chat/browser/remoteAgentHost/remoteAgentHostChatContribution.ts"
MARKETPLACE_INSTALL_PROVIDER_TEST = ROOT / "src/vs/workbench/contrib/chat/test/browser/agentSessions/agentHost/agentHostCustomizationMarketplaceInstallProvider.test.ts"
DEFAULT_ACCOUNT_SOURCE = ROOT / "src/vs/workbench/services/accounts/browser/defaultAccount.ts"
MENU_SOURCE = SHELL / "workbench" / "tauriNativeMenu.ts"
SERVER_WEB_CLIENT = ROOT / "src/vs/server/node/webClientServer.ts"

def check(label: str, ok: bool) -> None:
    print(f"[{'PASS' if ok else 'FAIL'}] {label}")
    if not ok:
        raise SystemExit(1)

def run_patcher(script: Path, checkout: Path) -> None:
    result = subprocess.run(
        [sys.executable, str(script), str(checkout)],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise SystemExit(
            f"[FAIL] {script.name} exited with status {result.returncode}.\n"
            f"stdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    if result.stdout:
        print(result.stdout, end="" if result.stdout.endswith("\n") else "\n")


for path in (DIALOG_PATCHER, MENU_PATCHER, CSP_PATCHER, AUTH_PATCHER, MARKETPLACE_AUTH_PATCHER, WORKBENCH_NAVIGATION_PATCHER, WORKBENCH_STARTUP_PATCHER, KEYCHAIN_SECRET_STORAGE_PATCHER):
    ast.parse(path.read_text(encoding="utf-8"))
check("Workbench patcher Python syntax", True)

# Accept either pristine upstream sources or sources already patched by this
# idempotent Tauri build adapter.
file_dialog = (ROOT / "src/vs/workbench/services/dialogs/browser/fileDialogService.ts").read_text(encoding="utf-8")
abstract_dialog = (ROOT / "src/vs/workbench/services/dialogs/browser/abstractFileDialogService.ts").read_text(encoding="utf-8")
window_ts = (ROOT / "src/vs/workbench/browser/window.ts").read_text(encoding="utf-8")
web_entry = (ROOT / "src/vs/workbench/workbench.web.main.ts").read_text(encoding="utf-8")

dialog_import_ok = (
    file_dialog.count("import { basename } from '../../../../base/common/resources.js';") == 1
    or ("TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13" in file_dialog
        and "import * as resources from '../../../../base/common/resources.js';" in file_dialog)
)
check("native dialog patcher resource import anchor matches current or patched source", dialog_import_ok)
check("native dialog path-service visibility is compatible",
      "@IPathService private readonly pathService: IPathService" in abstract_dialog
      or "@IPathService protected readonly pathService: IPathService" in abstract_dialog)
dialog_methods = (
    "pickFileFolderAndOpen", "pickFileAndOpen", "pickFolderAndOpen",
    "pickWorkspaceAndOpen", "pickFileToSave", "showSaveDialog", "showOpenDialog"
)
check("native dialog patcher method anchors match current fork",
      all(file_dialog.count(f"async {name}(") == 1 for name in dialog_methods))
external_anchor = re.compile(r"openExternal: async \(href: string\) => \{\r?\n[ \t]*let isAllowedOpener = false;")
check("external URL bridge is either patchable or already applied",
      len(external_anchor.findall(window_ts)) == 1
      or ("TAURI_EXTERNAL_URL_BRIDGE_V0_0_13" in window_ts and "open_external_url" in window_ts))
if "TAURI_EXTERNAL_URL_BRIDGE_V0_0_13" in window_ts:
    bridge_start = window_ts.index("TAURI_EXTERNAL_URL_BRIDGE_V0_0_13")
    bridge_end = window_ts.index("let isAllowedOpener = false;", bridge_start)
    external_url_bridge = window_ts[bridge_start:bridge_end]
    opener_boolean_contract = external_url_bridge.count("return true;") == 2
else:
    opener_boolean_contract = True
check("Tauri external URL bridge returns handled status for both intercepted URL paths",
      opener_boolean_contract)

remote_agent_host_source = REMOTE_AGENT_HOST_SOURCE.read_text(encoding="utf-8")
check("Remote Agent Host Marketplace provider supplies the optional authentication-change argument",
      "\t\t\t\t\t},\n\t\t\t\t\tundefined,\n\t\t\t\t))" in remote_agent_host_source)
marketplace_install_provider_test = MARKETPLACE_INSTALL_PROVIDER_TEST.read_text(encoding="utf-8")
check("Marketplace provider constructor test supplies the optional authentication-change argument",
      "options.target,\n\t\tundefined,\n\t\tagentHostService," in marketplace_install_provider_test)

check("native MenuRegistry import anchor remains available",
      web_entry.count("import './services/url/browser/urlService.js';") == 1
      and web_entry.count("import './browser/tauriNativeMenu.js';") <= 1)

web_client_server = SERVER_WEB_CLIENT.read_text(encoding="utf-8")
check("REH server CSP exposes the current Workbench connect-src patch anchor",
      "createWorkbenchContentSecurityPolicy" in web_client_server
      and "connect-src" in web_client_server
      and "ws: wss: https:" in web_client_server)

default_account_source = DEFAULT_ACCOUNT_SOURCE.read_text(encoding="utf-8")
auth_source_prerequisites = (
    "import { isWeb } from '../../../../base/common/platform.js';" in default_account_source
    and "@IProductService private readonly productService: IProductService" in default_account_source
    and ("TAURI_SERVER_DISTRO_AUTH_ACTIVATION_V0_0_57" in default_account_source
         or "getSessions(provider.id, undefined, {}, true)" in default_account_source)
)
check("server-distro auth activation source has the expected upstream anchor or overlay marker",
      auth_source_prerequisites)

menu_ts = MENU_SOURCE.read_text(encoding="utf-8")
menu_contract = [
    "TAURI_NATIVE_MENUBAR_V0_0_19", "MenuRegistry.appendMenuItem",
    "MenuRegistry.onDidChangeMenu", "IMenuService", "emitEventsForSubmenuChanges: true",
    "menu.getActions()", "action.run()", "getElectronMenuAccelerator()",
    "onDidUpdateKeybindings", "private syncInFlight = false", "private syncPending = false",
    "if (this.syncInFlight)", "const activeTokens = new Set(callbacks.keys())",
    "++this.actionTokenCounter", "MenuId.MenubarFileMenu", "MenuId.MenubarEditMenu",
    "MenuId.MenubarSelectionMenu", "MenuId.MenubarViewMenu", "MenuId.MenubarGoMenu",
    "MenuId.MenubarDebugMenu", "MenuId.MenubarTerminalMenu", "MenuId.MenubarHelpMenu",
    "MenuId.MenubarPreferencesMenu", "GITHUB_LATEST_RELEASE", "GITHUB_ALL_RELEASES",
]
missing = [token for token in menu_contract if token not in menu_ts]
check("MenuRegistry bridge covers resolved menus, context updates and action dispatch",
      not missing and "getElectronAccelerator()" not in menu_ts)
check("MenuRegistry bridge excludes multi-stroke native accelerators",
      "!resolvedKeybinding.hasMultipleChords()" in menu_ts)
check("native menu action serialization tolerates unsupported accelerators",
      "Could not resolve native accelerator" in menu_ts and "catch (error)" in menu_ts
      and "...(accelerator ? { accelerator } : {})" in menu_ts)

with tempfile.TemporaryDirectory(prefix="tauri-workbench-dialog-fixture-") as temp:
    root = Path(temp)
    dialogs = root / "src/vs/workbench/services/dialogs/browser"
    window = root / "src/vs/workbench/browser/window.ts"
    dialogs.mkdir(parents=True)
    window.parent.mkdir(parents=True)
    (dialogs / "fileDialogService.ts").write_text("""import { FileFilter } from '../../../../platform/dialogs/common/dialogs.js';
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
    (dialogs / "abstractFileDialogService.ts").write_text(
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
    run_patcher(DIALOG_PATCHER, root)
    generated = [dialogs / "fileDialogService.ts", dialogs / "abstractFileDialogService.ts", window]
    first_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in generated]
    patched = [path.read_text(encoding="utf-8") for path in generated]
    check("native file/folder/save dialog fixture receives Tauri bridge",
          "TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13" in patched[0]
          and "pickNativeResources" in patched[0]
          and "protected readonly pathService" in patched[1])
    external_bridge = patched[2].split("TAURI_EXTERNAL_URL_BRIDGE_V0_0_13", 1)[1].split("let isAllowedOpener = false;", 1)[0]
    check("external URL fixture receives validated native command bridge and boolean handled results",
          "TAURI_EXTERNAL_URL_BRIDGE_V0_0_13" in patched[2]
          and "open_external_url" in patched[2]
          and external_bridge.count("return true;") == 2)
    check("notification Web API remains owned by Tauri plugin",
          "TAURI_NATIVE_NOTIFICATION_BRIDGE_V0_0_15" not in patched[2]
          and "TauriWorkbenchNotification" not in patched[2])
    run_patcher(DIALOG_PATCHER, root)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in generated]
    check("native dialog and external URL patch is idempotent", first_hashes == second_hashes)

    # Simulate a checkout that already has the v0.0.13 bridge with the old
    # bare returns; applying the patcher again must repair that source in place.
    stale_window = window.read_text(encoding="utf-8")
    stale_window, stale_assign = re.subn(
        r"(mainWindow\.location\.assign\(externalUrl\.href\);\r?\n[ \t]*)return true;",
        r"\1return;",
        stale_window,
        count=1,
    )
    stale_window, stale_invoke = re.subn(
        r"(console\.error\('\[Code - OSS Tauri\] Could not open external URL:', error\);\r?\n[ \t]*}\r?\n[ \t]*)return true;",
        r"\1return;",
        stale_window,
        count=1,
    )
    check("fixture recreates the previously applied external URL bridge with bare returns",
          stale_assign == 1 and stale_invoke == 1)
    window.write_text(stale_window, encoding="utf-8")
    run_patcher(DIALOG_PATCHER, root)
    repaired_bridge = window.read_text(encoding="utf-8").split("TAURI_EXTERNAL_URL_BRIDGE_V0_0_13", 1)[1].split("let isAllowedOpener = false;", 1)[0]
    check("existing external URL bridge is normalized to boolean handled results",
          repaired_bridge.count("return true;") == 2)
    repaired_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in generated]
    run_patcher(DIALOG_PATCHER, root)
    check("normalized pre-existing external URL bridge remains idempotent",
          repaired_hashes == [hashlib.sha256(path.read_bytes()).hexdigest() for path in generated])

with tempfile.TemporaryDirectory(prefix="tauri-server-csp-fixture-") as temp:
    root = Path(temp)
    source = root / "src/vs/server/node/webClientServer.ts"
    source.parent.mkdir(parents=True)
    source.write_text(
        "export const csp = [\n"
        "\t\t'connect-src \\'self\\' ws: wss: https:;',\n"
        "].join(' ');\n",
        encoding="utf-8",
    )
    run_patcher(CSP_PATCHER, root)
    patched = source.read_text(encoding="utf-8")
    check("Tauri REH CSP fixture adds IPC endpoints behind the dedicated environment flag",
          "TAURI_IPC_CSP_BRIDGE_V0_0_56" in patched
          and "process.env.VSCODE_TAURI_ENABLE_IPC_CSP === '1'" in patched
          and "ipc: http://ipc.localhost" in patched)
    first_hash = hashlib.sha256(source.read_bytes()).hexdigest()
    run_patcher(CSP_PATCHER, root)
    check("Tauri REH CSP patch is idempotent",
          hashlib.sha256(source.read_bytes()).hexdigest() == first_hash)

with tempfile.TemporaryDirectory(prefix="tauri-server-distro-auth-fixture-") as temp:
    root = Path(temp)
    source = root / "src/vs/workbench/services/accounts/browser/defaultAccount.ts"
    source.parent.mkdir(parents=True)
    source.write_text(
        "import { isWeb } from '../../../../base/common/platform.js';\n"
        "class DefaultAccountProvider {\n"
        "    constructor(@IProductService private readonly productService: IProductService) {}\n"
        "    whenDefaultAccountAuthenticationProviderAvailable() {\n"
        + "\t" * 4 + "if (this.environmentService.remoteAuthority) {\n"
        + "\t" * 5 + "void this.authenticationService.getSessions(provider.id, undefined, {}, true);\n"
        + "\t" * 4 + "}\n"
        + "    }\n"
        + "}\n",
        encoding="utf-8",
    )
    run_patcher(AUTH_PATCHER, root)
    patched = source.read_text(encoding="utf-8")
    check("server-distro auth fixture uses normal activation only for web server-distro",
          "TAURI_SERVER_DISTRO_AUTH_ACTIVATION_V0_0_57" in patched
          and "!(isWeb && this.productService.embedderIdentifier === 'server-distro')" in patched
          and "getSessions(provider.id, undefined, {}, activateImmediately)" in patched)
    first_hash = hashlib.sha256(source.read_bytes()).hexdigest()
    run_patcher(AUTH_PATCHER, root)
    check("server-distro auth activation patch is idempotent",
          hashlib.sha256(source.read_bytes()).hexdigest() == first_hash)


with tempfile.TemporaryDirectory(prefix="tauri-marketplace-auth-refresh-fixture-") as temp:
    root = Path(temp)
    chat = root / "src/vs/workbench/contrib/chat/browser/agentSessions/agentHost/agentHostChatContribution.ts"
    provider = root / "src/vs/workbench/contrib/chat/browser/agentSessions/agentHost/agentHostCustomizationMarketplaceInstallProvider.ts"
    # Both source files live in the same agentHost directory. Make fixture
    # setup idempotent so an already-created shared parent is not an error.
    chat.parent.mkdir(parents=True, exist_ok=True)
    provider.parent.mkdir(parents=True, exist_ok=True)
    chat.write_text(
        """import { Event } from '../../../../../../base/common/event.js';
class AgentHostContribution {
\tprivate readonly _authTokenCache = new AgentHostAuthTokenCache();
\t_enable() {
\t\tstore.add(this._defaultAccountService.onDidChangeDefaultAccount(() => {
\t\t\tthis._authenticateWithServer(this._getRootAgents()).catch(() => { /* best-effort */ });
\t\t}));
\t\tstore.add(this._authenticationService.onDidRegisterAuthenticationProvider(() => {
\t\t\tthis._authenticateWithServer(this._getRootAgents()).catch(() => { /* best-effort */ });
\t\t}));
\t}
\tprivate async _handleAuthenticationSessionsChanged(providerId: string, removedSessions: readonly AuthenticationSession[]): Promise<void> {
\t\tawait this._authenticateWithServer(this._getRootAgents());
\t}
\tprivate async _authenticateWithServer(agents: readonly AgentInfo[]): Promise<void> {
\t\ttry {
\t\t} finally {
\t\t\tif (isCurrent()) {
\t\t\t\tthis._agentHostService.setAuthenticationPending(false);
\t\t\t}
\t\t\tif (isInitialAuthentication) {
\t\t\t\tmark('code/agentHost/didAuthenticate');
\t\t\t}
\t\t}
\t}
\tprivate _registerAgent() {
\t\tconst marketplaceInstallProvider = agent.provider === 'copilotcli'
\t\t\t? store.add(this._instantiationService.createInstance(
\t\t\t\tAgentHostCustomizationMarketplaceInstallProvider,
\t\t\t\tagent.provider,
\t\t\t\t() => this._resolveMarketplaceAuthenticationInteractively(this._protectedResourcesService.getProtectedResources(agent.provider) ?? []),
\t\t\t\tundefined,
\t\t\t))
\t\t\t: undefined;
\t}
}
""",
        encoding="utf-8",
    )
    provider.write_text(
        """class AgentHostCustomizationMarketplaceInstallProvider {
\tconstructor(
\t\tprivate readonly providerId: string,
\t\tprivate readonly resolveAuthentication: () => Promise<boolean>,
\t\tprivate readonly target: IAgentHostCustomizationMarketplaceTarget | undefined,
\t\t@IAgentHostService agentHostService: IAgentHostService,
\t) {
\t\tthis.onDidChange = Event.any(
\t\t\tthis._onDidChange.event,
\t\t\tEvent.debounce(this.agentHostCustomizationService.onDidChangeCustomizations, () => undefined, 100, false, false, undefined, this._store),
\t\t\thostChanged,
\t\t);
\t}
}
""",
        encoding="utf-8",
    )
    run_patcher(MARKETPLACE_AUTH_PATCHER, root)
    patched_chat = chat.read_text(encoding="utf-8")
    patched_provider = provider.read_text(encoding="utf-8")
    check("post-auth Marketplace fixture forwards completed Agent Host authentication",
          "TAURI_SERVER_DISTRO_MARKETPLACE_AUTH_REFRESH_V0_0_58" in patched_chat
          and "new Emitter<void>()" in patched_chat
          and "refreshMarketplaceInventory = false" in patched_chat
          and "this._onDidChangeMarketplaceAuthentication.fire()" in patched_chat
          and "this._authenticateWithServer(this._getRootAgents(), true)" in patched_chat
          and "this._onDidChangeMarketplaceAuthentication.event" in patched_chat)
    check("Marketplace inventory subscribes to the authentication-change event",
          "TAURI_SERVER_DISTRO_MARKETPLACE_AUTH_REFRESH_V0_0_58" in patched_provider
          and "authenticationChanged: Event<void> | undefined" in patched_provider
          and "...(authenticationChanged ? [authenticationChanged] : [])" in patched_provider)
    first_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (chat, provider)]
    run_patcher(MARKETPLACE_AUTH_PATCHER, root)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (chat, provider)]
    check("post-auth Marketplace inventory patch is idempotent across both sources",
          first_hashes == second_hashes)


with tempfile.TemporaryDirectory(prefix="tauri-workspace-navigation-fixture-") as temp:
    root = Path(temp)
    navigation_helper_target = root / "src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts"
    navigation_helper_target.parent.mkdir(parents=True, exist_ok=True)
    (root / "tauri-shell/workbench/tests").mkdir(parents=True)
    navigation_helper_source = ROOT / "src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts"
    check("tracked Workbench navigation helper is available", navigation_helper_source.is_file())
    navigation_helper = navigation_helper_source.read_text(encoding="utf-8")
    navigation_test = (SHELL / "workbench/tests/tauriWorkspaceNavigation.test.ts").read_text(encoding="utf-8")
    navigation_helper_target.write_text(navigation_helper, encoding="utf-8")
    (root / "tauri-shell/workbench/tests/tauriWorkspaceNavigation.test.ts").write_text(navigation_test, encoding="utf-8")

    workspace_source = root / "src/vs/code/browser/workbench/workbench.ts"
    workspace_source.parent.mkdir(parents=True)
    workspace_source.write_text(
        """import { create } from '../../../workbench/workbench.web.main.internal.js';
class WorkspaceProvider {
\tasync open(workspace: IWorkspace, options?: { reuse?: boolean; payload?: object }): Promise<boolean> {
\t\tif (options?.reuse && !options.payload && this.isSame(this.workspace, workspace)) { return true; }
\t\tconst targetHref = this.createTargetUrl(workspace, options);
\t\tif (targetHref) {
\t\t\tif (options?.reuse) { mainWindow.location.href = targetHref; return true; }
\t\t\treturn !!mainWindow.open(targetHref);
\t\t}
\t\treturn false;
\t}
\tprivate createTargetUrl(workspace: IWorkspace, options?: object): string | undefined { return undefined; }
}
""", encoding="utf-8")

    host_source = root / "src/vs/workbench/services/host/browser/browserHostService.ts"
    host_source.parent.mkdir(parents=True, exist_ok=True)
    host_source.write_text(
        """import { showBrowserToast } from './toasts.js';
class BrowserHostService {
\tasync reload(): Promise<void> {
\t\tawait this.handleExpectedShutdown(ShutdownReason.RELOAD);
\t\tmainWindow.location.reload();
\t}
\tasync close(): Promise<void> {}
\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {
\t\tawait this.handleExpectedShutdown(ShutdownReason.RELOAD);
\t\treturn this.doOpen(undefined, { reuse: options?.forceReuseWindow });
\t}
\tprivate async doOpen(workspace: IWorkspace, options?: IOpenWindowOptions): Promise<void> {}
}
""", encoding="utf-8")

    nav_script = SCRIPTS / "apply-tauri-workbench-navigation.py"
    run_patcher(nav_script, root)
    patched_workspace = workspace_source.read_text(encoding="utf-8")
    patched_host = host_source.read_text(encoding="utf-8")
    empty_workspace_method = patched_host.split("\tprivate async doOpenEmptyWindow", 1)[1].split("\tprivate async doOpen(", 1)[0]
    reload_method = patched_host.split("\tasync reload(): Promise<void> {", 1)[1].split("\tasync close(): Promise<void> {", 1)[0]
    check("empty-workspace navigation bypasses the stale initial-workspace fast path",
          "TAURI_WORKBENCH_NAVIGATION_V1" in patched_workspace
          and "(!isTauriWorkspaceNavigation || !!workspace)" in patched_workspace
          and "if (!workspace && isTauriWorkspaceNavigation)" in patched_workspace
          and "mainWindow.location.href = targetHref;" in patched_workspace)
    check("normal browser popup/reuse behavior is preserved",
          "mainWindow.open(targetHref, '_blank', 'toolbar=no')" in patched_workspace
          and "mainWindow.open(targetHref)" in patched_workspace
          and "if (options?.reuse)" in patched_workspace)
    check("Tauri empty-workspace route navigates current WKWebView without awaiting shutdown flush",
          "TAURI_EMPTY_WORKSPACE_NAVIGATION_V1" in patched_host
          and "buildTauriWorkspaceNavigationUrl(" in patched_host
          and "new URL(mainWindow.location.href)" in patched_host
          and "mainWindow.location.href = targetUrl.toString();" in empty_workspace_method
          and "handleExpectedShutdown(" not in empty_workspace_method)
    check("Tauri Reload Window proceeds after a bounded storage flush and keeps browser behavior unchanged",
          "TAURI_WINDOW_RELOAD_V1" in reload_method
          and "import { raceTimeout } from '../../../../base/common/async.js';" in patched_host
          and "if (isTauriWindow)" in reload_method
          and "raceTimeout(flush, 5000)" in reload_method
          and "Storage flush failed before Reload Window" in reload_method
          and "Storage flush did not complete within 5000ms" in reload_method
          and "mainWindow.location.reload();" in reload_method
          and "await this.handleExpectedShutdown(ShutdownReason.RELOAD);" in reload_method)
    check("New Window still invokes a separate Tauri application process",
          "tauri.core.invoke<void>('open_new_window'" in patched_host
          and "this.preservePayload(true /* empty window */, options)" in patched_host)
    route_test_target = root / "src/vs/workbench/services/host/test/browser/tauriWorkspaceNavigation.test.ts"
    check("focused workspace-navigation unit test is installed in the VS Code test tree",
          route_test_target.is_file()
          and route_test_target.read_text(encoding="utf-8") == navigation_test)
    before = [hashlib.sha256(p.read_bytes()).hexdigest() for p in (workspace_source, host_source, navigation_helper_target, route_test_target)]
    run_patcher(nav_script, root)
    after = [hashlib.sha256(p.read_bytes()).hexdigest() for p in (workspace_source, host_source, navigation_helper_target, route_test_target)]
    check("workspace navigation patcher is idempotent", before == after)

with tempfile.TemporaryDirectory(prefix="tauri-workbench-startup-diagnostics-fixture-") as temp:
    root = Path(temp)
    (root / "src/vs/workbench/browser").mkdir(parents=True)
    (root / "src/vs/workbench/services/storage/browser").mkdir(parents=True)
    (root / "tauri-shell/workbench/tests").mkdir(parents=True)
    (root / "tauri-shell/workbench").mkdir(exist_ok=True)

    helper = (SHELL / "workbench/tauriWorkbenchStartup.ts").read_text(encoding="utf-8")
    helper_test = (SHELL / "workbench/tests/tauriWorkbenchStartup.test.ts").read_text(encoding="utf-8")
    (root / "tauri-shell/workbench/tauriWorkbenchStartup.ts").write_text(helper, encoding="utf-8")
    (root / "tauri-shell/workbench/tests/tauriWorkbenchStartup.test.ts").write_text(helper_test, encoding="utf-8")

    web_main = root / "src/vs/workbench/browser/web.main.ts"
    web_main.write_text(
        """import { mainWindow } from '../../base/browser/window.js';
class BrowserMain {
\tasync open(): Promise<IWorkbench> {
\t\tconst [services] = await Promise.all([this.initServices(), domContentLoaded(getWindow(this.domElement))]);
\t}
\tprivate async initServices() {
\t\tawait this.registerIndexedDBFileSystemProviders(environmentService, fileService, logService, loggerService, logsPath);
\t\tconst currentProfile = await this.getCurrentProfile(workspace, userDataProfilesService, environmentService);
\t\tawait userDataProfilesService.setProfileForWorkspace(workspace, currentProfile);
\t\tconst configurationService = await this.createWorkspaceAndDependentServices(serviceCollection, workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService, loggerService, remoteAuthorityResolverService, productService);
\t\tthis.initializeUserData(userDataInitializationService, configurationService)
\t}
\tprivate async createWorkspaceConfigAndStorageServices() {
\t\tawait Promise.all([
\t\t\tthis.createWorkspaceService(workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService).then(service => { return service; }),
\t\t\tthis.createStorageService(workspace, logService, userDataProfileService).then(service => { return service; })
\t\t]);
\t}
}
""", encoding="utf-8")

    storage_service = root / "src/vs/workbench/services/storage/browser/storageService.ts"
    storage_service.write_text(
        """import { getActiveWindow } from '../../../../base/browser/dom.js';
import { IndexedDBStorageDatabase } from './storageDatabase.js';
class BrowserStorageService {
\tprotected async doInitialize(): Promise<void> {
\t\tawait Promises.settled([
\t\t\tthis.createApplicationStorage(),
\t\t\tthis.createApplicationSharedStorage(),
\t\t\tthis.createProfileStorage(this.profileStorageProfile),
\t\t\tthis.createWorkspaceStorage()
\t\t]);
\t}
\tprivate async createApplicationStorage(): Promise<void> {
\t\tconst applicationStorageIndexedDB = await IndexedDBStorageDatabase.createApplicationStorage(this.logService);
\t\tthis.applicationStorageDatabase = this._register(applicationStorageIndexedDB);
\t\tthis.applicationStorage = this._register(new Storage(this.applicationStorageDatabase));
\t\tawait this.applicationStorage.init();
\t}
\tprivate async createApplicationSharedStorage(): Promise<void> {
\t\tconst applicationSharedStorageIndexedDB = await IndexedDBStorageDatabase.createApplicationSharedStorage(this.logService);
\t\tthis.applicationSharedStorageDatabase = this._register(applicationSharedStorageIndexedDB);
\t\tthis.applicationSharedStorage = this._register(new Storage(this.applicationSharedStorageDatabase));
\t\tawait this.applicationSharedStorage.init();
\t}
\tprivate async createProfileStorage(profile: IUserDataProfile): Promise<void> {
\t\tif (isProfileUsingDefaultStorage(this.profileStorageProfile)) {
\t\t\tconst { indexedDb: applicationStorageIndexedDB, storage: applicationStorage } = await this.applicationStoragePromise.p;
\t\t\tthis.profileStorageDatabase = applicationStorageIndexedDB;
\t\t\tthis.profileStorage = applicationStorage;
\t\t} else {
\t\t\tconst profileStorageIndexedDB = await IndexedDBStorageDatabase.createProfileStorage(this.profileStorageProfile, this.logService);
\t\t\tthis.profileStorageDatabase = this.profileStorageDisposables.add(profileStorageIndexedDB);
\t\t\tthis.profileStorage = this.profileStorageDisposables.add(new Storage(this.profileStorageDatabase));
\t\t\tawait this.profileStorage.init();
\t\t}
\t}
\tprivate async createWorkspaceStorage(): Promise<void> {
\t\tconst workspaceStorageIndexedDB = await IndexedDBStorageDatabase.createWorkspaceStorage(this.workspace.id, this.logService);
\t\tthis.workspaceStorageDatabase = this._register(workspaceStorageIndexedDB);
\t\tthis.workspaceStorage = this._register(new Storage(this.workspaceStorageDatabase));
\t\tawait this.workspaceStorage.init();
\t}
}
""", encoding="utf-8")

    startup_script = SCRIPTS / "apply-tauri-workbench-startup-diagnostics.py"
    run_patcher(startup_script, root)
    instrumented = web_main.read_text(encoding="utf-8")
    storage_instrumented = storage_service.read_text(encoding="utf-8")
    check("BrowserMain instrumentation records stages before Workbench construction",
          "TAURI_WORKBENCH_STARTUP_DIAGNOSTICS_V1" in instrumented
          and "runTauriStartupStage('initServices'" in instrumented
          and "runTauriStartupStage('domContentLoaded'" in instrumented)
    check("BrowserMain startup trace includes IndexedDB, profile, workspace, storage and user data",
          all(stage in instrumented for stage in (
              "runTauriStartupStage('indexedDB.open'",
              "runTauriStartupStage('profile.resolve'",
              "runTauriStartupStage('profile.bindToWorkspace'",
              "runTauriStartupStage('workspaceAndDependentServices'",
              "runTauriStartupStage('userData.initialize'",
              "runTauriStartupStage('workspaceService.initialize'",
              "runTauriStartupStage('storageService.initialize'",
          )))
    check("storage instrumentation is Tauri-only and traces each IndexedDB open/cache load",
          "TAURI_WORKBENCH_STORAGE_STARTUP_DIAGNOSTICS_V1" in storage_instrumented
          and "const enabled = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;" in storage_instrumented
          and all(stage in storage_instrumented for stage in (
              "storage.application.database.open",
              "storage.application.cache.load",
              "storage.applicationShared.database.open",
              "storage.applicationShared.cache.load",
              "storage.profile.waitForApplicationStorage",
              "storage.profile.database.open",
              "storage.profile.cache.load",
              "storage.workspace.database.open",
              "storage.workspace.cache.load",
          )))
    check("storage instrumentation wraps the real concurrent initialization calls",
          all(token in storage_instrumented for token in (
              "storage.application.initialize",
              "storage.applicationShared.initialize",
              "storage.profile.initialize",
              "storage.workspace.initialize",
          )))
    check("startup diagnostics are disabled for non-Tauri browser sessions",
          "const enabled = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;" in instrumented
          and "if (!enabled)" in helper)
    first_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (web_main, storage_service)]
    run_patcher(startup_script, root)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (web_main, storage_service)]
    check("Workbench and storage startup diagnostics patchers are idempotent",
          first_hashes == second_hashes)

with tempfile.TemporaryDirectory(prefix="tauri-keychain-secret-storage-fixture-") as temp:
    root = Path(temp)
    source = root / "src/vs/code/browser/workbench/workbench.ts"
    source.parent.mkdir(parents=True)
    source.write_text(
        """import { ISecretStorageProvider } from '../../../platform/secrets/common/secrets.js';
export class LocalStorageSecretStorageProvider implements ISecretStorageProvider {
\tasync get(key: string): Promise<string | undefined> { return undefined; }
}
(function () {
\tconst secretStorageKeyPath = readCookie('vscode-secret-key-path');
\tconst secretStorageCrypto = new TransparentCrypto();
\tcreate(mainWindow.document.body, {
\t\tsecretStorageProvider: config.remoteAuthority && !secretStorageKeyPath
\t\t\t? undefined /* with a remote without embedder-preferred storage, store on the remote */
\t\t\t: new LocalStorageSecretStorageProvider(secretStorageCrypto),
\t});
})();
""",
        encoding="utf-8",
    )
    run_patcher(KEYCHAIN_SECRET_STORAGE_PATCHER, root)
    patched = source.read_text(encoding="utf-8")
    check("Tauri secret storage fixture selects the native Keychain bridge",
          "TAURI_MACOS_KEYCHAIN_SECRET_STORAGE_V0_0_59" in patched
          and "class TauriKeychainSecretStorageProvider implements ISecretStorageProvider" in patched
          and "secret_storage_get" in patched and "secret_storage_set" in patched
          and "secret_storage_delete" in patched and "secret_storage_keys" in patched
          and "secretStorageProvider: tauriSecretStorageProvider" in patched)
    check("non-Tauri remote secret-storage fallback remains intact",
          "non-Tauri remote without embedder-preferred storage keeps upstream behavior" in patched
          and "new LocalStorageSecretStorageProvider(secretStorageCrypto)" in patched)
    first_hash = hashlib.sha256(source.read_bytes()).hexdigest()
    run_patcher(KEYCHAIN_SECRET_STORAGE_PATCHER, root)
    check("macOS Keychain secret-storage patch is idempotent",
          hashlib.sha256(source.read_bytes()).hexdigest() == first_hash)

with tempfile.TemporaryDirectory(prefix="tauri-workbench-menu-fixture-") as temp:
    root = Path(temp)
    entry = root / "src/vs/workbench/workbench.web.main.ts"
    entry.parent.mkdir(parents=True)
    entry.write_text("import './services/url/browser/urlService.js';\n", encoding="utf-8")
    run_patcher(MENU_PATCHER, root)
    target = root / "src/vs/workbench/browser/tauriNativeMenu.ts"
    check("MenuRegistry source is copied into the Workbench",
          target.is_file() and target.read_text(encoding="utf-8") == menu_ts)
    first_hash = hashlib.sha256(entry.read_bytes()).hexdigest()
    run_patcher(MENU_PATCHER, root)
    check("MenuRegistry import patch is idempotent",
          hashlib.sha256(entry.read_bytes()).hexdigest() == first_hash
          and entry.read_text(encoding="utf-8").count("import './browser/tauriNativeMenu.js';") == 1)

rust_root = SHELL / "src-tauri/src"
rust_files = sorted(rust_root.rglob("*.rs"))
rust = "\n".join(path.read_text(encoding="utf-8") for path in rust_files)
menu_rust = (rust_root / "commands/native_menu.rs").read_text(encoding="utf-8")
tests = (rust_root / "tests.rs").read_text(encoding="utf-8")
capability = json.loads((SHELL / "src-tauri/capabilities/default.json").read_text(encoding="utf-8"))
permission = (SHELL / "src-tauri/permissions/native-menubar.toml").read_text(encoding="utf-8")
window_permission = (SHELL / "src-tauri/permissions/window-instance.toml").read_text(encoding="utf-8")
commands_source = (SHELL / "src-tauri/src/commands.rs").read_text(encoding="utf-8")
app_source = (SHELL / "src-tauri/src/app.rs").read_text(encoding="utf-8")
tauri_config = json.loads((SHELL / "src-tauri/tauri.conf.json").read_text(encoding="utf-8"))
cargo = (SHELL / "src-tauri/Cargo.toml").read_text(encoding="utf-8")
permissions = capability["permissions"]
main_window = next((window for window in tauri_config["app"]["windows"] if window.get("label") == "main"), {})

check("native menu IPC uses tagged DTO and rejects unknown variants",
      "enum NativeMenuItem" in menu_rust and '#[serde(tag = "kind"' in menu_rust
      and "native_menu_model_rejects_unknown_item_kinds" in tests)
check("native menu action token accepts camelCase and snake_case",
      '#[serde(rename = "actionToken", alias = "action_token")]' in menu_rust)
check("Rust tests cover top-level, nested and Preferences action tokens",
      all(token in tests for token in ('assert_eq!(action_token, "action-1")',
                                       'assert_eq!(action_token, "action-2")',
                                       'assert_eq!(action_token, "action-3")')))
check("native menu dispatch resolves generated IDs to Workbench action tokens and logs delivery",
      'commands.get(native_id).cloned()' in rust
      and 'emit("tauri-native-menu-command", action_token)' in rust
      and "selected item '{native_id}' maps to Workbench token '{action_token}'" in menu_rust)
check("native menu dispatch uses action tokens and the standard Workbench callback",
      "this.nativeApi.event.listen<string>(NATIVE_MENU_EVENT" in menu_ts
      and "this.callbacks.get(event.payload)" in menu_ts
      and "void action.run().catch" in menu_ts)
check("native menu supports actions, check items and nested submenus",
      all(token in menu_rust for token in ("CheckMenuItemBuilder", "MenuItemBuilder",
                                            "NativeMenuItem::Submenu", "NativeMenuItem::Action")))
check("native menu command map is committed only after native menu replacement",
      "app.set_menu(menu)" in menu_rust and "*stored = command_map" in menu_rust
      and menu_rust.index("app.set_menu(menu)") < menu_rust.index("*stored = command_map"))
check("native menu permission is scoped to the local Workbench capability",
      "allow-sync-native-menubar" in permissions
      and 'commands.allow = ["sync_native_menubar"]' in permission
      and capability["windows"] == ["main"]
      and capability["remote"]["urls"] == ["http://127.0.0.1:*"])
check("New Window command is registered and limited to the local Workbench capability",
      "allow-open-new-window" in permissions
      and 'commands.allow = ["open_new_window"]' in window_permission
      and "pub(crate) mod window;" in commands_source
      and "crate::commands::window::open_new_window" in app_source)
check("native menu event listener permissions are explicit and least-privilege",
      "core:event:allow-listen" in permissions
      and "core:event:allow-unlisten" in permissions
      and "core:event:allow-emit" not in permissions
      and "core:event:default" not in permissions
      and "core:default" not in permissions)
check("Web Inspector is debug-only and does not enable the release devtools feature",
      main_window.get("devtools") is True
      and "Toggle Developer Tools" in menu_rust
      and "window.is_devtools_open()" in rust
      and "window.close_devtools();" in rust
      and "window.open_devtools();" in rust
      and '#[cfg(debug_assertions)]' in menu_rust
      and 'features = ["devtools"]' not in cargo)


secret_permission = (SHELL / "src-tauri/permissions/secret-storage.toml").read_text(encoding="utf-8")
secret_source = (rust_root / "commands/secret_storage.rs").read_text(encoding="utf-8")
check("Tauri uses the native macOS Keychain credential store",
      'keyring = { version = "=3.6.3", default-features = false, features = ["apple-native"] }' in cargo
      and 'com.kadirnacar.code-tauri.vscode-secrets' in secret_source
      and "secret_storage_get" in secret_source and "secret_storage_set" in secret_source
      and "secret_storage_delete" in secret_source and "secret_storage_keys" in secret_source)
check("Keychain secret commands are registered in the Tauri invoke handler",
      "pub(crate) mod secret_storage;" in commands_source
      and "SecretStorageState" in commands_source
      and ".manage(SecretStorageState::default())" in app_source
      and all(f"crate::commands::secret_storage::{name}" in app_source for name in (
          "secret_storage_get", "secret_storage_set", "secret_storage_delete", "secret_storage_keys")))
check("Keychain secret-storage permission is limited to four commands and the main capability",
      "allow-secret-storage" in permissions
      and 'commands.allow = [' in secret_permission
      and all(f'"{name}"' in secret_permission for name in (
          "secret_storage_get", "secret_storage_set", "secret_storage_delete", "secret_storage_keys"))
      and "core:default" not in permissions)
check("Tauri build applies workspace navigation, startup diagnostics and Keychain patchers",
      "apply-tauri-workbench-navigation.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-workbench-startup-diagnostics.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-keychain-secret-storage.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8"))

print("[PASS] Tauri Workbench integration validation complete")
