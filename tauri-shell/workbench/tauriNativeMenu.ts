/*---------------------------------------------------------------------------------------------
 * Copyright (c) Microsoft Corporation. All rights reserved.
 * Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

import { RunOnceScheduler } from '../../base/common/async.js';
import { Disposable, toDisposable } from '../../base/common/lifecycle.js';
import { MenuId, IMenuService, MenuItemAction, MenuRegistry, SubmenuItemAction } from '../../platform/actions/common/actions.js';
import { CommandsRegistry } from '../../platform/commands/common/commands.js';
import { IContextKeyService } from '../../platform/contextkey/common/contextkey.js';
import { IKeybindingService } from '../../platform/keybinding/common/keybinding.js';
import { IOpenerService } from '../../platform/opener/common/opener.js';
import { IWorkbenchContribution, WorkbenchPhase, registerWorkbenchContribution2 } from '../common/contributions.js';
import * as nls from '../../nls.js';

const GITHUB_REPOSITORY = 'https://github.com/kadirnacar/vscode';
const GITHUB_LATEST_RELEASE = `${GITHUB_REPOSITORY}/releases/latest`;
const GITHUB_ALL_RELEASES = `${GITHUB_REPOSITORY}/releases`;
const NATIVE_MENU_EVENT = 'tauri-native-menu-command';
const CLOSE_FOLDER_ACTION_ID = 'workbench.action.closeFolder';
// TAURI_NATIVE_MENUBAR_V0_0_19

interface ITauriNativeMenuAction {
	kind: 'action';
	actionToken: string;
	title: string;
	enabled: boolean;
	checked?: boolean;
	accelerator?: string;
}

interface ITauriNativeMenuSeparator {
	kind: 'separator';
}

interface ITauriNativeMenuSubmenu {
	kind: 'submenu';
	title: string;
	items: ITauriNativeMenuItem[];
}

type ITauriNativeMenuItem = ITauriNativeMenuAction | ITauriNativeMenuSeparator | ITauriNativeMenuSubmenu;

interface ITauriNativeMenuDefinition {
	id: string;
	title: string;
	items: ITauriNativeMenuItem[];
}

interface ITauriNativeMenuModel {
	menus: ITauriNativeMenuDefinition[];
	preferences: ITauriNativeMenuItem[];
}

interface ITauriNativeMenuApi {
	core?: {
		invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
	};
	event?: {
		listen<T>(event: string, handler: (event: { payload: T }) => void): Promise<() => void>;
	};
}

interface ISerializedMenu {
	callbacks: Map<string, () => void>;
}

const NATIVE_MENUS = [
	{ id: 'file', title: nls.localize('tauriNativeMenu.file', 'File'), menuId: MenuId.MenubarFileMenu },
	{ id: 'edit', title: nls.localize('tauriNativeMenu.edit', 'Edit'), menuId: MenuId.MenubarEditMenu },
	{ id: 'selection', title: nls.localize('tauriNativeMenu.selection', 'Selection'), menuId: MenuId.MenubarSelectionMenu },
	{ id: 'view', title: nls.localize('tauriNativeMenu.view', 'View'), menuId: MenuId.MenubarViewMenu },
	{ id: 'go', title: nls.localize('tauriNativeMenu.go', 'Go'), menuId: MenuId.MenubarGoMenu },
	{ id: 'run', title: nls.localize('tauriNativeMenu.run', 'Run'), menuId: MenuId.MenubarDebugMenu },
	{ id: 'terminal', title: nls.localize('tauriNativeMenu.terminal', 'Terminal'), menuId: MenuId.MenubarTerminalMenu },
	{ id: 'window', title: nls.localize('tauriNativeMenu.window', 'Window'), menuId: undefined },
	{ id: 'help', title: nls.localize('tauriNativeMenu.help', 'Help'), menuId: MenuId.MenubarHelpMenu }
] as const;

/**
 * Mirrors VS Code's resolved MenuRegistry/IMenuService menubar contributions
 * into a native Tauri macOS menu. MenuItemAction.run() remains the command
 * execution authority, preserving command arguments and Workbench semantics.
 */
class TauriNativeMenuContribution extends Disposable implements IWorkbenchContribution {
	static readonly ID = 'workbench.contrib.tauriNativeMenu';

	private readonly nativeApi: ITauriNativeMenuApi | undefined;
	private readonly menus = new Map<string, ReturnType<IMenuService['createMenu']>>();
	private readonly callbacks = new Map<string, () => void>();
	private readonly closeFolderActionTokens = new Set<string>();
	private actionTokenCounter = 0;
	private syncInFlight = false;
	private syncPending = false;
	private readonly syncScheduler: RunOnceScheduler;

	constructor(
		@IMenuService private readonly menuService: IMenuService,
		@IContextKeyService private readonly contextKeyService: IContextKeyService,
		@IKeybindingService private readonly keybindingService: IKeybindingService
	) {
		super();
		this.syncScheduler = this._register(new RunOnceScheduler(() => this.syncNativeMenu(), 90));

		this.nativeApi = (globalThis as typeof globalThis & { __TAURI__?: ITauriNativeMenuApi }).__TAURI__;
		if (!this.nativeApi?.core?.invoke || !this.nativeApi.event?.listen) {
			return;
		}

		// These are VS Code's actual native-menubar MenuIds. The menu service
		// resolves `when`, enablement, toggles, nested menus and extension points.
		for (const entry of NATIVE_MENUS) {
			if (!entry.menuId) {
				continue;
			}
			const menu = this.menuService.createMenu(entry.menuId, this.contextKeyService, { emitEventsForSubmenuChanges: true });
			this.menus.set(entry.id, menu);
			this._register(menu);
			this._register(menu.onDidChange(() => this.syncScheduler.schedule()));
		}

		const preferences = this.menuService.createMenu(MenuId.MenubarPreferencesMenu, this.contextKeyService, { emitEventsForSubmenuChanges: true });
		this.menus.set('preferences', preferences);
		this._register(preferences);
		this._register(preferences.onDidChange(() => this.syncScheduler.schedule()));

		this.registerGitHubReleaseCommands();
		this._register(MenuRegistry.onDidChangeMenu(() => this.syncScheduler.schedule()));
		this._register(this.keybindingService.onDidUpdateKeybindings(() => this.syncScheduler.schedule()));

		void this.nativeApi.event.listen<string>(NATIVE_MENU_EVENT, event => {
			const isCloseFolderAction = this.closeFolderActionTokens.has(event.payload);
			const callback = this.callbacks.get(event.payload);
			if (isCloseFolderAction) {
				console.info('[Code - OSS Tauri][Close Folder][native-menu-event] event reached WebView', { actionToken: event.payload, callbackAvailable: !!callback });
			}
			if (callback) {
				callback();
			} else if (isCloseFolderAction) {
				console.error('[Code - OSS Tauri][Close Folder][native-menu-event] callback token is missing', event.payload);
			}
		}).then(unlisten => {
			this._register(toDisposable(unlisten));
			console.info('[Code - OSS Tauri][native-menu-event] listener ready');
		}).catch(error => {
			console.error('[Code - OSS Tauri] Could not listen for native menu actions:', error);
		});

		// Extension-contributed menubar entries can arrive after the first render.
		this.syncScheduler.schedule(600);
	}

	private registerGitHubReleaseCommands(): void {
		const checkCommand = 'workbench.action.tauri.checkForUpdates';
		const latestCommand = 'workbench.action.tauri.downloadLatestVersion';
		const releasesCommand = 'workbench.action.tauri.viewAllReleases';
		this._register(CommandsRegistry.registerCommand(checkCommand, accessor =>
			accessor.get(IOpenerService).open(GITHUB_LATEST_RELEASE, { openExternal: true })));
		this._register(CommandsRegistry.registerCommand(latestCommand, accessor =>
			accessor.get(IOpenerService).open(GITHUB_LATEST_RELEASE, { openExternal: true })));
		this._register(CommandsRegistry.registerCommand(releasesCommand, accessor =>
			accessor.get(IOpenerService).open(GITHUB_ALL_RELEASES, { openExternal: true })));

		this._register(MenuRegistry.appendMenuItem(MenuId.MenubarPreferencesMenu, {
			group: 'z_tauri_github_updates', order: 1,
			command: { id: checkCommand, title: nls.localize('tauriCheckForUpdates', 'Check for Updates on GitHub…') }
		}));
		this._register(MenuRegistry.appendMenuItem(MenuId.MenubarHelpMenu, {
			group: 'z_tauri_github_updates', order: 1,
			command: { id: latestCommand, title: nls.localize('tauriDownloadLatest', 'Download Latest Version…') }
		}));
		this._register(MenuRegistry.appendMenuItem(MenuId.MenubarHelpMenu, {
			group: 'z_tauri_github_updates', order: 2,
			command: { id: releasesCommand, title: nls.localize('tauriAllReleases', 'View All GitHub Releases…') }
		}));
	}

	private syncNativeMenu(): void {
		if (!this.nativeApi?.core?.invoke) {
			return;
		}

		// Serialize menu replacements. If context keys or extensions change while
		// a native menu is being rebuilt, run one fresh synchronization afterwards
		// rather than allowing two native set_menu calls to complete out of order.
		if (this.syncInFlight) {
			this.syncPending = true;
			return;
		}
		this.syncInFlight = true;

		const callbacks = new Map<string, () => void>();
		const serialization: ISerializedMenu = { callbacks };
		const menus: ITauriNativeMenuDefinition[] = NATIVE_MENUS.map(entry => ({
			id: entry.id,
			title: entry.title,
			items: entry.menuId ? this.serializeMenu(this.menus.get(entry.id), serialization, 0, entry.id) : []
		}));
		const model: ITauriNativeMenuModel = {
			menus,
			preferences: this.serializeMenu(this.menus.get('preferences'), serialization, 0)
		};

		// Publish callbacks before asking Rust to install the new native menu. Old
		// callbacks remain valid until replacement succeeds; unique tokens prevent
		// an old menu item from resolving to a new command during the transition.
		for (const [token, callback] of callbacks) {
			this.callbacks.set(token, callback);
		}

		void this.nativeApi.core.invoke<void>('sync_native_menubar', { model }).then(() => {
			const activeTokens = new Set(callbacks.keys());
			for (const token of this.callbacks.keys()) {
				if (!activeTokens.has(token)) {
					this.callbacks.delete(token);
					this.closeFolderActionTokens.delete(token);
				}
			}
		}).catch(error => {
			for (const token of callbacks.keys()) {
				this.callbacks.delete(token);
				this.closeFolderActionTokens.delete(token);
			}
			console.error('[Code - OSS Tauri] Could not synchronize the native VS Code menubar:', error);
		}).finally(() => {
			this.syncInFlight = false;
			if (this.syncPending) {
				this.syncPending = false;
				this.syncScheduler.schedule(0);
			}
		});
	}

	private serializeMenu(
		menu: ReturnType<IMenuService['createMenu']> | undefined,
		serialization: ISerializedMenu,
		depth: number,
		menuId?: string
	): ITauriNativeMenuItem[] {
		if (!menu || depth > 8) {
			return [];
		}
		const groups = menu.getActions();
		const isFileMenu = menuId === 'file' && depth === 0;
		const isCloseFolderAction = (action: MenuItemAction | SubmenuItemAction): action is MenuItemAction =>
			action instanceof MenuItemAction && action.label.replace(/&/g, '').trim().toLowerCase() === 'close folder';
		const canonicalCloseFolderPresent = isFileMenu && groups.some(([, actions]) =>
			actions.some(action => isCloseFolderAction(action) && action.id === 'workbench.action.closeFolder'));
		let closeFolderSerialized = false;
		const result: ITauriNativeMenuItem[] = [];
		for (const [, actions] of groups) {
			const serializedGroup = actions.map(action => {
				if (isFileMenu && canonicalCloseFolderPresent && isCloseFolderAction(action)) {
					if (action.id !== 'workbench.action.closeFolder') {
						console.warn(`[Code - OSS Tauri] Ignoring duplicate File > Close Folder label from command '${action.id}'.`);
						return undefined;
					}
					if (closeFolderSerialized) {
						console.warn('[Code - OSS Tauri] Ignoring repeated File > Close Folder contribution.');
						return undefined;
					}
					closeFolderSerialized = true;
				}
				return this.serializeAction(action, serialization, depth);
			}).filter((item): item is ITauriNativeMenuItem => !!item);
			if (serializedGroup.length === 0) {
				continue;
			}
			if (result.length > 0) {
				result.push({ kind: 'separator' });
			}
			result.push(...serializedGroup);
		}
		return result;
	}

	private serializeAction(
		action: MenuItemAction | SubmenuItemAction,
		serialization: ISerializedMenu,
		depth: number
	): ITauriNativeMenuItem | undefined {
		if (action instanceof MenuItemAction) {
			const actionToken = `workbench-menu-action-${++this.actionTokenCounter}`;
			const isCloseFolderAction = action.id === CLOSE_FOLDER_ACTION_ID;
			if (isCloseFolderAction) {
				this.closeFolderActionTokens.add(actionToken);
				console.info('[Code - OSS Tauri][Close Folder][native-menu] action serialized', { actionToken, label: action.label, enabled: action.enabled });
			}
			serialization.callbacks.set(actionToken, () => {
				if (isCloseFolderAction) {
					console.info('[Code - OSS Tauri][Close Folder][native-menu] callback invoked; calling MenuItemAction.run()', { actionToken });
					void action.run().then(() => {
						console.info('[Code - OSS Tauri][Close Folder][native-menu] MenuItemAction.run() resolved');
					}).catch(error => console.error(`[Code - OSS Tauri] Menu command '${action.id}' failed:`, error));
				} else {
					void action.run().catch(error => console.error(`[Code - OSS Tauri] Menu command '${action.id}' failed:`, error));
				}
			});
			// ResolvedKeybinding exposes getElectronMenuAccelerator() for native
			// menu items. The earlier accelerator method name is not present in
			// this fork's API and aborted serialization of the complete menu.
			// Native menus accept only one stroke; keep chords in the Workbench.
			let accelerator: string | null | undefined;
			try {
				const resolvedKeybinding = this.keybindingService.lookupKeybinding(action.id, this.contextKeyService, true);
				if (resolvedKeybinding && !resolvedKeybinding.hasMultipleChords()) {
					accelerator = resolvedKeybinding.getElectronMenuAccelerator();
				}
			} catch (error) {
				// A shortcut formatting problem must never prevent the native menu
				// tree from being installed. The item remains invokable without it.
				console.warn(`[Code - OSS Tauri] Could not resolve native accelerator for '${action.id}':`, error);
			}
			return {
				kind: 'action',
				actionToken,
				title: action.label,
				enabled: action.enabled,
				...(typeof action.checked === 'boolean' ? { checked: action.checked } : {}),
				...(accelerator ? { accelerator } : {})
			};
		}

		if (action instanceof SubmenuItemAction) {
			const submenu = this.menuService.createMenu(action.item.submenu, this.contextKeyService, { emitEventsForSubmenuChanges: true });
			try {
				return {
					kind: 'submenu',
					title: action.label,
					items: this.serializeMenu(submenu, serialization, depth + 1)
				};
			} finally {
				submenu.dispose();
			}
		}

		return undefined;
	}
}

registerWorkbenchContribution2(TauriNativeMenuContribution.ID, TauriNativeMenuContribution, WorkbenchPhase.AfterRestored);
