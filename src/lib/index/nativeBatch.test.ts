import { describe, expect, it } from 'vitest';
import { applyNativeOutcomes, nativeIndexCandidates, type NativeIngestOutcome } from './nativeBatch';

const file = (rowId: number, filePath: string) => ({ rowId, filePath, jobId: 'job' });

describe('native queue indexing', () => {
    it('claims native text formats and leaves the rest to the webview path', () => {
        const files = [file(1, 'C:\\docs\\A.PDF'), file(2, '/docs/b.docx'), file(3, '/docs/scan.png'),
            file(4, '/docs/archive.zip'), file(5, '/docs/notes.md'), file(6, '/docs/noext')];
        expect(nativeIndexCandidates(files, false).map(f => f.rowId)).toEqual([1, 2, 5]);
    });

    it('keeps PDFs on the OCR-capable path when OCR is enabled', () => {
        const files = [file(1, '/docs/a.pdf'), file(2, '/docs/b.epub')];
        expect(nativeIndexCandidates(files, true).map(f => f.rowId)).toEqual([2]);
    });

    it('assigns every row exactly one result and falls back when an outcome is missing', () => {
        const files = [file(1, '/a.pdf'), file(2, '/b.pdf'), file(3, '/c.pdf'), file(4, '/d.pdf')];
        const outcomes: NativeIngestOutcome[] = [
            { rowId: 1, status: 'indexed', docId: 'doc-1', chunks: 3, error: null },
            { rowId: 2, status: 'fallback', docId: null, chunks: 0, error: 'No native text layer' },
            { rowId: 3, status: 'error', docId: null, chunks: 0, error: 'changed during extraction' },
        ];
        const result = applyNativeOutcomes(files, outcomes);
        expect(result.indexed).toEqual([{ file: files[0], docId: 'doc-1', chunks: 3 }]);
        expect(result.errored).toEqual([{ file: files[2], error: 'changed during extraction' }]);
        expect(result.rest.map(f => f.rowId)).toEqual([2, 4]);
    });
});
