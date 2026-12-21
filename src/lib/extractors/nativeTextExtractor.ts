import { invoke } from '@tauri-apps/api/core';
import { runOperation } from '../operationLog';
import type { ExtractionOptions, ExtractionResult } from './index';
import { nativeExtractionResult, requireNativePath } from './nativePath';
import { nativeOcrOptions } from './nativeOptions';

/** Formats whose embedded previews can be recognised when OCR is enabled. */
const PREVIEW_OCR_EXTENSIONS = ['indd', 'indt', 'eps', 'epsf', 'epsi', 'ps'];

/** Mail attachments share the bounded document pipeline; presentations, Office and publishing files are read natively. */
export async function extractNativeText(name: string, path: string | undefined, options: ExtractionOptions = {}): Promise<ExtractionResult> {
    const ext = name.split('.').at(-1)?.toLowerCase() ?? '';
    const mail = ['eml', 'mbox', 'msg'].includes(ext);
    const withOptions = mail || PREVIEW_OCR_EXTENSIONS.includes(ext);
    return runOperation('document.extract', { kind: mail ? 'mail' : ext === 'pptx' ? 'presentation' : 'office', backend: 'native' }, async operation => {
        options.signal?.throwIfAborted();
        const localPath = requireNativePath(path, 'Mail, presentation, Office and publishing');
        operation.stage('dispatching');
        const result = await invoke<unknown>('native_extract_text', { path: localPath,
            ...(withOptions ? { options: await nativeOcrOptions(options) } : {}) });
        // Cancelling the waiting UI discards the late result; it does not stop an
        // already running native format parser.
        if (options.signal?.aborted) { operation.cancel(); options.signal.throwIfAborted(); }
        return nativeExtractionResult(result, 'native text');
    }, result => ({ characters: result.text.length, count: result.members?.length ?? 0 }));
}
