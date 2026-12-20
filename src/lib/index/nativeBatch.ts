/**
 * Native queue indexing: the Rust side fingerprints and extracts several
 * files concurrently and commits them in one verified batch. Rows it cannot
 * handle come back as `fallback` and take the existing webview path.
 */

/** Formats with a native text extractor that never needs OCR. */
const NATIVE_INDEX_EXTENSIONS = new Set(['pdf', 'docx', 'epub', 'txt', 'md', 'markdown', 'html', 'htm']);

export interface NativeIndexFile { rowId: number; filePath: string }

export interface NativeIngestOutcome {
    rowId: number;
    status: 'indexed' | 'fallback' | 'error';
    docId: string | null;
    chunks: number;
    error: string | null;
}

function extension(path: string): string {
    const name = path.replace(/\\/g, '/').split('/').pop() ?? '';
    return name.includes('.') ? name.split('.').pop()!.toLowerCase() : '';
}

/**
 * Rows the native path may take. With OCR enabled, PDFs stay on the webview
 * path, which OCRs scanned pages inside otherwise digital PDFs; native
 * indexing never runs OCR.
 */
export function nativeIndexCandidates<T extends NativeIndexFile>(files: readonly T[], ocrEnabled: boolean): T[] {
    return files.filter(file => {
        const ext = extension(file.filePath);
        return NATIVE_INDEX_EXTENSIONS.has(ext) && !(ocrEnabled && ext === 'pdf');
    });
}

export interface NativeBatchResult<T> {
    indexed: { file: T; docId: string | null; chunks: number }[];
    errored: { file: T; error: string }[];
    /** Rows for the existing path, in their original order. */
    rest: T[];
}

/** Every row gets exactly one result; a row without an outcome falls back. */
export function applyNativeOutcomes<T extends NativeIndexFile>(files: readonly T[], outcomes: readonly NativeIngestOutcome[]): NativeBatchResult<T> {
    const byRow = new Map(outcomes.map(outcome => [outcome.rowId, outcome]));
    const result: NativeBatchResult<T> = { indexed: [], errored: [], rest: [] };
    for (const file of files) {
        const outcome = byRow.get(file.rowId);
        if (outcome?.status === 'indexed') result.indexed.push({ file, docId: outcome.docId, chunks: outcome.chunks });
        else if (outcome?.status === 'error') result.errored.push({ file, error: outcome.error || 'Native indexing failed' });
        else result.rest.push(file);
    }
    return result;
}
