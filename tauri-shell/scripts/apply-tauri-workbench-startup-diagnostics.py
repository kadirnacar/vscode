#!/usr/bin/env python3
"""Add Tauri-only stage timing around asynchronous Workbench bootstrap operations."""
from __future__ import annotations
import shutil, sys
from pathlib import Path
HELPER_SOURCE=Path("tauri-shell/workbench/tauriWorkbenchStartup.ts")
HELPER_TARGET=Path("src/vs/workbench/browser/tauriWorkbenchStartup.ts")
TEST_SOURCE=Path("tauri-shell/workbench/tests/tauriWorkbenchStartup.test.ts")
TEST_TARGET=Path("src/vs/workbench/test/browser/tauriWorkbenchStartup.test.ts")
WEB_MAIN=Path("src/vs/workbench/browser/web.main.ts")
MARKER="TAURI_WORKBENCH_STARTUP_DIAGNOSTICS_V1"
METHOD="""\tprivate runTauriStartupStage<T>(name: string, operation: () => Promise<T>): Promise<T> {
\t\tconst enabled = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;
\t\treturn runWorkbenchStartupStage(name, operation, enabled, {
\t\t\tinfo: (message, details) => console.info(message, details),
\t\t\terror: (message, details) => console.error(message, details)
\t\t});
\t}

"""
def replace_once(source, old, new, label):
    count=source.count(old)
    if count!=1: raise SystemExit(f"[FAIL] {label}: expected one anchor; found {count}")
    return source.replace(old,new,1)
def copy_file(root, source, target, label):
    src,dst=root/source,root/target
    if not src.is_file(): raise SystemExit(f"[FAIL] {label} source missing: {src}")
    dst.parent.mkdir(parents=True,exist_ok=True)
    if not dst.is_file() or dst.read_bytes()!=src.read_bytes():
        shutil.copyfile(src,dst); print(f"[PASS] Installed {label}.")
def main():
    if len(sys.argv)!=2:
        print("Usage: apply-tauri-workbench-startup-diagnostics.py <vscode-checkout>",file=sys.stderr); return 2
    root=Path(sys.argv[1]).resolve()
    if not (root/"src/vs/workbench").is_dir(): raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")
    copy_file(root,HELPER_SOURCE,HELPER_TARGET,"Workbench startup stage helper")
    copy_file(root,TEST_SOURCE,TEST_TARGET,"Workbench startup stage tests")
    path=root/WEB_MAIN
    source=path.read_text(encoding="utf-8")
    if MARKER in source:
        required=("runTauriStartupStage('initServices'","runTauriStartupStage('indexedDB.open'","runTauriStartupStage('workspaceService.initialize'","runTauriStartupStage('storageService.initialize'")
        missing=[x for x in required if x not in source]
        if missing: raise SystemExit("[FAIL] Startup diagnostics incomplete: "+"; ".join(missing))
        print("[SKIP] Workbench startup diagnostics already applied."); return 0
    source=replace_once(source,"import { mainWindow } from '../../base/browser/window.js';","import { mainWindow } from '../../base/browser/window.js';\nimport { runWorkbenchStartupStage } from './tauriWorkbenchStartup.js';","helper import")
    source=replace_once(source,"\tasync open(): Promise<IWorkbench> {",METHOD+"\tasync open(): Promise<IWorkbench> {","startup wrapper")
    source=replace_once(source,"const [services] = await Promise.all([this.initServices(), domContentLoaded(getWindow(this.domElement))]);",
        "const [services] = await Promise.all([\n\t\t\tthis.runTauriStartupStage('initServices', () => this.initServices()),\n\t\t\tthis.runTauriStartupStage('domContentLoaded', () => domContentLoaded(getWindow(this.domElement)))\n\t\t]);","BrowserMain.open")
    source=replace_once(source,"await this.registerIndexedDBFileSystemProviders(environmentService, fileService, logService, loggerService, logsPath);","await this.runTauriStartupStage('indexedDB.open', () => this.registerIndexedDBFileSystemProviders(environmentService, fileService, logService, loggerService, logsPath));","IndexedDB stage")
    source=replace_once(source,"const currentProfile = await this.getCurrentProfile(workspace, userDataProfilesService, environmentService);","const currentProfile = await this.runTauriStartupStage('profile.resolve', () => this.getCurrentProfile(workspace, userDataProfilesService, environmentService));","profile resolve")
    source=replace_once(source,"await userDataProfilesService.setProfileForWorkspace(workspace, currentProfile);","await this.runTauriStartupStage('profile.bindToWorkspace', () => userDataProfilesService.setProfileForWorkspace(workspace, currentProfile));","profile bind")
    source=replace_once(source,"const configurationService = await this.createWorkspaceAndDependentServices(serviceCollection, workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService, loggerService, remoteAuthorityResolverService, productService);","const configurationService = await this.runTauriStartupStage('workspaceAndDependentServices', () => this.createWorkspaceAndDependentServices(serviceCollection, workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService, loggerService, remoteAuthorityResolverService, productService));","workspace services")
    source=replace_once(source,"this.initializeUserData(userDataInitializationService, configurationService)","this.runTauriStartupStage('userData.initialize', () => this.initializeUserData(userDataInitializationService, configurationService))","user data")
    source=replace_once(source,"this.createWorkspaceService(workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService).then(service => {","this.runTauriStartupStage('workspaceService.initialize', () => this.createWorkspaceService(workspace, environmentService, userDataProfileService, userDataProfilesService, fileService, remoteAgentService, uriIdentityService, policyService, logService)).then(service => {","workspace init")
    source=replace_once(source,"this.createStorageService(workspace, logService, userDataProfileService).then(service => {","this.runTauriStartupStage('storageService.initialize', () => this.createStorageService(workspace, logService, userDataProfileService)).then(service => {","storage init")
    marker_anchor="\tprivate runTauriStartupStage<T>(name: string, operation: () => Promise<T>): Promise<T> {"
    if marker_anchor not in source: raise SystemExit("[FAIL] Startup wrapper insertion failed.")
    source=source.replace(marker_anchor,"\t// "+MARKER+"\n"+marker_anchor,1)
    path.write_text(source,encoding="utf-8")
    print("[PASS] Added Tauri-only Workbench startup stage timing.")
    return 0
if __name__=="__main__": raise SystemExit(main())
