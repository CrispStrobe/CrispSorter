import { invoke } from '@tauri-apps/api/core';
import { runOperation } from '../operationLog';
import type { ExtractionOptions, ExtractionResult } from './index';
import { nativeExtractionResult, requireNativePath } from './nativePath';
import { nativeOcrOptions } from './nativeOptions';

/** Mail attachments share the bounded document pipeline; presentations and Office files are read natively. */
export async function extractNativeText(name: string, path: string | undefined, options: ExtractionOptions = {}): Promise<ExtractionResult> {
    const ext = name.split('.').at(-1)?.toLowerCase() ?? '';
    const mail = ['eml', 'mbox'].includes(ext);
    return runOperation('document.extract', { kind: mail ? 'mail' : ext === 'pptx' ? 'presentation' : 'office', backend: 'native' }, async operation => {
        options.signal?.throwIfAborted();
        const localPath = requireNativePath(path, 'Mail, presentation and Office');
        operation.stage('dispatching');
        const result = await invoke<unknown>('native_extract_text', { path: localPath,
            ...(mail ? { options: await nativeOcrOptions(options) } : {}) });
        // Cancelling the waiting UI discards the late result; it does not stop an
        // already running native format parser.
        if (options.signal?.aborted) { operation.cancel(); options.signal.throwIfAborted(); }
        return nativeExtractionResult(result, 'native text');
    }, result => ({ characters: result.text.length, count: result.members?.length ?? 0 }));
}
