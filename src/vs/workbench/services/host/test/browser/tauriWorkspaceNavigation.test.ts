/*---------------------------------------------------------------------------------------------
 * Copyright (c) Microsoft Corporation. All rights reserved.
 * Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/
import assert from 'assert';
import { buildTauriWorkspaceNavigationUrl } from '../../browser/tauriWorkspaceNavigation.js';
suite('Tauri workspace navigation', () => {
	test('Tauri close-workspace route replaces only workspace-owned query state', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&theme=dark&folder=%2FUsers%2Ftest%2Fproject&payload=%5B%5D#editor');
		const target = buildTauriWorkspaceNavigationUrl(current, undefined);
		assert.strictEqual(target.origin, current.origin);
		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('theme'), 'dark');
		assert.strictEqual(target.hash, '#editor');
		assert.strictEqual(target.searchParams.get('ew'), 'true');
		assert.strictEqual(target.searchParams.has('folder'), false);
		assert.strictEqual(target.searchParams.has('workspace'), false);
		assert.strictEqual(target.searchParams.has('payload'), false);
	});
	test('Tauri folder route replaces the previous workspace and retains session query state', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&theme=dark&workspace=%2FUsers%2Ftest%2Fproject.code-workspace');
		const target = buildTauriWorkspaceNavigationUrl(current, { kind: 'folder', value: '/Users/test/next project' });
		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('theme'), 'dark');
		assert.strictEqual(target.searchParams.get('folder'), '/Users/test/next project');
		assert.strictEqual(target.searchParams.has('workspace'), false);
		assert.strictEqual(target.searchParams.has('ew'), false);
	});
	test('Tauri workspace route replaces the folder route and preserves payload', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&folder=%2FUsers%2Ftest%2Fold-project');
		const target = buildTauriWorkspaceNavigationUrl(current, { kind: 'workspace', value: '/Users/test/project.code-workspace' }, { profile: 'Default' });
		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('workspace'), '/Users/test/project.code-workspace');
		assert.strictEqual(target.searchParams.get('payload'), JSON.stringify({ profile: 'Default' }));
		assert.strictEqual(target.searchParams.has('folder'), false);
	});
	test('empty-workspace navigation is stable when repeated', () => {
		const first = buildTauriWorkspaceNavigationUrl(new URL('http://127.0.0.1:61939/?ew=true&theme=dark'), undefined);
		const second = buildTauriWorkspaceNavigationUrl(first, undefined);
		assert.strictEqual(second.toString(), first.toString());
	});
});
