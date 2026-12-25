//! Translated from pi-web lib/file-upload-client.ts.
//!
//! Browser side of `POST /api/files/[...path]?type=upload`; mirrors
//! `lib/file-upload.ts`. File/DOM objects are modelled by `FileInfo`.
//!
//! TODO(untranslated): uploadFiles — `FormData`, `XMLHttpRequest` and progress
//! events are browser host APIs. The URL, total limit and result handling are
//! translated. readDroppedFolder likewise reads the File and Directory Entries
//! API; `collect_dropped_items` takes the already-read folder contents.

use crate::lib::file_fuzzy::{build_at_mentions_text, FileIndexEntry};
use crate::lib::file_paths::encode_file_path_for_api;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadConflictStrategy {
    Error,
    Overwrite,
    Skip,
}

impl UploadConflictStrategy {
    pub fn id(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Overwrite => "overwrite",
            Self::Skip => "skip",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadError {
    pub name: String,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct UploadResponse {
    pub uploaded: Option<Vec<String>>,
    pub skipped: Option<Vec<String>>,
    pub errors: Option<Vec<UploadError>>,
    pub conflicts: Option<Vec<String>>,
    pub non_replaceable: Option<Vec<String>>,
    pub error: Option<String>,
}

/// The `File` fields an upload reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub mime_type: String,
    /// `webkitRelativePath`, empty when not set.
    pub webkit_relative_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadItem {
    pub file: FileInfo,
    pub path: String,
}

/// What one upload may total, checked here before anything is sent.
pub const MAX_UPLOAD_TOTAL_BYTES: u64 = 100 * 1024 * 1024;

pub fn upload_total_bytes(items: &[UploadItem]) -> u64 {
    items.iter().fold(0u64, |total, item| total.saturating_add(item.file.size))
}

/// `fileUploadItems`: files written under their own names.
pub fn file_upload_items(files: &[FileInfo]) -> Vec<UploadItem> {
    files.iter().map(|file| UploadItem { file: file.clone(), path: file.name.clone() }).collect()
}

/// `isHiddenEntryName`: dot entries are left out of an uploaded folder.
pub fn is_hidden_entry_name(name: &str) -> bool {
    name.starts_with('.')
}

/// `pickedFolderItems`: dot entries inside the chosen folder are skipped.
pub fn picked_folder_items(files: &[FileInfo]) -> Vec<UploadItem> {
    let mut items = Vec::new();
    for file in files {
        let relative = if file.webkit_relative_path.is_empty() {
            file.name.clone()
        } else {
            file.webkit_relative_path.clone()
        };
        let hidden_inside = relative.split('/').skip(1).any(is_hidden_entry_name);
        if hidden_inside {
            continue;
        }
        items.push(UploadItem { file: file.clone(), path: relative });
    }
    items
}

/// The endpoint `uploadFiles` posts to.
pub fn upload_endpoint(target_directory: &str, strategy: UploadConflictStrategy) -> String {
    format!(
        "/api/files/{}?type=upload&conflict={}",
        encode_file_path_for_api(target_directory),
        strategy.id()
    )
}

/// The progress percentage reported for `loaded / total`.
pub fn upload_progress_percent(loaded: u64, total: u64, length_computable: bool) -> Option<u32> {
    if !length_computable || total == 0 {
        return None;
    }
    Some(((loaded as f64 / total as f64) * 100.0).round() as u32)
}

/// One file or folder dropped onto the chat or the explorer.
#[derive(Clone, Debug, PartialEq)]
pub enum DroppedItem {
    File(UploadItem),
    Folder { name: String, files: Result<Vec<UploadItem>, String> },
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CollectedUpload {
    pub items: Vec<UploadItem>,
    pub empty: Vec<String>,
    pub failed: Vec<UploadError>,
}

/// `collectDroppedItems`: files/folders in drop order.
pub fn collect_dropped_items(dropped: &[DroppedItem]) -> CollectedUpload {
    let mut result = CollectedUpload::default();
    for item in dropped {
        match item {
            DroppedItem::File(item) => result.items.push(item.clone()),
            DroppedItem::Folder { name, files } => match files {
                Ok(files) => {
                    if files.is_empty() {
                        result.empty.push(name.clone());
                    }
                    result.items.extend(files.iter().cloned());
                }
                Err(error) => result.failed.push(UploadError { name: name.clone(), error: error.clone() }),
            },
        }
    }
    result
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct SplitDroppedItems {
    pub images: Vec<UploadItem>,
    pub uploads: Vec<DroppedItem>,
}

/// `splitDroppedItems`: image files attach; everything else uploads.
pub fn split_dropped_items(items: &[DroppedItem]) -> SplitDroppedItems {
    let mut split = SplitDroppedItems::default();
    for item in items {
        match item {
            DroppedItem::File(file) if file.file.mime_type.starts_with("image/") => split.images.push(file.clone()),
            _ => split.uploads.push(item.clone()),
        }
    }
    split
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadTopEntry {
    pub path: String,
    pub is_dir: bool,
}

/// `uploadTopEntries`: first segments in upload order.
pub fn upload_top_entries(paths: &[String]) -> Vec<UploadTopEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for upload_path in paths {
        let slash = upload_path.find('/');
        let top = slash.map(|index| &upload_path[..index]).unwrap_or(upload_path.as_str());
        if !seen.insert(top.to_string()) {
            continue;
        }
        entries.push(UploadTopEntry { path: top.to_string(), is_dir: slash.is_some() });
    }
    entries
}

/// `dropMentionText`: mentions for what the upload wrote or found present.
pub fn drop_mention_text(items: &[UploadItem], present: &[String]) -> String {
    let present: std::collections::HashSet<&str> = present.iter().map(String::as_str).collect();
    let paths: Vec<String> = items
        .iter()
        .filter(|item| present.contains(item.path.as_str()))
        .map(|item| item.path.clone())
        .collect();
    let entries: Vec<FileIndexEntry> = upload_top_entries(&paths)
        .into_iter()
        .map(|entry| FileIndexEntry { path: entry.path, is_dir: entry.is_dir })
        .collect();
    build_at_mentions_text(&entries)
}

/// `summarizeNames(names, more, limit = 5)`.
pub fn summarize_names(names: &[String], more: impl Fn(usize) -> String, limit: usize) -> String {
    if names.len() <= limit {
        return names.join(", ");
    }
    format!("{} {}", names[..limit].join(", "), more(names.len() - limit))
}


pub const UPLOAD_CONFLICT_STRATEGIES: [&str; 3] = ["error", "overwrite", "skip"];

pub fn parse_upload_conflict_strategy(value: Option<&str>) -> Option<UploadConflictStrategy> {
    match value {
        None => Some(UploadConflictStrategy::Error),
        Some("error") => Some(UploadConflictStrategy::Error),
        Some("overwrite") => Some(UploadConflictStrategy::Overwrite),
        Some("skip") => Some(UploadConflictStrategy::Skip),
        Some(_) => None,
    }
}

/// Git's `is_ntfs_dotgit()`: `.git` with optional trailing dot,
/// `git~1` short name, or `.git::$INDEX_ALLOCATION`, case-insensitive.
pub fn is_git_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(lower.as_str(), ".git" | ".git." | "git~1" | ".git::$index_allocation")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, size: u64) -> FileInfo {
        FileInfo { name: name.into(), size, mime_type: "application/octet-stream".into(), webkit_relative_path: String::new() }
    }

    fn image(name: &str) -> FileInfo {
        FileInfo { name: name.into(), size: 1, mime_type: "image/png".into(), webkit_relative_path: String::new() }
    }

    fn item(path: &str, size: u64) -> UploadItem {
        UploadItem { file: file(path.rsplit('/').next().unwrap_or(path), size), path: path.into() }
    }

    #[test]
    fn strategies_match_the_union() {
        assert_eq!(UploadConflictStrategy::Error.id(), "error");
        assert_eq!(UploadConflictStrategy::Overwrite.id(), "overwrite");
        assert_eq!(UploadConflictStrategy::Skip.id(), "skip");
        assert_eq!(MAX_UPLOAD_TOTAL_BYTES, 104_857_600);
    }

    #[test]
    fn totals_sum_file_sizes() {
        assert_eq!(upload_total_bytes(&[item("a", 2), item("b", 3)]), 5);
        assert_eq!(upload_total_bytes(&[]), 0);
        assert_eq!(upload_total_bytes(&[item("a", u64::MAX), item("b", 1)]), u64::MAX);
    }

    #[test]
    fn plain_files_use_their_names() {
        let items = file_upload_items(&[file("a.txt", 1), file("b.txt", 2)]);
        assert_eq!(items[0].path, "a.txt");
        assert_eq!(items[1].path, "b.txt");
    }

    #[test]
    fn picked_folders_drop_hidden_inside_entries() {
        let items = picked_folder_items(&[
            FileInfo { webkit_relative_path: "dir/a.txt".into(), ..file("a.txt", 1) },
            FileInfo { webkit_relative_path: "dir/.hidden/b.txt".into(), ..file("b.txt", 1) },
            FileInfo { webkit_relative_path: "dir/c.txt".into(), ..file("c.txt", 1) },
        ]);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].path, "dir/a.txt");
        assert_eq!(items[1].path, "dir/c.txt");
        assert!(is_hidden_entry_name(".DS_Store"));
        assert!(!is_hidden_entry_name("a"));
    }

    #[test]
    fn upload_url_and_progress() {
        assert_eq!(
            upload_endpoint("/a b", UploadConflictStrategy::Skip),
            "/api/files/a%20b?type=upload&conflict=skip"
        );
        assert_eq!(upload_progress_percent(50, 100, true), Some(50));
        assert_eq!(upload_progress_percent(1, 3, true), Some(33));
        assert_eq!(upload_progress_percent(1, 0, true), None);
        assert_eq!(upload_progress_percent(1, 3, false), None);
    }

    #[test]
    fn collecting_reports_empty_and_failed_folders() {
        let dropped = vec![
            DroppedItem::File(item("a.txt", 1)),
            DroppedItem::Folder { name: "dir".into(), files: Ok(vec![item("dir/b", 1)]) },
            DroppedItem::Folder { name: "empty".into(), files: Ok(vec![]) },
            DroppedItem::Folder { name: "bad".into(), files: Err("denied".into()) },
        ];
        let collected = collect_dropped_items(&dropped);
        let paths: Vec<&str> = collected.items.iter().map(|item| item.path.as_str()).collect();
        assert_eq!(paths, vec!["a.txt", "dir/b"]);
        assert_eq!(collected.empty, vec!["empty"]);
        assert_eq!(collected.failed, vec![UploadError { name: "bad".into(), error: "denied".into() }]);
    }

    #[test]
    fn splitting_attaches_only_image_files() {
        let dropped = vec![
            DroppedItem::File(UploadItem { file: image("p.png"), path: "p.png".into() }),
            DroppedItem::File(item("n.txt", 1)),
            DroppedItem::Folder { name: "f".into(), files: Ok(vec![]) },
        ];
        let split = split_dropped_items(&dropped);
        assert_eq!(split.images.len(), 1);
        assert_eq!(split.uploads.len(), 2);
    }

    #[test]
    fn top_entries_and_mentions() {
        let paths = vec!["a.txt".to_string(), "dir/b".to_string(), "dir/c".to_string()];
        assert_eq!(
            upload_top_entries(&paths),
            vec![
                UploadTopEntry { path: "a.txt".into(), is_dir: false },
                UploadTopEntry { path: "dir".into(), is_dir: true },
            ]
        );
        let items = vec![item("dir/b", 1), item("a.txt", 1), item("missing/x", 1)];
        assert_eq!(drop_mention_text(&items, &["a.txt".into(), "dir/b".into()]), "dir/ a.txt ");
        assert_eq!(drop_mention_text(&items, &[]), "");
    }

    #[test]
    fn names_are_summarized_at_the_limit() {
        let names: Vec<String> = (0..7).map(|index| index.to_string()).collect();
        assert_eq!(summarize_names(&names[..3], |_| "more".into(), 5), "0, 1, 2");
        assert_eq!(summarize_names(&names, |count| format!("+{count}"), 5), "0, 1, 2, 3, 4 +2");
    }
}

#[cfg(test)]
mod file_upload_client_depth_tests {
    use super::*;
    use super::tests::*;

    fn file(name: &str, size: u64, mime: &str) -> FileInfo {
        FileInfo {
            name: name.into(),
            size,
            mime_type: mime.into(),
            webkit_relative_path: String::new(),
        }
    }

    fn picked(name: &str, relative: &str) -> FileInfo {
        FileInfo {
            name: name.into(),
            size: 1,
            mime_type: "text/plain".into(),
            webkit_relative_path: relative.into(),
        }
    }

    #[test]
    fn the_strategy_names_match_source() {
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES, ["error", "overwrite", "skip"]);
        assert_eq!(
            parse_upload_conflict_strategy(None),
            Some(UploadConflictStrategy::Error)
        );
        assert_eq!(
            parse_upload_conflict_strategy(Some("overwrite")),
            Some(UploadConflictStrategy::Overwrite)
        );
        assert_eq!(parse_upload_conflict_strategy(Some("nope")), None);
    }

    #[test]
    fn the_git_names_are_never_uploaded() {
        // `isGitName` matches Git's own `is_ntfs_dotgit()`.
        for name in [
            ".git",
            ".git.",
            ".GIT",
            "git~1",
            "GIT~1",
            ".git::$INDEX_ALLOCATION",
        ] {
            assert!(is_git_name(name), "{name}");
        }
        assert!(!is_git_name("git"));
        assert!(!is_git_name(".github"));
        assert!(!is_git_name("x.git"));
    }

    #[test]
    fn the_total_is_the_sum_of_the_sizes() {
        // `uploadTotalBytes` reduces over the items.
        let items = vec![
            UploadItem { file: file("a", 10, "text/plain"), path: "a".into() },
            UploadItem { file: file("b", 20, "text/plain"), path: "b".into() },
        ];
        assert_eq!(upload_total_bytes(&items), 30);
        assert_eq!(upload_total_bytes(&[]), 0);
    }

    #[test]
    fn the_picked_folder_drops_dot_entries() {
        // `pickedFolderItems` leaves dot entries inside
        // the folder out; the folder itself is the
        // user's choice.
        let items = picked_folder_items(&[
            picked("a.txt", "folder/a.txt"),
            picked(".DS_Store", "folder/.DS_Store"),
            picked("config", "folder/sub/.git/config"),
        ]);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].path, "folder/a.txt");
    }

    #[test]
    fn the_top_entries_dedupe_by_folder() {
        // `uploadTopEntries` lists a file, or the top
        // folder of a file uploaded inside one.
        let entries = upload_top_entries(&[
            "a.txt".into(),
            "dir/b.txt".into(),
            "dir/c.txt".into(),
            "dir2/d.txt".into(),
        ]);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].path, "a.txt");
        assert!(!entries[0].is_dir);
        assert_eq!(entries[1].path, "dir");
        assert!(entries[1].is_dir);
        assert_eq!(entries[2].path, "dir2");
        assert!(entries[2].is_dir);
    }

    #[test]
    fn the_mention_text_uses_the_top_entries() {
        // `dropMentionText` mentions a file, or a
        // dropped folder (`folder/`) rather than each
        // of its files.
        let items = vec![
            UploadItem {
                file: file("a.txt", 1, "text/plain"),
                path: "a.txt".into(),
            },
            UploadItem {
                file: file("b.txt", 1, "text/plain"),
                path: "dir/b.txt".into(),
            },
        ];
        let present = vec!["a.txt".into(), "dir/b.txt".into()];
        let text = drop_mention_text(&items, &present);
        let mention = build_at_mentions_text(&[
            FileIndexEntry { path: "a.txt".into(), is_dir: false },
            FileIndexEntry { path: "dir".into(), is_dir: true },
        ]);
        assert_eq!(text, mention);
        // Nothing present mentions nothing.
        assert_eq!(drop_mention_text(&items, &[]), "");
    }

    #[test]
    fn the_name_summary_is_limited() {
        // `summarizeNames(names, more, limit = 5)`.
        let names = vec!["a".into(), "b".into(), "c".into()];
        assert_eq!(
            summarize_names(&names, |count| format!("and {count} more"), 5),
            "a, b, c"
        );
        let names = vec![
            "a".into(),
            "b".into(),
            "c".into(),
            "d".into(),
            "e".into(),
            "f".into(),
        ];
        assert_eq!(
            summarize_names(&names, |count| format!("and {count} more"), 5),
            "a, b, c, d, e and 1 more"
        );
    }

    #[test]
    fn the_progress_percent_reports_only_computable_totals() {
        // `onProgress(Math.round((loaded / total) * 100))`.
        assert_eq!(upload_progress_percent(0, 100, true), Some(0));
        assert_eq!(upload_progress_percent(50, 100, true), Some(50));
        assert_eq!(upload_progress_percent(75, 100, true), Some(75));
        assert_eq!(upload_progress_percent(1, 3, true), Some(33));
        assert_eq!(upload_progress_percent(0, 0, true), None);
        assert_eq!(upload_progress_percent(10, 100, false), None);
    }

    #[test]
    fn the_endpoint_carries_type_and_conflict() {
        assert_eq!(
            upload_endpoint("dir", UploadConflictStrategy::Overwrite),
            "/api/files/dir?type=upload&conflict=overwrite"
        );
    }
}
