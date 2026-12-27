/*---------------------------------------------------------------------------------------------
 * Copyright (c) Microsoft Corporation. All rights reserved.
 * Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/
import assert from 'assert';
import { runWorkbenchStartupStage, IWorkbenchStartupStageLogger } from '../../browser/tauriWorkbenchStartup.js';
suite('Workbench startup stage diagnostics', () => {
	test('does not add diagnostic logging outside Tauri', async () => {
		const events: string[] = [];
		const logger: IWorkbenchStartupStageLogger = { info: message => events.push(message), error: message => events.push(message) };
		const result = await runWorkbenchStartupStage('initServices', async () => 42, false, logger);
		assert.strictEqual(result, 42);
		assert.deepStrictEqual(events, []);
	});
	test('records completion and elapsed time for a Tauri startup stage', async () => {
		const events: Array<{ level: string; message: string; details?: unknown }> = [];
		const logger: IWorkbenchStartupStageLogger = {
			info: (message, details) => events.push({ level: 'info', message, details }),
			error: (message, details) => events.push({ level: 'error', message, details })
		};
		let clock = 100;
		const result = await runWorkbenchStartupStage('indexedDB.open', async () => { clock = 137; return 'ready'; }, true, logger, () => clock);
		assert.strictEqual(result, 'ready');
		assert.deepStrictEqual(events.map(event => event.message), [
			'[Code - OSS Tauri][Workbench startup] indexedDB.open started',
			'[Code - OSS Tauri][Workbench startup] indexedDB.open completed'
		]);
		assert.deepStrictEqual(events[1].details, { elapsedMs: 37 });
	});
	test('records a failed stage and rethrows the original error', async () => {
		const events: Array<{ level: string; message: string; details?: unknown }> = [];
		const logger: IWorkbenchStartupStageLogger = {
			info: (message, details) => events.push({ level: 'info', message, details }),
			error: (message, details) => events.push({ level: 'error', message, details })
		};
		const failure = new Error('workspace initialization failed');
		await assert.rejects(runWorkbenchStartupStage('workspaceService.initialize', async () => { throw failure; }, true, logger), error => error === failure);
		assert.strictEqual(events.length, 2);
		assert.strictEqual(events[0].message, '[Code - OSS Tauri][Workbench startup] workspaceService.initialize started');
		assert.strictEqual(events[1].message, '[Code - OSS Tauri][Workbench startup] workspaceService.initialize failed');
		assert.strictEqual((events[1].details as { error: unknown }).error, failure);
	});
});
