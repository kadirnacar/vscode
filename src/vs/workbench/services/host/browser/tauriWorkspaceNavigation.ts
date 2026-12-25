/*---------------------------------------------------------------------------------------------
 * Copyright (c) Microsoft Corporation. All rights reserved.
 * Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

export type TauriWorkspaceRoute =
	| { readonly kind: 'folder' | 'workspace'; readonly value: string }
	| undefined;

/**
 * Updates the single-window Tauri Workbench URL for a workspace transition.
 *
 * The normal browser Workbench may open a separate tab/window. Tauri has one
 * WKWebView, so it replaces the current workspace route while retaining the
 * authenticated REH origin and unrelated URL state.
 */
export function buildTauriWorkspaceNavigationUrl(
	currentUrl: URL,
	route: TauriWorkspaceRoute,
	payload?: object
): URL {
	const target = new URL(currentUrl.toString());

	for (const key of ['folder', 'workspace', 'ew', 'payload']) {
		target.searchParams.delete(key);
	}

	if (!route) {
		target.searchParams.set('ew', 'true');
	} else {
		target.searchParams.set(route.kind, route.value);
	}

	if (payload) {
		target.searchParams.set('payload', JSON.stringify(payload));
	}

	return target;
}
