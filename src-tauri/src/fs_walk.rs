//! Folder walking for indexing, shared by the CLI and the desktop Library.
//!
//! Symbolic links (and Windows directory junctions) are skipped by default,
//! because they can loop, leave the selected folder or index the same file
//! twice. With `follow_symlinks`, linked files and folders are indexed; link
//! loops end at the first repeated folder, and a file reached through several
//! paths is listed once: under its own path when the walk reaches it without
//! a link, otherwise under the first path seen.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkReport {
    pub files: Vec<PathBuf>,
    /// Folders or entries that could not be read (permissions, broken links,
    /// link loops, vanished files).
    pub unreadable: usize,
    /// Links not followed because `follow_symlinks` is off.
    pub skipped_links: usize,
    /// Files reached a second time through a link and listed once.
    pub duplicate_links: usize,
}

/// Every regular file below `root`, or `root` itself when it is a file.
/// An explicitly selected root is always resolved, even if it is a link.
pub fn collect_files(root: &Path, follow_symlinks: bool) -> WalkReport {
    let mut report = WalkReport::default();
    if !root.is_dir() {
        if root.is_file() {
            report.files.push(root.to_path_buf());
        } else {
            report.unreadable += 1;
        }
        return report;
    }
    // Canonical path -> (index in `report.files`, reached without a link).
    let mut seen: HashMap<PathBuf, (usize, bool)> = HashMap::new();
    let canonical_root = if follow_symlinks { std::fs::canonicalize(root).ok() } else { None };
    let walker = jwalk::WalkDir::new(root)
        .follow_links(follow_symlinks)
        .skip_hidden(false)
        .sort(true);
    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                report.unreadable += 1;
                continue;
            }
        };
        let kind = entry.file_type();
        // Rust reports Windows junctions as symlinks too.
        if kind.is_symlink() {
            if follow_symlinks {
                // A link that jwalk could not resolve: broken or unreadable.
                report.unreadable += 1;
            } else {
                report.skipped_links += 1;
            }
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let path = entry.path();
        if follow_symlinks {
            // Canonical paths are only needed (and only paid for) when links
            // can make one file reachable under several names.
            let canonical = match std::fs::canonicalize(&path) {
                Ok(canonical) => canonical,
                Err(_) => {
                    report.unreadable += 1;
                    continue;
                }
            };
            // Without a link on the way, the canonical path is the canonical
            // root plus the path below the root. Sorted walking can reach a
            // link (`file-link.txt`) before its target (`own.txt`); the
            // target's own path wins, in the position first seen.
            let direct = canonical_root.as_ref().zip(path.strip_prefix(root).ok())
                .is_some_and(|(base, relative)| base.join(relative) == canonical);
            if let Some((index, first_direct)) = seen.get_mut(&canonical) {
                report.duplicate_links += 1;
                if direct && !*first_direct {
                    report.files[*index] = path;
                    *first_direct = true;
                }
                continue;
            }
            seen.insert(canonical, (report.files.len(), direct));
        }
        report.files.push(path);
    }
    report
}

/// Files below `root` whose extension is in `extensions` (lowercase, no dot;
/// empty = every file), for the Library's folder scan. One native walk
/// replaces a webview round trip per folder.
#[tauri::command]
pub async fn index_list_folder_files(
    root: String,
    extensions: Vec<String>,
    follow_symlinks: Option<bool>,
) -> Result<WalkReport, String> {
    let follow = follow_symlinks.unwrap_or(false);
    let wanted: HashSet<String> = extensions.into_iter()
        .map(|ext| ext.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .collect();
    tokio::task::spawn_blocking(move || {
        let root = PathBuf::from(root);
        if !root.is_dir() {
            return Err(format!("not a folder: {}", root.display()));
        }
        let mut report = collect_files(&root, follow);
        if !wanted.is_empty() {
            report.files.retain(|path| path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| wanted.contains(&ext.to_ascii_lowercase())));
        }
        Ok(report)
    })
    .await
    .map_err(|e| format!("folder walk failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link_dir(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, link).is_ok();
        #[cfg(windows)]
        return std::os::windows::fs::symlink_dir(target, link).is_ok();
    }

    fn link_file(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, link).is_ok();
        #[cfg(windows)]
        return std::os::windows::fs::symlink_file(target, link).is_ok();
    }

    #[test]
    fn plain_tree_lists_every_file_once() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("a.txt"), "a").unwrap();
        std::fs::write(dir.path().join("sub/b.txt"), "b").unwrap();
        for follow in [false, true] {
            let report = collect_files(dir.path(), follow);
            assert_eq!(report.files.len(), 2, "follow={follow}");
            assert_eq!(report.skipped_links, 0);
        }
        assert_eq!(collect_files(&dir.path().join("a.txt"), false).files.len(), 1);
        assert_eq!(collect_files(&dir.path().join("missing"), false).unreadable, 1);
    }

    #[test]
    fn links_are_skipped_by_default_and_followed_once_on_request() {
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("linked.txt"), "linked").unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("own.txt"), "own").unwrap();
        // Creating links needs Developer Mode or elevation on Windows.
        if !link_dir(outside.path(), &dir.path().join("folder-link"))
            || !link_file(&dir.path().join("own.txt"), &dir.path().join("file-link.txt"))
            || !link_dir(dir.path(), &dir.path().join("loop"))
        {
            eprintln!("skipping: this account cannot create symbolic links");
            return;
        }
        let skipped = collect_files(dir.path(), false);
        assert_eq!(skipped.files, vec![dir.path().join("own.txt")]);
        assert_eq!(skipped.skipped_links, 3);

        let followed = collect_files(dir.path(), true);
        let names: Vec<_> = followed.files.iter()
            .map(|p| p.strip_prefix(dir.path()).unwrap().to_path_buf()).collect();
        assert!(names.contains(&PathBuf::from("own.txt")), "{names:?}");
        assert!(names.contains(&Path::new("folder-link").join("linked.txt")), "{names:?}");
        // own.txt via file-link.txt and via the loop is listed only once,
        // under its own path although the sorted walk meets the link first.
        assert_eq!(followed.files.len(), 2, "{names:?}");
        assert!(!names.contains(&PathBuf::from("file-link.txt")), "{names:?}");
        assert!(followed.duplicate_links >= 1);
    }
}
