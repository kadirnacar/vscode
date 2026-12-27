#!/usr/bin/env python3
"""Apply the VS Code Workbench half of the Tauri native integration overlay.

Run from the VS Code repository root. The Tauri shell files are supplied in
this overlay and are copied separately over tauri-shell/.
"""
from __future__ import annotations

from pathlib import Path
import re
import sys

ROOT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
FILE_DIALOG = ROOT / "src/vs/workbench/services/dialogs/browser/fileDialogService.ts"
ABSTRACT_DIALOG = ROOT / "src/vs/workbench/services/dialogs/browser/abstractFileDialogService.ts"
WINDOW_TS = ROOT / "src/vs/workbench/browser/window.ts"


def read_required(path: Path) -> str:
    if not path.is_file():
        raise SystemExit(f"[FAIL] Required source file not found: {path.relative_to(ROOT)}")
    return path.read_text(encoding="utf-8")


def replace_once(text: str, old: str, new: str, label: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(f"[FAIL] Expected one {label} anchor, found {count}.")
    return text.replace(old, new, 1)


def insert_before_method(text: str, method_header: str, code: str, label: str) -> str:
    count = text.count(method_header)
    if count != 1:
        raise SystemExit(f"[FAIL] Expected one method anchor for {label}, found {count}.")
    return text.replace(method_header, code + method_header, 1)


def add_native_branch(text: str, method_name: str, end_marker: str, branch: str) -> str:
    start_marker = f"async {method_name}("
    start = text.find(start_marker)
    if start < 0 or text.find(start_marker, start + 1) >= 0:
        raise SystemExit(f"[FAIL] Could not uniquely locate {method_name}().")
    end = text.find(end_marker, start + len(start_marker))
    if end < 0:
        raise SystemExit(f"[FAIL] Could not locate the end marker for {method_name}().")
    chunk = text[start:end]
    anchor = "if (this.shouldUseSimplified(schema)) {"
    if chunk.count(anchor) != 1:
        raise SystemExit(f"[FAIL] Expected one simplified-dialog branch in {method_name}(), found {chunk.count(anchor)}.")
    chunk = chunk.replace(anchor, branch + anchor, 1)
    return text[:start] + chunk + text[end:]


# Apply the bridge only once. This protects against accidental duplicate patching.
file_dialog = read_required(FILE_DIALOG)
abstract_dialog = read_required(ABSTRACT_DIALOG)
window_ts = read_required(WINDOW_TS)

marker = "// TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13"
if marker not in file_dialog:
    file_dialog = replace_once(
        file_dialog,
        "import { basename } from '../../../../base/common/resources.js';",
        "import * as resources from '../../../../base/common/resources.js';",
        "resource helper import",
    )

    if "basename(" in file_dialog:
        file_dialog = file_dialog.replace("basename(", "resources.basename(")

    type_block = '''\ninterface ITauriNativeDialogFilter {\n\tname: string;\n\textensions: string[];\n}\n\ninterface ITauriNativeDialogApi {\n\topen(options: {\n\t\ttitle?: string;\n\t\tdefaultPath?: string;\n\t\tfilters?: ITauriNativeDialogFilter[];\n\t\tmultiple?: boolean;\n\t\tdirectory?: boolean;\n\t}): Promise<string | string[] | null>;\n\tsave(options: {\n\t\ttitle?: string;\n\t\tdefaultPath?: string;\n\t\tfilters?: ITauriNativeDialogFilter[];\n\t}): Promise<string | null>;\n\task(message: string, options?: { title?: string; kind?: 'info' | 'warning' | 'error' }): Promise<boolean>;\n}\n\ninterface ITauriGlobalForDialogs {\n\tdialog?: ITauriNativeDialogApi;\n}\n\n'''
    file_dialog = insert_before_method(file_dialog, "export class FileDialogService", type_block, "Tauri dialog API types")

    branches = {
        "pickFileFolderAndOpen": (
            "protected override addFileSchemaIfNeeded",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst [uri] = await this.pickNativeResources({\n\t\t\t\tcanSelectFiles: true,\n\t\t\t\tcanSelectFolders: true,\n\t\t\t\tcanSelectMany: false,\n\t\t\t\tdefaultUri: options.defaultUri,\n\t\t\t\ttitle: localize('tauriOpenFileOrFolder', "Open File or Folder")\n\t\t\t}, tauriDialog, schema) ?? [];\n\t\t\tif (uri) {\n\t\t\t\tconst stat = await this.fileService.stat(uri);\n\t\t\t\tif (stat.isDirectory) {\n\t\t\t\t\tawait this.hostService.openWindow([{ folderUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });\n\t\t\t\t} else {\n\t\t\t\t\tthis.addFileToRecentlyOpened(uri);\n\t\t\t\t\tif (options.forceNewWindow) {\n\t\t\t\t\t\tawait this.hostService.openWindow([{ fileUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });\n\t\t\t\t\t} else {\n\t\t\t\t\t\tawait this.editorService.openEditors([{ resource: uri, options: { pinned: true } }], undefined, { validateTrust: true });\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t\treturn;\n\t\t}\n\n'''),
        "pickFileAndOpen": (
            "async pickFolderAndOpen(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst [uri] = await this.pickNativeResources({ ...options, canSelectFiles: true, canSelectFolders: false, canSelectMany: false }, tauriDialog, schema) ?? [];\n\t\t\tif (uri) {\n\t\t\t\tthis.addFileToRecentlyOpened(uri);\n\t\t\t\tif (options.forceNewWindow) {\n\t\t\t\t\tawait this.hostService.openWindow([{ fileUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });\n\t\t\t\t} else {\n\t\t\t\t\tawait this.editorService.openEditors([{ resource: uri, options: { pinned: true } }], undefined, { validateTrust: true });\n\t\t\t\t}\n\t\t\t}\n\t\t\treturn;\n\t\t}\n\n'''),
        "pickFolderAndOpen": (
            "async pickWorkspaceAndOpen(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst [uri] = await this.pickNativeResources({ ...options, canSelectFiles: false, canSelectFolders: true, canSelectMany: false }, tauriDialog, schema) ?? [];\n\t\t\tif (uri) {\n\t\t\t\tawait this.hostService.openWindow([{ folderUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });\n\t\t\t}\n\t\t\treturn;\n\t\t}\n\n'''),
        "pickWorkspaceAndOpen": (
            "async pickFileToSave(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst [uri] = await this.pickNativeResources({\n\t\t\t\tcanSelectFiles: true,\n\t\t\t\tcanSelectFolders: false,\n\t\t\t\tcanSelectMany: false,\n\t\t\t\tdefaultUri: options.defaultUri,\n\t\t\t\ttitle: localize('tauriOpenWorkspace', "Open Workspace"),\n\t\t\t\tfilters: [{ name: localize('workspaceFilter', "Workspace"), extensions: ['code-workspace'] }]\n\t\t\t}, tauriDialog, schema) ?? [];\n\t\t\tif (uri) {\n\t\t\t\tawait this.hostService.openWindow([{ workspaceUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });\n\t\t\t}\n\t\t\treturn;\n\t\t}\n\n'''),
        "pickFileToSave": (
            "private getFilePickerTypes(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst path = await tauriDialog.save({\n\t\t\t\ttitle: options.title,\n\t\t\t\tdefaultPath: defaultUri.fsPath,\n\t\t\t\tfilters: this.getTauriFilters(options.filters)\n\t\t\t});\n\t\t\treturn path ? this.toWorkbenchUri(path, schema) : undefined;\n\t\t}\n\n'''),
        "showSaveDialog": (
            "async showOpenDialog(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\tconst path = await tauriDialog.save({\n\t\t\t\ttitle: options.title,\n\t\t\t\tdefaultPath: options.defaultUri?.fsPath,\n\t\t\t\tfilters: this.getTauriFilters(options.filters)\n\t\t\t});\n\t\t\treturn path ? this.toWorkbenchUri(path, schema) : undefined;\n\t\t}\n\n'''),
        "showOpenDialog": (
            "protected getFilePickerWindow(",
            '''\t\tconst tauriDialog = this.getTauriDialog(schema);\n\t\tif (tauriDialog) {\n\t\t\treturn this.pickNativeResources(options, tauriDialog, schema);\n\t\t}\n\n'''),
    }

    for method, (end, branch) in branches.items():
        file_dialog = add_native_branch(file_dialog, method, end, branch)

    helper_block = '''\t// TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13\n\tprivate getTauriDialog(schema: string): ITauriNativeDialogApi | undefined {\n\t\tif (schema !== Schemas.file && schema !== Schemas.vscodeRemote) {\n\t\t\treturn undefined;\n\t\t}\n\t\treturn (globalThis as typeof globalThis & { __TAURI__?: ITauriGlobalForDialogs }).__TAURI__?.dialog;\n\t}\n\n\tprivate getTauriFilters(filters?: FileFilter[]): ITauriNativeDialogFilter[] | undefined {\n\t\tconst result = filters?.map(filter => ({\n\t\t\tname: filter.name,\n\t\t\textensions: filter.extensions\n\t\t\t\t.filter(extension => !!extension && extension !== '*' && !extension.includes('*'))\n\t\t\t\t.map(extension => extension.replace(/^\\./, ''))\n\t\t})).filter(filter => filter.extensions.length > 0);\n\t\treturn result?.length ? result : undefined;\n\t}\n\n\tprivate toWorkbenchUri(path: string, schema: string): URI {\n\t\tconst fileUri = URI.file(path);\n\t\tconst targetScheme = this.pathService.defaultUriScheme;\n\t\tif (schema === Schemas.file && targetScheme === Schemas.file) {\n\t\t\treturn fileUri;\n\t\t}\n\t\treturn resources.toLocalResource(fileUri, this.environmentService.remoteAuthority, targetScheme);\n\t}\n\n\tprivate async pickNativeResources(options: IOpenDialogOptions, dialog: ITauriNativeDialogApi, schema: string): Promise<URI[] | undefined> {\n\t\tconst canSelectFiles = options.canSelectFiles !== false;\n\t\tconst canSelectFolders = options.canSelectFolders === true;\n\t\tlet directory = canSelectFolders && !canSelectFiles;\n\t\tif (canSelectFiles && canSelectFolders) {\n\t\t\tdirectory = await dialog.ask(\n\t\t\t\tlocalize('tauriChooseFolderQuestion', "Choose a folder? Select No to choose files."),\n\t\t\t\t{ title: options.title ?? localize('tauriChooseFileOrFolder', "Open File or Folder"), kind: 'info' }\n\t\t\t);\n\t\t}\n\n\t\tconst selected = await dialog.open({\n\t\t\ttitle: options.title,\n\t\t\tdefaultPath: options.defaultUri?.fsPath,\n\t\t\tmultiple: options.canSelectMany ?? false,\n\t\t\tdirectory,\n\t\t\tfilters: this.getTauriFilters(options.filters)\n\t\t});\n\t\tif (!selected) {\n\t\t\treturn undefined;\n\t\t}\n\t\tconst paths = Array.isArray(selected) ? selected : [selected];\n\t\treturn paths.map(path => this.toWorkbenchUri(path, schema));\n\t}\n\n'''
    file_dialog = insert_before_method(file_dialog, "private shouldUseSimplified(", helper_block, "native dialog bridge helpers")
else:
    print("[INFO] Workbench native dialog bridge already present; leaving fileDialogService.ts unchanged.")

if "@IPathService private readonly pathService" in abstract_dialog:
    abstract_dialog = replace_once(
        abstract_dialog,
        "@IPathService private readonly pathService",
        "@IPathService protected readonly pathService",
        "path service visibility",
    )
elif "@IPathService protected readonly pathService" not in abstract_dialog:
    raise SystemExit("[FAIL] Could not locate AbstractFileDialogService pathService member.")

# Route VS Code's normal external-opener path to the OS browser/mail handler on Tauri.
window_marker = "TAURI_EXTERNAL_URL_BRIDGE_V0_0_13"
if window_marker not in window_ts:
    pattern = re.compile(r"(openExternal: async \(href: string\) => \{\r?\n)([ \t]*)(let isAllowedOpener = false;)")
    bridge_lines = [
        "// TAURI_EXTERNAL_URL_BRIDGE_V0_0_13",
        "const tauriApi = (globalThis as typeof globalThis & {",
        "    __TAURI__?: { core?: { invoke: (command: string, args: { target: string }) => Promise<void> } };",
        "}).__TAURI__;",
        "if (tauriApi?.core?.invoke) {",
        "    let externalUrl: URL | undefined;",
        "    try {",
        "        externalUrl = new URL(href, mainWindow.location.href);",
        "    } catch {",
        "        externalUrl = undefined;",
        "    }",
        "    const isHttp = !!externalUrl && (externalUrl.protocol === 'http:' || externalUrl.protocol === 'https:');",
        "    if (externalUrl && isHttp && externalUrl.origin === mainWindow.location.origin) {",
        "        mainWindow.location.assign(externalUrl.href);",
        "        return true;",
        "    }",
        "    const isHttpExternal = !!externalUrl && isHttp && externalUrl.origin !== mainWindow.location.origin;",
        "    const isMailto = !!externalUrl && externalUrl.protocol === 'mailto:';",
        "    if (externalUrl && (isHttpExternal || isMailto)) {",
        "        try {",
        "            await tauriApi.core.invoke('open_external_url', { target: externalUrl.href });",
        "        } catch (error) {",
        "            console.error('[Code - OSS Tauri] Could not open external URL:', error);",
        "        }",
        "        return true;",
        "    }",
        "}",
    ]
    def add_bridge(match):
        indent = match.group(2)
        bridge = "\n".join(indent + line for line in bridge_lines) + "\n"
        return match.group(1) + bridge + indent + match.group(3)
    window_ts, substitutions = pattern.subn(add_bridge, window_ts, count=1)
    if substitutions != 1:
        raise SystemExit(f"[FAIL] Expected one Workbench external opener anchor, found {substitutions}.")
else:
    print("[INFO] Workbench external URL bridge already present; checking its return contract.")

# A checkout may already contain the bridge from an earlier build. Normalize
# both intercepted branches so the adapter always satisfies IExternalOpener.
if window_marker in window_ts:
    bridge_start = window_ts.find(window_marker)
    bridge_end = window_ts.find("let isAllowedOpener = false;", bridge_start)
    if bridge_end < 0:
        raise SystemExit("[FAIL] Could not locate the end of the Tauri external URL bridge.")
    bridge = window_ts[bridge_start:bridge_end]
    return_contracts = (
        re.compile(r"(mainWindow\.location\.assign\(externalUrl\.href\);\r?\n[ \t]*)return(?: true)?;"),
        re.compile(r"(console\.error\('\[Code - OSS Tauri\] Could not open external URL:', error\);\r?\n[ \t]*}\r?\n[ \t]*)return(?: true)?;"),
    )
    for pattern in return_contracts:
        matches = list(pattern.finditer(bridge))
        if len(matches) != 1:
            raise SystemExit("[FAIL] Expected one intercepted Tauri URL path with a boolean return.")
        bridge = pattern.sub(r"\1return true;", bridge, count=1)
    window_ts = window_ts[:bridge_start] + bridge + window_ts[bridge_end:]

# Tauri's notification plugin injects its own Notification Web API adapter into
# the WebView at page-load time. Do not replace window.Notification here: the
# plugin's sendNotification implementation delegates to that global constructor.

# Persist only after all structural checks have passed.
FILE_DIALOG.write_text(file_dialog, encoding="utf-8")
ABSTRACT_DIALOG.write_text(abstract_dialog, encoding="utf-8")
WINDOW_TS.write_text(window_ts, encoding="utf-8")
print("[PASS] Applied native macOS file-dialog and external-URL bridges to VS Code Workbench sources.")
print("[INFO] Review git diff before building; no Git/build/test commands were run by this script.")
