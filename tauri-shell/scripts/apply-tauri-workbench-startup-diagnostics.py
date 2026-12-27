#!/usr/bin/env python3
"""Add Tauri-only timings around Workbench and browser-storage bootstrap operations."""
from __future__ import annotations
import shutil, sys
from pathlib import Path

HELPER_SOURCE=Path("tauri-shell/workbench/tauriWorkbenchStartup.ts")
HELPER_TARGET=Path("src/vs/workbench/browser/tauriWorkbenchStartup.ts")
TEST_SOURCE=Path("tauri-shell/workbench/tests/tauriWorkbenchStartup.test.ts")
TEST_TARGET=Path("src/vs/workbench/test/browser/tauriWorkbenchStartup.test.ts")
WEB_MAIN=Path("src/vs/workbench/browser/web.main.ts")
STORAGE_SERVICE=Path("src/vs/workbench/services/storage/browser/storageService.ts")
MARKER="TAURI_WORKBENCH_STARTUP_DIAGNOSTICS_V1"
STORAGE_MARKER="TAURI_WORKBENCH_STORAGE_STARTUP_DIAGNOSTICS_V1"

METHOD="""\t// TAURI_WORKBENCH_STARTUP_DIAGNOSTICS_V1
\tprivate runTauriStartupStage<T>(name: string, operation: () => Promise<T>): Promise<T> {
\t\tconst enabled = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;
\t\treturn runWorkbenchStartupStage(name, operation, enabled, {
\t\t\tinfo: (message, details) => console.info(message, details),
\t\t\terror: (message, details) => console.error(message, details)
\t\t});
\t}

"""

STORAGE_METHOD="""\t// TAURI_WORKBENCH_STORAGE_STARTUP_DIAGNOSTICS_V1
\tprivate runTauriStorageStage<T>(name: string, operation: () => Promise<T>): Promise<T> {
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

def apply_web_main(root):
    path=root/WEB_MAIN
    source=path.read_text(encoding="utf-8")
    if MARKER in source:
        required=("runTauriStartupStage('initServices'","runTauriStartupStage('indexedDB.open'","runTauriStartupStage('workspaceService.initialize'","runTauriStartupStage('storageService.initialize'")
        missing=[x for x in required if x not in source]
        if missing: raise SystemExit("[FAIL] Startup diagnostics incomplete: "+"; ".join(missing))
        print("[SKIP] BrowserMain startup diagnostics already applied.")
        return
    source=replace_once(source,"import { mainWindow } from '../../base/browser/window.js';","import { mainWindow } from '../../base/browser/window.js';\nimport { runWorkbenchStartupStage } from './tauriWorkbenchStartup.js';","Workbench helper import")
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
    print("[PASS] Added Tauri-only BrowserMain startup timings.")

def apply_storage_service(root):
    path=root/STORAGE_SERVICE
    source=path.read_text(encoding="utf-8")
    required=(
        "storage.application.database.open", "storage.application.cache.load",
        "storage.applicationShared.database.open", "storage.applicationShared.cache.load",
        "storage.profile.waitForApplicationStorage", "storage.profile.database.open",
        "storage.profile.cache.load", "storage.workspace.database.open",
        "storage.workspace.cache.load"
    )
    if STORAGE_MARKER in source:
        missing=[x for x in required if x not in source]
        if missing: raise SystemExit("[FAIL] Storage startup diagnostics incomplete: "+"; ".join(missing))
        print("[SKIP] BrowserStorageService startup diagnostics already applied.")
        return

    source=replace_once(
        source,
        "import { getActiveWindow } from '../../../../base/browser/dom.js';",
        "import { getActiveWindow } from '../../../../base/browser/dom.js';\n"
        "import { mainWindow } from '../../../../base/browser/window.js';\n"
        "import { runWorkbenchStartupStage } from '../../../browser/tauriWorkbenchStartup.js';",
        "storage diagnostic imports"
    )
    source=replace_once(
        source,
        "\tprotected async doInitialize(): Promise<void> {",
        STORAGE_METHOD+"\tprotected async doInitialize(): Promise<void> {",
        "storage stage wrapper"
    )

    replacements = [
        ("this.createApplicationStorage(),",
         "this.runTauriStorageStage('storage.application.initialize', () => this.createApplicationStorage()),",
         "application storage init dispatch"),
        ("this.createApplicationSharedStorage(),",
         "this.runTauriStorageStage('storage.applicationShared.initialize', () => this.createApplicationSharedStorage()),",
         "application-shared storage init dispatch"),
        ("this.createProfileStorage(this.profileStorageProfile),",
         "this.runTauriStorageStage('storage.profile.initialize', () => this.createProfileStorage(this.profileStorageProfile)),",
         "profile storage init dispatch"),
        ("this.createWorkspaceStorage()",
         "this.runTauriStorageStage('storage.workspace.initialize', () => this.createWorkspaceStorage())",
         "workspace storage init dispatch"),
        ("const applicationStorageIndexedDB = await IndexedDBStorageDatabase.createApplicationStorage(this.logService);",
         "const applicationStorageIndexedDB = await this.runTauriStorageStage('storage.application.database.open', () => IndexedDBStorageDatabase.createApplicationStorage(this.logService));",
         "application database open"),
        ("await this.applicationStorage.init();",
         "await this.runTauriStorageStage('storage.application.cache.load', () => this.applicationStorage!.init());",
         "application cache load"),
        ("const applicationSharedStorageIndexedDB = await IndexedDBStorageDatabase.createApplicationSharedStorage(this.logService);",
         "const applicationSharedStorageIndexedDB = await this.runTauriStorageStage('storage.applicationShared.database.open', () => IndexedDBStorageDatabase.createApplicationSharedStorage(this.logService));",
         "application-shared database open"),
        ("await this.applicationSharedStorage.init();",
         "await this.runTauriStorageStage('storage.applicationShared.cache.load', () => this.applicationSharedStorage!.init());",
         "application-shared cache load"),
        ("const { indexedDb: applicationStorageIndexedDB, storage: applicationStorage } = await this.applicationStoragePromise.p;",
         "const { indexedDb: applicationStorageIndexedDB, storage: applicationStorage } = await this.runTauriStorageStage('storage.profile.waitForApplicationStorage', () => this.applicationStoragePromise.p);",
         "default-profile application storage dependency"),
        ("const profileStorageIndexedDB = await IndexedDBStorageDatabase.createProfileStorage(this.profileStorageProfile, this.logService);",
         "const profileStorageIndexedDB = await this.runTauriStorageStage('storage.profile.database.open', () => IndexedDBStorageDatabase.createProfileStorage(this.profileStorageProfile, this.logService));",
         "profile database open"),
        ("await this.profileStorage.init();",
         "await this.runTauriStorageStage('storage.profile.cache.load', () => this.profileStorage!.init());",
         "profile cache load"),
        ("const workspaceStorageIndexedDB = await IndexedDBStorageDatabase.createWorkspaceStorage(this.workspace.id, this.logService);",
         "const workspaceStorageIndexedDB = await this.runTauriStorageStage('storage.workspace.database.open', () => IndexedDBStorageDatabase.createWorkspaceStorage(this.workspace.id, this.logService));",
         "workspace database open"),
        ("await this.workspaceStorage.init();",
         "await this.runTauriStorageStage('storage.workspace.cache.load', () => this.workspaceStorage!.init());",
         "workspace cache load"),
    ]
    for old,new,label in replacements:
        source=replace_once(source,old,new,label)
    path.write_text(source,encoding="utf-8")
    print("[PASS] Added per-database Tauri storage startup timings.")

def main():
    if len(sys.argv)!=2:
        print("Usage: apply-tauri-workbench-startup-diagnostics.py <vscode-checkout>",file=sys.stderr); return 2
    root=Path(sys.argv[1]).resolve()
    if not (root/"src/vs/workbench").is_dir(): raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")
    copy_file(root,HELPER_SOURCE,HELPER_TARGET,"Workbench startup stage helper")
    copy_file(root,TEST_SOURCE,TEST_TARGET,"Workbench startup stage tests")
    apply_web_main(root)
    apply_storage_service(root)
    return 0

if __name__=="__main__": raise SystemExit(main())
