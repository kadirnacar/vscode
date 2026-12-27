#!/usr/bin/env python3
"""Install the single-WebView workspace route and separate-process New Window bridge."""
from __future__ import annotations
import shutil, sys
from pathlib import Path
WORKBENCH_PATH = Path("src/vs/code/browser/workbench/workbench.ts")
HOST_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")
NAVIGATION_HELPER = Path("src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts")
NAVIGATION_TEST_SOURCE = Path("tauri-shell/workbench/tests/tauriWorkspaceNavigation.test.ts")
NAVIGATION_TEST_TARGET = Path("src/vs/workbench/services/host/test/browser/tauriWorkspaceNavigation.test.ts")
WORKBENCH_METHOD = """\tasync open(workspace: IWorkspace, options?: { reuse?: boolean; payload?: object }): Promise<boolean> {
\t\t// TAURI_WORKBENCH_NAVIGATION_V1
\t\tconst isTauriWorkspaceNavigation = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;
\t\tif (options?.reuse && !options.payload && this.isSame(this.workspace, workspace) && (!isTauriWorkspaceNavigation || !!workspace)) {
\t\t\treturn true;
\t\t}
\t\tconst targetHref = this.createTargetUrl(workspace, options);
\t\tif (targetHref) {
\t\t\tif (!workspace && isTauriWorkspaceNavigation) {
\t\t\t\tmainWindow.location.href = targetHref;
\t\t\t\treturn true;
\t\t\t}
\t\t\tif (options?.reuse) {
\t\t\t\tmainWindow.location.href = targetHref;
\t\t\t\treturn true;
\t\t\t}
\t\t\tlet result;
\t\t\tif (isStandalone()) {
\t\t\t\tresult = mainWindow.open(targetHref, '_blank', 'toolbar=no');
\t\t\t} else {
\t\t\t\tresult = mainWindow.open(targetHref);
\t\t\t}
\t\t\treturn !!result;
\t\t}
\t\treturn false;
\t}
"""
HOST_METHOD = """\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {
\t\t// TAURI_EMPTY_WORKSPACE_NAVIGATION_V1
\t\tconst tauri = (mainWindow as Window & { __TAURI__?: { core?: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> } } }).__TAURI__;
\t\tif (tauri?.core?.invoke && options?.forceReuseWindow) {
\t\t\tconst targetUrl = buildTauriWorkspaceNavigationUrl(new URL(mainWindow.location.href), undefined, this.preservePayload(true /* empty window */, options));
\t\t\tmainWindow.location.href = targetUrl.toString();
\t\t\treturn;
\t\t}
\t\tif (tauri?.core?.invoke && !options?.forceReuseWindow) {
\t\t\tawait tauri.core.invoke<void>('open_new_window', { payload: this.preservePayload(true /* empty window */, options) });
\t\t\treturn;
\t\t}
\t\treturn this.doOpen(undefined, {
\t\t\treuse: options?.forceReuseWindow,
\t\t\tpayload: this.preservePayload(true /* empty window */, options)
\t\t});
\t}
"""
RELOAD_METHOD = """\tasync reload(): Promise<void> {
\t\t// TAURI_WINDOW_RELOAD_V1
\t\tconst isTauriWindow = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;
\t\tif (isTauriWindow) {
\t\t\tconst flush = this.handleExpectedShutdown(ShutdownReason.RELOAD).then(
\t\t\t\t() => true,
\t\t\t\terror => {
\t\t\t\t\tthis.logService.error('[Code - OSS Tauri] Storage flush failed before Reload Window; continuing with reload.', error);
\t\t\t\t\treturn true;
\t\t\t\t}
\t\t\t);
\t\t\tconst flushCompleted = await raceTimeout(flush, 5000);
\t\t\tif (flushCompleted === undefined) {
\t\t\t\tthis.logService.warn('[Code - OSS Tauri] Storage flush did not complete within 5000ms; continuing with Reload Window.');
\t\t\t}
\t\t\tmainWindow.location.reload();
\t\t\treturn;
\t\t}
\t\tawait this.handleExpectedShutdown(ShutdownReason.RELOAD);
\t\tmainWindow.location.reload();
\t}
"""

def replace_method(source,start,end,replacement,label):
    a=source.find(start)
    if a<0: raise SystemExit(f"[FAIL] {label}: start anchor missing")
    b=source.find(end,a+len(start))
    if b<0: raise SystemExit(f"[FAIL] {label}: end anchor missing")
    return source[:a]+replacement+source[b:]
def ensure_import(source,statement,anchor,label):
    if statement in source: return source
    if source.count(anchor)!=1: raise SystemExit(f"[FAIL] {label}: import anchor missing or ambiguous")
    return source.replace(anchor,anchor+"\n"+statement,1)
def main():
    if len(sys.argv)!=2:
        print("Usage: apply-tauri-workbench-navigation.py <vscode-checkout>",file=sys.stderr); return 2
    root=Path(sys.argv[1]).resolve()
    if not (root/"src/vs/workbench").is_dir(): raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")
    helper = root / NAVIGATION_HELPER
    test_src, test_dst = root/NAVIGATION_TEST_SOURCE, root/NAVIGATION_TEST_TARGET
    if not helper.is_file(): raise SystemExit(f"[FAIL] Tracked Workbench navigation helper missing: {helper}")
    helper_source = helper.read_text(encoding="utf-8")
    if "export function buildTauriWorkspaceNavigationUrl(" not in helper_source:
        raise SystemExit(f"[FAIL] Tracked Workbench navigation helper has an unexpected contract: {helper}")
    if not test_src.is_file(): raise SystemExit(f"[FAIL] Navigation test source missing: {test_src}")
    # The helper is already tracked at its Workbench destination. Only the
    # focused regression test is installed from the Tauri overlay.
    test_dst.parent.mkdir(parents=True,exist_ok=True)
    if not test_dst.is_file() or test_dst.read_bytes()!=test_src.read_bytes():
        shutil.copyfile(test_src,test_dst); print("[PASS] Installed focused workspace-navigation tests.")
    wp=root/WORKBENCH_PATH; w=wp.read_text(encoding="utf-8")
    w=ensure_import(w,"import { buildTauriWorkspaceNavigationUrl } from '../../../workbench/services/host/browser/tauriWorkspaceNavigation.js';","import { create } from '../../../workbench/workbench.web.main.internal.js';","WorkspaceProvider")
    w=replace_method(w,"\tasync open(workspace: IWorkspace, options?: { reuse?: boolean; payload?: object }): Promise<boolean> {","\tprivate createTargetUrl(workspace: IWorkspace",WORKBENCH_METHOD,"WorkspaceProvider.open")
    wp.write_text(w,encoding="utf-8"); print("[PASS] Applied same-WebView workspace routing.")
    hp=root/HOST_PATH; h=hp.read_text(encoding="utf-8")
    h=ensure_import(h,"import { buildTauriWorkspaceNavigationUrl } from './tauriWorkspaceNavigation.js';","import { showBrowserToast } from './toasts.js';","BrowserHostService")
    h=ensure_import(h,"import { raceTimeout } from '../../../../base/common/async.js';","import { showBrowserToast } from './toasts.js';","BrowserHostService")
    h=replace_method(h,"\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {","\tprivate async doOpen(workspace: IWorkspace",HOST_METHOD,"BrowserHostService.doOpenEmptyWindow")
    h=replace_method(h,"\tasync reload(): Promise<void> {","\tasync close(): Promise<void> {",RELOAD_METHOD,"BrowserHostService.reload")
    hp.write_text(h,encoding="utf-8"); print("[PASS] Applied empty-workspace, New Window and bounded Tauri Reload Window host routing.")
    return 0
if __name__=="__main__": raise SystemExit(main())
