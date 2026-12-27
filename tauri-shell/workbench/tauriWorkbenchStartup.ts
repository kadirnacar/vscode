/*---------------------------------------------------------------------------------------------
 * Copyright (c) Microsoft Corporation. All rights reserved.
 * Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/
export interface IWorkbenchStartupStageLogger {
	info(message: string, details?: unknown): void;
	error(message: string, details?: unknown): void;
}
export async function runWorkbenchStartupStage<T>(stage: string, operation: () => Promise<T>, enabled: boolean, logger: IWorkbenchStartupStageLogger, now: () => number = Date.now): Promise<T> {
	if (!enabled) {
		return operation();
	}
	const startedAt = now();
	const prefix = '[Code - OSS Tauri][Workbench startup] ' + stage;
	logger.info(prefix + ' started');
	try {
		const result = await operation();
		logger.info(prefix + ' completed', { elapsedMs: Math.max(0, now() - startedAt) });
		return result;
	} catch (error) {
		logger.error(prefix + ' failed', { elapsedMs: Math.max(0, now() - startedAt), error });
		throw error;
	}
}
