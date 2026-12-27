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
CLOSE_FOLDER_PATCHER = SCRIPTS / "apply-tauri-single-webview-close-folder.py"
MULTI_INSTANCE_NEW_WINDOW_PATCHER = SCRIPTS / "apply-tauri-multi-instance-new-window.py"
CLOSE_FOLDER_HOST_PATCHER = SCRIPTS / "apply-tauri-close-folder-host-route.py"
CLOSE_FOLDER_TRACE_PATCHER = SCRIPTS / "apply-tauri-close-folder-tracing.py"
KEYCHAIN_SECRET_STORAGE_PATCHER = SCRIPTS / "apply-tauri-keychain-secret-storage.py"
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


for path in (DIALOG_PATCHER, MENU_PATCHER, CSP_PATCHER, AUTH_PATCHER, MARKETPLACE_AUTH_PATCHER, CLOSE_FOLDER_PATCHER, MULTI_INSTANCE_NEW_WINDOW_PATCHER, CLOSE_FOLDER_HOST_PATCHER, CLOSE_FOLDER_TRACE_PATCHER, KEYCHAIN_SECRET_STORAGE_PATCHER):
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
    check("external URL fixture receives validated native command bridge",
          "TAURI_EXTERNAL_URL_BRIDGE_V0_0_13" in patched[2]
          and "open_external_url" in patched[2])
    check("notification Web API remains owned by Tauri plugin",
          "TAURI_NATIVE_NOTIFICATION_BRIDGE_V0_0_15" not in patched[2]
          and "TauriWorkbenchNotification" not in patched[2])
    run_patcher(DIALOG_PATCHER, root)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in generated]
    check("native dialog and external URL patch is idempotent", first_hashes == second_hashes)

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


with tempfile.TemporaryDirectory(prefix="tauri-close-folder-and-multi-instance-fixture-") as temp:
    root = Path(temp)
    (root / "src/vs/workbench").mkdir(parents=True)
    source = root / "src/vs/code/browser/workbench/workbench.ts"
    source.parent.mkdir(parents=True)
    source.write_text(
        """class WorkspaceProvider {
\tasync open(workspace: IWorkspace, options?: { reuse?: boolean; payload?: object }): Promise<boolean> {
\t\tif (options?.reuse && !options.payload && this.isSame(this.workspace, workspace)) {
\t\t\treturn true;
\t\t}
\t\tconst targetHref = this.createTargetUrl(workspace, options);
\t\tif (targetHref) {
\t\t\tif (options?.reuse) {
\t\t\t\tmainWindow.location.href = targetHref;
\t\t\t\treturn true;
\t\t\t} else {
\t\t\t\tlet result;
\t\t\t\tif (isStandalone()) {
\t\t\t\t\tresult = mainWindow.open(targetHref, '_blank', 'toolbar=no');
\t\t\t\t} else {
\t\t\t\t\tresult = mainWindow.open(targetHref);
\t\t\t\t}
\t\t\t\treturn !!result;
\t\t\t}
\t\t}
\t\treturn false;
\t}
\tprivate createTargetUrl(workspace: IWorkspace, options?: object): string | undefined {
\t\tif ((mainWindow as Window & { __TAURI__?: unknown }).__TAURI__) {
\t\t\treturn buildTauriWorkspaceNavigationUrl(new URL(mainWindow.location.href), undefined).toString();
\t\t}
\t}
}
""",
        encoding="utf-8",
    )
    host_service = root / "src/vs/workbench/services/host/browser/browserHostService.ts"
    host_service.parent.mkdir(parents=True)
    workspace_actions = root / "src/vs/workbench/browser/actions/workspaceActions.ts"
    workspace_actions.parent.mkdir(parents=True)
    workspace_actions.write_text("""class CloseWorkspaceAction extends Action2 {
\tasync run(accessor: ServicesAccessor): Promise<void> {
\t\tconst hostService = accessor.get(IHostService);
\t\tconst environmentService = accessor.get(IWorkbenchEnvironmentService);

\t\treturn hostService.openWindow({ forceReuseWindow: true, remoteAuthority: environmentService.remoteAuthority });
\t}
}
""", encoding="utf-8")
    lifecycle_service = root / "src/vs/workbench/services/lifecycle/browser/lifecycleService.ts"
    lifecycle_service.parent.mkdir(parents=True)
    lifecycle_service.write_text("""class BrowserLifecycleService {
\twithExpectedShutdown(reason: ShutdownReason): Promise<void> {
\t\tif (typeof reason === 'number') {
\t\t\tthis.shutdownReason = reason;
\t\t\treturn this.storageService.flush(WillSaveStateReason.SHUTDOWN);
\t\t}
\t}
}
""", encoding="utf-8")
    storage_common = root / "src/vs/platform/storage/common/storage.ts"
    storage_common.parent.mkdir(parents=True)
    storage_common.write_text("""class AbstractStorageService {
\tasync flush(reason = WillSaveStateReason.NONE): Promise<void> {
\t\t// Signal event to collect changes
\t\tthis._onWillSaveState.fire({ reason });
\t\tconst applicationStorage = this.getStorage(StorageScope.APPLICATION);
\t\tconst applicationSharedStorage = this.getStorage(StorageScope.APPLICATION_SHARED);
\t\tconst profileStorage = this.getStorage(StorageScope.PROFILE);
\t\tconst workspaceStorage = this.getStorage(StorageScope.WORKSPACE);
\t\tswitch (reason) {
\t\t\tcase WillSaveStateReason.SHUTDOWN:
\t\t\t\tawait Promises.settled([
\t\t\t\t\tapplicationStorage?.flush(0) ?? Promise.resolve(),
\t\t\t\t\tapplicationSharedStorage?.flush(0) ?? Promise.resolve(),
\t\t\t\t\tprofileStorage?.flush(0) ?? Promise.resolve(),
\t\t\t\t\tworkspaceStorage?.flush(0) ?? Promise.resolve()
\t\t\t\t]);
\t\t\t\tbreak;
\t\t}
\t}
}
""", encoding="utf-8")
    navigation = root / "src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts"
    navigation.write_text("export function buildTauriWorkspaceNavigationUrl(current: URL, route: undefined, payload?: object): URL { return current; }\n", encoding="utf-8")
    host_service.write_text(
        """import { showBrowserToast } from './toasts.js';
class BrowserHostService {
\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {
\t\treturn this.doOpen(undefined, {
\t\t\treuse: options?.forceReuseWindow,
\t\t\tpayload: this.preservePayload(true /* empty window */, options)
\t\t});
\t}
\tprivate async doOpen(workspace: IWorkspace, options?: IOpenWindowOptions): Promise<void> {
\t\tif (options?.reuse) {
\t\t\tawait this.handleExpectedShutdown(ShutdownReason.LOAD);
\t\t}
\t}
}
""",
        encoding="utf-8",
    )
    run_patcher(CLOSE_FOLDER_PATCHER, root)
    patched = source.read_text(encoding="utf-8")
    check("Tauri Close Folder bypasses the stale initial-workspace early return",
          "TAURI_CLOSE_FOLDER_STALE_INITIAL_WORKSPACE_GUARD_V0_0_76" in patched
          and "(!isTauriWorkspaceNavigation || !!workspace)" in patched
          and "this.isSame(this.workspace, workspace)" in patched)
    check("Tauri Close Folder fixture keeps the empty-workspace transition in the current WKWebView",
          "TAURI_SINGLE_WEBVIEW_CLOSE_FOLDER_V0_0_59" in patched
          and "if (!workspace && (mainWindow as Window & { __TAURI__?: unknown }).__TAURI__)" in patched
          and "mainWindow.location.href = targetHref;" in patched
          and "mainWindow.open(targetHref)" in patched)
    run_patcher(MULTI_INSTANCE_NEW_WINDOW_PATCHER, root)
    run_patcher(CLOSE_FOLDER_HOST_PATCHER, root)
    # Recreate the marker-tagged legacy implementation that caused the
    # previous patcher to skip its own fix, then prove the patcher migrates it.
    legacy_route = host_service.read_text(encoding="utf-8").replace(
        "const currentUrl = new URL(mainWindow.location.href);",
        "await this.handleExpectedShutdown(ShutdownReason.LOAD);\n\t\t\t\tconst currentUrl = new URL(mainWindow.location.href);",
        1,
    )
    if "await this.handleExpectedShutdown(ShutdownReason.LOAD)" not in legacy_route:
        raise SystemExit("[FAIL] Could not construct the legacy Close Folder route fixture.")
    host_service.write_text(legacy_route, encoding="utf-8")
    run_patcher(CLOSE_FOLDER_HOST_PATCHER, root)
    migrated_host = host_service.read_text(encoding="utf-8")
    try:
        migrated_force_reuse_route = migrated_host.split(
            "if (tauri?.core?.invoke && options?.forceReuseWindow)", 1
        )[1].split("if (tauri?.core?.invoke && !options?.forceReuseWindow)", 1)[0]
    except IndexError:
        raise SystemExit("[FAIL] Migrated force-reuse route boundaries were not found.")
    check("marker-tagged legacy Close Folder route is migrated instead of skipped",
          "await this.handleExpectedShutdown(ShutdownReason.LOAD)" not in migrated_force_reuse_route
          and "parsing current workspace URL" in migrated_force_reuse_route
          and "preserving empty-window payload" in migrated_force_reuse_route
          and "direct navigation failed before URL assignment" in migrated_force_reuse_route)
    run_patcher(CLOSE_FOLDER_TRACE_PATCHER, root)
    host_patched = host_service.read_text(encoding="utf-8")
    action_patched = workspace_actions.read_text(encoding="utf-8")
    check("Tauri New Window fixture invokes an independent Tauri application process",
          "TAURI_MULTI_INSTANCE_NEW_WINDOW_V0_0_74" in host_patched
          and "tauri.core.invoke<void>('open_new_window'" in host_patched
          and "this.preservePayload(true /* empty window */, options)" in host_patched
          and "tauri?.core?.invoke && !options?.forceReuseWindow" in host_patched
          and "reuse: !!(mainWindow" not in host_patched)
    host_force_reuse_route = host_patched.split(
        "if (tauri?.core?.invoke && options?.forceReuseWindow)", 1
    )[1].split("if (tauri?.core?.invoke && !options?.forceReuseWindow)", 1)[0]
    check("Tauri Close Folder force-reuse request directly navigates the active WKWebView",
          "TAURI_CLOSE_FOLDER_DIRECT_HOST_ROUTE_V0_0_77" in host_patched
          and "import { buildTauriWorkspaceNavigationUrl } from './tauriWorkspaceNavigation.js';" in host_patched
          and "if (tauri?.core?.invoke && options?.forceReuseWindow)" in host_patched
          and "await this.handleExpectedShutdown(ShutdownReason.LOAD)" not in host_force_reuse_route
          and "buildTauriWorkspaceNavigationUrl(" in host_patched
          and "this.preservePayload(true /* empty window */, options)" in host_patched
          and "new URL(mainWindow.location.href)" in host_patched
          and "mainWindow.location.href = targetUrl.toString();" in host_patched
          and "return this.doOpen(undefined, {" in host_patched)
    lifecycle_patched = lifecycle_service.read_text(encoding="utf-8")
    storage_patched = storage_common.read_text(encoding="utf-8")
    check("Close Folder trace covers the upstream action and HostService routing",
          "TAURI_CLOSE_FOLDER_ACTION_TRACE_V0_0_78" in action_patched
          and "CloseWorkspaceAction.run entered" in action_patched
          and "TAURI_CLOSE_FOLDER_HOST_ENTRY_TRACE_V0_0_78" in host_patched
          and "doOpenEmptyWindow entered" in host_patched
          and "TAURI_CLOSE_FOLDER_HOST_ROUTE_TRACE_V0_0_78" in host_patched
          and "parsing current workspace URL" in host_patched
          and "preserving empty-window payload" in host_patched
          and "assigning empty-workspace URL" in host_patched)
    first_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (source, host_service, workspace_actions, navigation, lifecycle_service, storage_common)]
    run_patcher(CLOSE_FOLDER_PATCHER, root)
    run_patcher(MULTI_INSTANCE_NEW_WINDOW_PATCHER, root)
    run_patcher(CLOSE_FOLDER_HOST_PATCHER, root)
    run_patcher(CLOSE_FOLDER_TRACE_PATCHER, root)
    second_hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in (source, host_service, workspace_actions, navigation, lifecycle_service, storage_common)]
    check("Close Folder and multi-instance New Window adapters are idempotent",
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
check("Close Folder native menu listener traces action-token delivery and callback execution",
      "closeFolderActionTokens" in menu_ts
      and "event reached WebView" in menu_ts
      and "callback invoked; calling MenuItemAction.run()" in menu_ts
      and "MenuItemAction.run() resolved" in menu_ts)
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
check("Tauri build applies Close Folder, multi-instance New Window and Keychain patchers",
      "apply-tauri-single-webview-close-folder.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-multi-instance-new-window.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-close-folder-host-route.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-close-folder-tracing.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
      and "apply-tauri-keychain-secret-storage.py" in (SCRIPTS / "build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8"))

print("[PASS] Tauri Workbench integration validation complete")
