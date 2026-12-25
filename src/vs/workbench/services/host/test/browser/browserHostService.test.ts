/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *  Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

import assert from 'assert';
import { DeferredPromise, timeout } from '../../../../../base/common/async.js';
import { decodeBase64 } from '../../../../../base/common/buffer.js';
import { Emitter } from '../../../../../base/common/event.js';
import { URI } from '../../../../../base/common/uri.js';
import { ensureNoDisposablesAreLeakedInTestSuite } from '../../../../../base/test/common/utils.js';
import { IResourceEditorInput, ITextEditorOptions } from '../../../../../platform/editor/common/editor.js';
import { ILayoutService } from '../../../../../platform/layout/browser/layoutService.js';
import { EditorCloseContext, IEditorCloseEvent, IUntypedEditorInput } from '../../../../common/editor.js';
import { BrowserHostService } from '../../browser/browserHostService.js';
import { buildTauriWorkspaceNavigationUrl } from '../../browser/tauriWorkspaceNavigation.js';
import { TestEditorService, TestFileEditorInput, TestLayoutService, workbenchInstantiationService } from '../../../../test/browser/workbenchTestServices.js';
import { TestFileService } from '../../../../test/common/workbenchTestServices.js';

class WaitTestEditorService extends TestEditorService {

	private readonly _onDidCloseEditorEmitter = this._register(new Emitter<IEditorCloseEvent>());
	override readonly onDidCloseEditor = this._onDidCloseEditorEmitter.event;

	readonly opened = new DeferredPromise<IUntypedEditorInput[]>();

	override async openEditors(editors: IUntypedEditorInput[]) {
		this.opened.complete(editors);

		return [];
	}

	close(resource: URI): void {
		this._onDidCloseEditorEmitter.fire({ editor: this._register(new TestFileEditorInput(resource, 'testEditorInput')), groupId: 0, context: EditorCloseContext.UNKNOWN, index: 0, sticky: false });
	}
}

class WaitTestFileService extends TestFileService {

	readonly deleted: URI[] = [];

	override async del(resource: URI): Promise<void> {
		this.deleted.push(resource);
	}
}

suite('BrowserHostService', () => {

	const disposables = ensureNoDisposablesAreLeakedInTestSuite();

	test('reads screenshot bytes when Blob.bytes is unavailable', async () => {
		const png = decodeBase64('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=');
		const blob = new Blob([new Uint8Array(png.buffer)], { type: 'image/png' });
		Object.defineProperty(blob, 'bytes', { value: undefined });

		const screenshot = await BrowserHostService.screenshotFromCanvas({ toBlob: callback => callback(blob) });
		assert.deepStrictEqual(screenshot.buffer, png.buffer);
	});

	test('rejects a screenshot when the canvas produces no blob', async () => {
		await assert.rejects(BrowserHostService.screenshotFromCanvas({ toBlob: callback => callback(null) }), /Failed to create blob from canvas/);
	});

	test('Tauri close-workspace route retains the connection token and unrelated query state', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&theme=dark&folder=%2FUsers%2Ftest%2Fproject&payload=%5B%5D');
		const target = buildTauriWorkspaceNavigationUrl(current, undefined);

		assert.strictEqual(target.origin, current.origin);
		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('theme'), 'dark');
		assert.strictEqual(target.searchParams.get('ew'), 'true');
		assert.strictEqual(target.searchParams.has('folder'), false);
		assert.strictEqual(target.searchParams.has('workspace'), false);
		assert.strictEqual(target.searchParams.has('payload'), false);
	});

	test('Tauri folder route replaces the previous workspace while retaining the token', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&workspace=%2FUsers%2Ftest%2Fproject.code-workspace');
		const target = buildTauriWorkspaceNavigationUrl(current, { kind: 'folder', value: '/Users/test/next project' });

		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('folder'), '/Users/test/next project');
		assert.strictEqual(target.searchParams.has('workspace'), false);
		assert.strictEqual(target.searchParams.has('ew'), false);
	});

	test('Tauri workspace route replaces the previous folder and serializes payload', () => {
		const current = new URL('http://127.0.0.1:61939/?tkn=secret-token&folder=%2FUsers%2Ftest%2Fold-project');
		const target = buildTauriWorkspaceNavigationUrl(
			current,
			{ kind: 'workspace', value: '/Users/test/project.code-workspace' },
			{ profile: 'Default' }
		);

		assert.strictEqual(target.searchParams.get('tkn'), 'secret-token');
		assert.strictEqual(target.searchParams.get('workspace'), '/Users/test/project.code-workspace');
		assert.strictEqual(target.searchParams.get('payload'), JSON.stringify({ profile: 'Default' }));
		assert.strictEqual(target.searchParams.has('folder'), false);
	});

		const fileService = new WaitTestFileService();
		const editorService = disposables.add(new WaitTestEditorService());
		const instantiationService = workbenchInstantiationService({
			fileService: () => fileService,
			editorService: () => editorService
		}, disposables);
		instantiationService.stub(ILayoutService, new TestLayoutService());

		const hostService = disposables.add(instantiationService.createInstance(BrowserHostService));
		const waitMarkerFileURI = URI.file('/tmp/wait-marker');

		await hostService.openWindow([{ fileUri: URI.file('/workspace/README.md:3:5') }], { gotoLineMode: true, waitMarkerFileURI });

		const opened = await editorService.opened.p;
		editorService.close(URI.file('/workspace/README.md'));
		await timeout(0);

		assert.deepStrictEqual({
			opened: opened.map(editor => ({ resource: (editor as IResourceEditorInput).resource.toString(), selection: (editor.options as ITextEditorOptions | undefined)?.selection })),
			deleted: fileService.deleted.map(resource => resource.toString())
		}, {
			opened: [{ resource: URI.file('/workspace/README.md').toString(), selection: { startLineNumber: 3, startColumn: 5 } }],
			deleted: [waitMarkerFileURI.toString()]
		});
	});
});
