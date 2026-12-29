/**
 * Folder walking for the Library, the catalog and the metadata-only scan.
 *
 * Symbolic links and junctions are skipped unless the user enables
 * "follow links": they can loop, leave the selected folder or add the same
 * file twice. The desktop backend walks a folder in one native call; the
 * webview walk remains for runtimes without that command.
 */
import { getSetting, saveSetting } from '$lib/store';

export const FOLLOW_SYMLINKS_KEY = 'followSymlinks';

export async function loadFollowSymlinks(): Promise<boolean> {
    try { return (await getSetting(FOLLOW_SYMLINKS_KEY, false)) === true; } catch { return false; }
}

export async function saveFollowSymlinks(value: boolean): Promise<void> {
    await saveSetting(FOLLOW_SYMLINKS_KEY, value);
}

export interface FolderFiles {
    files: string[];
    unreadable: number;
    skippedLinks: number;
    duplicateLinks: number;
}

type Invoke = <T>(command: string, args?: Record<string, unknown>) => Promise<T>;

export interface WebviewEntry { name?: string; isDirectory: boolean; isFile?: boolean; isSymlink?: boolean }
type ReadDir = (dir: string) => Promise<WebviewEntry[]>;

/** Webview fallback with the same link policy as the native walk. */
export async function walkInWebview(
    readDir: ReadDir, root: string, wanted: Set<string>, followSymlinks: boolean,
): Promise<FolderFiles> {
    const result: FolderFiles = { files: [], unreadable: 0, skippedLinks: 0, duplicateLinks: 0 };
    const visited = new Set<string>();
    async function collect(dir: string, depth: number) {
        // Without real paths a link loop can only be bounded, not detected.
        if (depth > 64 || visited.has(dir)) { result.unreadable++; return; }
        visited.add(dir);
        let items: WebviewEntry[];
        try { items = await readDir(dir); } catch { result.unreadable++; return; }
        for (const item of items) {
            const path = `${dir}/${item.name}`;
            if (item.isSymlink && !followSymlinks) { result.skippedLinks++; continue; }
            if (item.isDirectory || (item.isSymlink && !item.isFile && await isDir(readDir, path))) {
                await collect(path, depth + 1);
            } else {
                const ext = item.name?.split('.').pop()?.toLowerCase() ?? '';
                if (wanted.size === 0 || wanted.has(ext)) result.files.push(path);
            }
        }
    }
    await collect(root, 0);
    return result;
}

async function isDir(readDir: ReadDir, path: string): Promise<boolean> {
    try { await readDir(path); return true; } catch { return false; }
}

export async function listFolderFiles(
    invoke: Invoke, readDir: ReadDir, root: string, extensions: Iterable<string>, followSymlinks: boolean,
): Promise<FolderFiles> {
    const wanted = new Set([...extensions].map(ext => ext.toLowerCase()));
    try {
        const report = await invoke<FolderFiles>('index_list_folder_files', {
            root, extensions: [...wanted], followSymlinks,
        });
        if (Array.isArray(report?.files)) return report;
    } catch (error) {
        // A missing folder is a real error; an older backend falls back.
        if (String(error).includes('not a folder')) throw error;
    }
    return walkInWebview(readDir, root, wanted, followSymlinks);
}
