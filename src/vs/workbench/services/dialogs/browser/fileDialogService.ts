/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *  Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

import { IPickAndOpenOptions, ISaveDialogOptions, IOpenDialogOptions, IFileDialogService, FileFilter, IPromptButton } from '../../../../platform/dialogs/common/dialogs.js';
import { URI } from '../../../../base/common/uri.js';
import { InstantiationType, registerSingleton } from '../../../../platform/instantiation/common/extensions.js';
import { AbstractFileDialogService } from './abstractFileDialogService.js';
import { Schemas } from '../../../../base/common/network.js';
import { memoize } from '../../../../base/common/decorators.js';
import { HTMLFileSystemProvider } from '../../../../platform/files/browser/htmlFileSystemProvider.js';
import { localize } from '../../../../nls.js';
import { getMediaOrTextMime } from '../../../../base/common/mime.js';
import * as resources from '../../../../base/common/resources.js';
import { getActiveWindow, triggerDownload, triggerUpload } from '../../../../base/browser/dom.js';
import Severity from '../../../../base/common/severity.js';
import { VSBuffer } from '../../../../base/common/buffer.js';
import { extractFileListData } from '../../../../platform/dnd/browser/dnd.js';
import { Iterable } from '../../../../base/common/iterator.js';
import { WebFileSystemAccess } from '../../../../platform/files/browser/webFileSystemAccess.js';
import { EmbeddedCodeEditorWidget } from '../../../../editor/browser/widget/codeEditor/embeddedCodeEditorWidget.js';
import { getErrorMessage } from '../../../../base/common/errors.js';


interface ITauriNativeDialogFilter {
	name: string;
	extensions: string[];
}

interface ITauriNativeDialogApi {
	open(options: {
		title?: string;
		defaultPath?: string;
		filters?: ITauriNativeDialogFilter[];
		multiple?: boolean;
		directory?: boolean;
	}): Promise<string | string[] | null>;
	save(options: {
		title?: string;
		defaultPath?: string;
		filters?: ITauriNativeDialogFilter[];
	}): Promise<string | null>;
	ask(message: string, options?: { title?: string; kind?: 'info' | 'warning' | 'error' }): Promise<boolean>;
}

interface ITauriGlobalForDialogs {
	dialog?: ITauriNativeDialogApi;
}

export class FileDialogService extends AbstractFileDialogService implements IFileDialogService {

	@memoize
	private get fileSystemProvider(): HTMLFileSystemProvider {
		return this.fileService.getProvider(Schemas.file) as HTMLFileSystemProvider;
	}

	async pickFileFolderAndOpen(options: IPickAndOpenOptions): Promise<void> {
		const schema = this.getFileSystemSchema(options);

		if (!options.defaultUri) {
			options.defaultUri = await this.defaultFilePath(schema);
		}

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const [uri] = await this.pickNativeResources({
				canSelectFiles: true,
				canSelectFolders: true,
				canSelectMany: false,
				defaultUri: options.defaultUri,
				title: localize('tauriOpenFileOrFolder', "Open File or Folder")
			}, tauriDialog, schema) ?? [];
			if (uri) {
				const stat = await this.fileService.stat(uri);
				if (stat.isDirectory) {
					await this.hostService.openWindow([{ folderUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
				} else {
					this.addFileToRecentlyOpened(uri);
					if (options.forceNewWindow) {
						await this.hostService.openWindow([{ fileUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
					} else {
						await this.editorService.openEditors([{ resource: uri, options: { pinned: true } }], undefined, { validateTrust: true });
					}
				}
			}
			return;
		}

if (this.shouldUseSimplified(schema)) {
			return super.pickFileFolderAndOpenSimplified(schema, options, false);
		}

		throw new Error(localize('pickFolderAndOpen', "Can't open folders, try adding a folder to the workspace instead."));
	}

	protected override addFileSchemaIfNeeded(schema: string, isFolder: boolean): string[] {
		return (schema === Schemas.untitled) ? [Schemas.file]
			: (((schema !== Schemas.file) && (!isFolder || (schema !== Schemas.vscodeRemote))) ? [schema, Schemas.file] : [schema]);
	}

	async pickFileAndOpen(options: IPickAndOpenOptions): Promise<void> {
		const schema = this.getFileSystemSchema(options);

		if (!options.defaultUri) {
			options.defaultUri = await this.defaultFilePath(schema);
		}

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const [uri] = await this.pickNativeResources({ ...options, canSelectFiles: true, canSelectFolders: false, canSelectMany: false }, tauriDialog, schema) ?? [];
			if (uri) {
				this.addFileToRecentlyOpened(uri);
				if (options.forceNewWindow) {
					await this.hostService.openWindow([{ fileUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
				} else {
					await this.editorService.openEditors([{ resource: uri, options: { pinned: true } }], undefined, { validateTrust: true });
				}
			}
			return;
		}

if (this.shouldUseSimplified(schema)) {
			return super.pickFileAndOpenSimplified(schema, options, false);
		}

		const activeWindow = getActiveWindow();
		if (!WebFileSystemAccess.supported(activeWindow)) {
			return this.showUnsupportedBrowserWarning('open');
		}

		let fileHandle: FileSystemHandle | undefined = undefined;
		try {
			([fileHandle] = await activeWindow.showOpenFilePicker({ multiple: false }));
		} catch (error) {
			return; // `showOpenFilePicker` will throw an error when the user cancels
		}

		if (!WebFileSystemAccess.isFileSystemFileHandle(fileHandle)) {
			return;
		}

		const uri = await this.fileSystemProvider.registerFileHandle(fileHandle);

		this.addFileToRecentlyOpened(uri);

		await this.openerService.open(uri, { fromUserGesture: true, editorOptions: { pinned: true } });
	}

	async pickFolderAndOpen(options: IPickAndOpenOptions): Promise<void> {
		const schema = this.getFileSystemSchema(options);

		if (!options.defaultUri) {
			options.defaultUri = await this.defaultFolderPath(schema);
		}

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const [uri] = await this.pickNativeResources({ ...options, canSelectFiles: false, canSelectFolders: true, canSelectMany: false }, tauriDialog, schema) ?? [];
			if (uri) {
				await this.hostService.openWindow([{ folderUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
			}
			return;
		}

if (this.shouldUseSimplified(schema)) {
			return super.pickFolderAndOpenSimplified(schema, options);
		}

		throw new Error(localize('pickFolderAndOpen', "Can't open folders, try adding a folder to the workspace instead."));
	}

	async pickWorkspaceAndOpen(options: IPickAndOpenOptions): Promise<void> {
		options.availableFileSystems = this.getWorkspaceAvailableFileSystems(options);
		const schema = this.getFileSystemSchema(options);

		if (!options.defaultUri) {
			options.defaultUri = await this.defaultWorkspacePath(schema);
		}

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const [uri] = await this.pickNativeResources({
				canSelectFiles: true,
				canSelectFolders: false,
				canSelectMany: false,
				defaultUri: options.defaultUri,
				title: localize('tauriOpenWorkspace', "Open Workspace"),
				filters: [{ name: localize('workspaceFilter', "Workspace"), extensions: ['code-workspace'] }]
			}, tauriDialog, schema) ?? [];
			if (uri) {
				await this.hostService.openWindow([{ workspaceUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
			}
			return;
		}

if (this.shouldUseSimplified(schema)) {
			return super.pickWorkspaceAndOpenSimplified(schema, options);
		}

		throw new Error(localize('pickWorkspaceAndOpen', "Can't open workspaces, try adding a folder to the workspace instead."));
	}

	async pickFileToSave(defaultUri: URI, availableFileSystems?: string[]): Promise<URI | undefined> {
		const schema = this.getFileSystemSchema({ defaultUri, availableFileSystems });

		const options = this.getPickFileToSaveDialogOptions(defaultUri, availableFileSystems);
				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const path = await tauriDialog.save({
				title: options.title,
				defaultPath: defaultUri.fsPath,
				filters: this.getTauriFilters(options.filters)
			});
			return path ? this.toWorkbenchUri(path, schema) : undefined;
		}

if (this.shouldUseSimplified(schema)) {
			return super.pickFileToSaveSimplified(schema, options);
		}

		const activeWindow = getActiveWindow();
		if (!WebFileSystemAccess.supported(activeWindow)) {
			return this.showUnsupportedBrowserWarning('save');
		}

		let fileHandle: FileSystemHandle | undefined = undefined;
		const startIn = Iterable.first(this.fileSystemProvider.directories);

		try {
			fileHandle = await activeWindow.showSaveFilePicker({ types: this.getFilePickerTypes(options.filters), ...{ suggestedName: resources.basename(defaultUri), startIn } });
		} catch (error) {
			return; // `showSaveFilePicker` will throw an error when the user cancels
		}

		if (!WebFileSystemAccess.isFileSystemFileHandle(fileHandle)) {
			return undefined;
		}

		return this.fileSystemProvider.registerFileHandle(fileHandle);
	}

	private getFilePickerTypes(filters?: FileFilter[]): FilePickerAcceptType[] | undefined {
		return filters?.filter(filter => {
			return !((filter.extensions.length === 1) && ((filter.extensions[0] === '*') || filter.extensions[0] === ''));
		}).map((filter): FilePickerAcceptType => {
			const accept: Record<MIMEType, FileExtension[]> = {};
			const extensions = filter.extensions.filter(ext => (ext.indexOf('-') < 0) && (ext.indexOf('*') < 0) && (ext.indexOf('_') < 0));
			accept[(getMediaOrTextMime(`fileName.${filter.extensions[0]}`) ?? 'text/plain') as MIMEType] = extensions.map(ext => ext.startsWith('.') ? ext : `.${ext}`) as FileExtension[];
			return {
				description: filter.name,
				accept
			};
		});
	}

	async showSaveDialog(options: ISaveDialogOptions): Promise<URI | undefined> {
		const schema = this.getFileSystemSchema(options);

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			const path = await tauriDialog.save({
				title: options.title,
				defaultPath: options.defaultUri?.fsPath,
				filters: this.getTauriFilters(options.filters)
			});
			return path ? this.toWorkbenchUri(path, schema) : undefined;
		}

if (this.shouldUseSimplified(schema)) {
			return super.showSaveDialogSimplified(schema, options);
		}

		const activeWindow = getActiveWindow();
		if (!WebFileSystemAccess.supported(activeWindow)) {
			return this.showUnsupportedBrowserWarning('save');
		}

		let fileHandle: FileSystemHandle | undefined = undefined;
		const startIn = Iterable.first(this.fileSystemProvider.directories);

		try {
			fileHandle = await activeWindow.showSaveFilePicker({ types: this.getFilePickerTypes(options.filters), ...options.defaultUri ? { suggestedName: resources.basename(options.defaultUri) } : undefined, ...{ startIn } });
		} catch (error) {
			return undefined; // `showSaveFilePicker` will throw an error when the user cancels
		}

		if (!WebFileSystemAccess.isFileSystemFileHandle(fileHandle)) {
			return undefined;
		}

		return this.fileSystemProvider.registerFileHandle(fileHandle);
	}

	async showOpenDialog(options: IOpenDialogOptions): Promise<URI[] | undefined> {
		const schema = this.getFileSystemSchema(options);

				const tauriDialog = this.getTauriDialog(schema);
		if (tauriDialog) {
			return this.pickNativeResources(options, tauriDialog, schema);
		}

if (this.shouldUseSimplified(schema)) {
			return super.showOpenDialogSimplified(schema, options);
		}

		const activeWindow = this.getFilePickerWindow();
		if (!WebFileSystemAccess.supported(activeWindow)) {
			return this.showUnsupportedBrowserWarning('open');
		}

		const uris: URI[] = [];
		const startIn = await this.getFilePickerStartIn(options.defaultUri) ?? 'documents';

		try {
			if (options.canSelectFiles) {
				const handles = await activeWindow.showOpenFilePicker({ multiple: options.canSelectMany ?? false, types: this.getFilePickerTypes(options.filters), ...{ startIn } });
				for (const handle of handles) {
					if (WebFileSystemAccess.isFileSystemFileHandle(handle)) {
						uris.push(await this.fileSystemProvider.registerFileHandle(handle));
					}
				}
			} else {
				const handle = await activeWindow.showDirectoryPicker({ ...{ startIn } });
				uris.push(await this.fileSystemProvider.registerDirectoryHandle(handle));
			}
		} catch (error) {
			// ignore - `showOpenFilePicker` / `showDirectoryPicker` will throw an error when the user cancels
		}

		return uris.length ? uris : undefined;
	}

	protected getFilePickerWindow(): Window & typeof globalThis {
		return getActiveWindow();
	}

	private async getFilePickerStartIn(defaultUri: URI | undefined): Promise<FileSystemDirectoryHandle | undefined> {
		if (defaultUri) {
			try {
				const handle = await this.fileSystemProvider.getDirectoryHandle(defaultUri);
				if (handle) {
					return handle;
				}
			} catch (error) {
				this.logService.debug(`[FileDialogService] Failed to resolve default URI to a directory handle: ${getErrorMessage(error)}`);
			}
		}

		return Iterable.first(this.fileSystemProvider.directories);
	}

	private async showUnsupportedBrowserWarning(context: 'save' | 'open'): Promise<undefined> {

		// When saving, try to just download the contents
		// of the active text editor if any as a workaround
		if (context === 'save') {
			const activeCodeEditor = this.codeEditorService.getActiveCodeEditor();
			if (!(activeCodeEditor instanceof EmbeddedCodeEditorWidget)) {
				const activeTextModel = activeCodeEditor?.getModel();
				if (activeTextModel) {
					triggerDownload(VSBuffer.fromString(activeTextModel.getValue()).buffer, resources.basename(activeTextModel.uri));
					return;
				}
			}
		}

		// Otherwise inform the user about options

		const buttons: IPromptButton<void>[] = [
			{
				label: localize({ key: 'openRemote', comment: ['&& denotes a mnemonic'] }, "&&Open Remote..."),
				run: async () => { await this.commandService.executeCommand('workbench.action.remote.showMenu'); }
			},
			{
				label: localize({ key: 'learnMore', comment: ['&& denotes a mnemonic'] }, "&&Learn More"),
				run: async () => { await this.openerService.open('https://aka.ms/VSCodeWebLocalFileSystemAccess'); }
			}
		];
		if (context === 'open') {
			buttons.push({
				label: localize({ key: 'openFiles', comment: ['&& denotes a mnemonic'] }, "Open &&Files..."),
				run: async () => {
					const files = await triggerUpload();
					if (files) {
						const filesData = (await this.instantiationService.invokeFunction(accessor => extractFileListData(accessor, files))).filter(fileData => !fileData.isDirectory);
						if (filesData.length > 0) {
							this.editorService.openEditors(filesData.map(fileData => {
								return {
									resource: fileData.resource,
									contents: fileData.contents?.toString(),
									options: { pinned: true }
								};
							}));
						}
					}
				}
			});
		}

		await this.dialogService.prompt({
			type: Severity.Warning,
			message: localize('unsupportedBrowserMessage', "Opening Local Folders is Unsupported"),
			detail: localize('unsupportedBrowserDetail', "Your browser doesn't support opening local folders.\nYou can either open single files or open a remote repository."),
			buttons
		});

		return undefined;
	}

		// TAURI_NATIVE_DIALOG_BRIDGE_V0_0_13
	private getTauriDialog(schema: string): ITauriNativeDialogApi | undefined {
		if (schema !== Schemas.file && schema !== Schemas.vscodeRemote) {
			return undefined;
		}
		return (globalThis as typeof globalThis & { __TAURI__?: ITauriGlobalForDialogs }).__TAURI__?.dialog;
	}

	private getTauriFilters(filters?: FileFilter[]): ITauriNativeDialogFilter[] | undefined {
		const result = filters?.map(filter => ({
			name: filter.name,
			extensions: filter.extensions
				.filter(extension => !!extension && extension !== '*' && !extension.includes('*'))
				.map(extension => extension.replace(/^\./, ''))
		})).filter(filter => filter.extensions.length > 0);
		return result?.length ? result : undefined;
	}

	private toWorkbenchUri(path: string, schema: string): URI {
		const fileUri = URI.file(path);
		const targetScheme = this.pathService.defaultUriScheme;
		if (schema === Schemas.file && targetScheme === Schemas.file) {
			return fileUri;
		}
		return resources.toLocalResource(fileUri, this.environmentService.remoteAuthority, targetScheme);
	}

	private async pickNativeResources(options: IOpenDialogOptions, dialog: ITauriNativeDialogApi, schema: string): Promise<URI[] | undefined> {
		const canSelectFiles = options.canSelectFiles !== false;
		const canSelectFolders = options.canSelectFolders === true;
		let directory = canSelectFolders && !canSelectFiles;
		if (canSelectFiles && canSelectFolders) {
			directory = await dialog.ask(
				localize('tauriChooseFolderQuestion', "Choose a folder? Select No to choose files."),
				{ title: options.title ?? localize('tauriChooseFileOrFolder', "Open File or Folder"), kind: 'info' }
			);
		}

		const selected = await dialog.open({
			title: options.title,
			defaultPath: options.defaultUri?.fsPath,
			multiple: options.canSelectMany ?? false,
			directory,
			filters: this.getTauriFilters(options.filters)
		});
		if (!selected) {
			return undefined;
		}
		const paths = Array.isArray(selected) ? selected : [selected];
		return paths.map(path => this.toWorkbenchUri(path, schema));
	}

private shouldUseSimplified(scheme: string): boolean {
		return ![Schemas.file, Schemas.vscodeUserData, Schemas.tmp].includes(scheme);
	}
}

registerSingleton(IFileDialogService, FileDialogService, InstantiationType.Delayed);
