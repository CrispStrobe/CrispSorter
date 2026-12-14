import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/store', () => ({ getSetting: vi.fn(), saveSetting: vi.fn() }));

import { listFolderFiles, walkInWebview, type WebviewEntry } from './folderWalk';

const tree: Record<string, WebviewEntry[]> = {
    '/r': [
        { name: 'a.pdf', isDirectory: false, isFile: true },
        { name: 'skip.exe', isDirectory: false, isFile: true },
        { name: 'sub', isDirectory: true },
        { name: 'link-dir', isDirectory: false, isSymlink: true },
        { name: 'link.pdf', isDirectory: false, isFile: true, isSymlink: true },
    ],
    '/r/sub': [{ name: 'b.PDF', isDirectory: false, isFile: true }],
    '/r/link-dir': [{ name: 'c.pdf', isDirectory: false, isFile: true }],
};
const readDir = async (dir: string) => {
    if (!tree[dir]) throw new Error('ENOTDIR');
    return tree[dir];
};

describe('folder walk', () => {
    it('skips links by default and follows them on request', async () => {
        const skipped = await walkInWebview(readDir, '/r', new Set(['pdf']), false);
        expect(skipped.files).toEqual(['/r/a.pdf', '/r/sub/b.PDF']);
        expect(skipped.skippedLinks).toBe(2);
        const followed = await walkInWebview(readDir, '/r', new Set(['pdf']), true);
        expect(followed.files).toEqual(['/r/a.pdf', '/r/sub/b.PDF', '/r/link-dir/c.pdf', '/r/link.pdf']);
    });

    it('uses the native walk with the setting and falls back only for older backends', async () => {
        const native = vi.fn(async () => ({ files: ['/r/x.pdf'], unreadable: 0, skippedLinks: 1, duplicateLinks: 0 }));
        const result = await listFolderFiles(native as never, readDir, '/r', ['PDF'], true);
        expect(result.files).toEqual(['/r/x.pdf']);
        expect(native).toHaveBeenCalledWith('index_list_folder_files', { root: '/r', extensions: ['pdf'], followSymlinks: true });

        const old = vi.fn(async () => { throw new Error('command index_list_folder_files not found'); });
        expect((await listFolderFiles(old as never, readDir, '/r', ['pdf'], false)).files).toHaveLength(2);
        const missing = vi.fn(async () => { throw new Error('not a folder: /gone'); });
        await expect(listFolderFiles(missing as never, readDir, '/gone', ['pdf'], false)).rejects.toThrow('not a folder');
    });
});
