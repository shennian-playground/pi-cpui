//! Translated from pi-web lib/chat-drop.ts.
//!
//! Images attach to the prompt; other files and folders are uploaded into the
//! working directory (never replacing an existing file) and come back as path
//! mentions, a folder as `folder/`. The upload and notice state machine is
//! translated; the drag-and-drop source and browser `File` handling live in
//! the host and are represented by `DroppedItem` values.

use crate::lib::model_image_limits::format_image_bytes;

pub const CHAT_DROP_MODULE: &str = "chat-drop";
/// `MAX_UPLOAD_TOTAL_BYTES` from lib/file-upload-client.ts.
pub const MAX_UPLOAD_TOTAL_BYTES: u64 = 100 * 1024 * 1024;
/// The upload conflict strategy used by a chat drop.
pub const CHAT_DROP_UPLOAD_CONFLICT_STRATEGY: &str = "skip";

pub type Translate<'a> = dyn Fn(&str, &[(&str, String)]) -> String + 'a;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeType {
    Warning,
    Error,
    Success,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropNotice {
    pub notice_type: NoticeType,
    pub message: String,
}

/// A file at its upload path, with the browser size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadItem {
    pub path: String,
    pub size: u64,
}

/// A dropped item. A folder's contents are read by the host (browser
/// `FileSystemEntry`); `files` is `Err` when that read failed.
#[derive(Clone, Debug, PartialEq)]
pub enum DroppedItem {
    File { path: String, size: u64, is_image: bool },
    Folder { name: String, files: Result<Vec<UploadItem>, String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadError {
    pub name: String,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CollectedUpload {
    pub items: Vec<UploadItem>,
    pub empty: Vec<String>,
    pub failed: Vec<UploadError>,
}

/// `collectDroppedItems`: files land under their own names, folders under
/// `folder/…`; empty folders and read failures are reported separately.
pub fn collect_dropped_items(dropped: &[DroppedItem]) -> CollectedUpload {
    let mut result = CollectedUpload::default();
    for item in dropped {
        match item {
            DroppedItem::File { path, size, .. } => {
                result.items.push(UploadItem { path: path.clone(), size: *size });
            }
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
    pub images: Vec<DroppedItem>,
    pub uploads: Vec<DroppedItem>,
}

/// `splitDroppedItems`: image files attach to the prompt; everything else is
/// uploaded. A folder of images is uploaded like any folder.
pub fn split_dropped_items(items: &[DroppedItem]) -> SplitDroppedItems {
    let mut split = SplitDroppedItems::default();
    for item in items {
        if matches!(item, DroppedItem::File { is_image: true, .. }) {
            split.images.push(item.clone());
        } else {
            split.uploads.push(item.clone());
        }
    }
    split
}

/// `uploadTotalBytes(items)`.
pub fn upload_total_bytes(items: &[UploadItem]) -> u64 {
    items.iter().fold(0u64, |total, item| total.saturating_add(item.size))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadTopEntry {
    pub path: String,
    pub is_dir: bool,
}

/// `uploadTopEntries(paths)`: the first path segment of each upload, once, in
/// upload order; a path containing `/` names a directory.
pub fn upload_top_entries(paths: &[String]) -> Vec<UploadTopEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for upload_path in paths {
        let slash = upload_path.find('/');
        let top = match slash {
            Some(index) => &upload_path[..index],
            None => upload_path.as_str(),
        };
        if !seen.insert(top.to_string()) {
            continue;
        }
        entries.push(UploadTopEntry { path: top.to_string(), is_dir: slash.is_some() });
    }
    entries
}

/// `pathText` from lib/file-fuzzy.ts: quote whitespace or a root-level slash
/// command, and prefix a leading `!` so it does not read as a shell command.
fn path_text(path: &str, force_quotes: bool) -> String {
    let text = if path.starts_with('!') {
        format!("./{path}")
    } else {
        path.to_string()
    };
    let root_level = text.len() > 1 && text.starts_with('/') && !text[1..].contains('/');
    if force_quotes || text.chars().any(char::is_whitespace) || root_level {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// `buildAtMentionText(entryPath, isDir)`: `path ` with a trailing slash on
/// directories.
pub fn build_at_mention_text(entry_path: &str, is_dir: bool) -> String {
    let path = if is_dir { format!("{entry_path}/") } else { entry_path.to_string() };
    format!("{} ", path_text(&path, false))
}

/// `buildAtMentionsText(entries)`.
pub fn build_at_mentions_text(entries: &[UploadTopEntry]) -> String {
    entries
        .iter()
        .map(|entry| build_at_mention_text(&entry.path, entry.is_dir))
        .collect()
}

/// `dropMentionText(items, present)`: mentions for what the upload wrote or
/// found already there, in drop order, a folder as `folder/`.
pub fn drop_mention_text(items: &[UploadItem], present: &[String]) -> String {
    let present: std::collections::HashSet<&str> = present.iter().map(String::as_str).collect();
    let paths: Vec<String> = items
        .iter()
        .filter(|item| present.contains(item.path.as_str()))
        .map(|item| item.path.clone())
        .collect();
    build_at_mentions_text(&upload_top_entries(&paths))
}

/// `summarizeNames(names, more, limit = 5)`.
pub fn summarize_names(names: &[String], more: impl Fn(usize) -> String, limit: usize) -> String {
    if names.len() <= limit {
        return names.join(", ");
    }
    format!("{} {}", names[..limit].join(", "), more(names.len() - limit))
}

/// The composer operations a drop writes to.
pub trait ChatDropComposer {
    fn insert_text(&mut self, text: &str);
    fn add_session_reference(&mut self, session_id: &str);
    fn add_images(&mut self, files: &[DroppedItem]);
}

/// The chat's notice sink and post-upload hook.
pub trait ChatDropSink {
    fn add_notice(&mut self, notice: DropNotice);
    fn files_uploaded(&mut self);
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct UploadResponse {
    pub status: u16,
    pub uploaded: Vec<String>,
    pub skipped: Vec<String>,
    pub errors: Vec<UploadError>,
}

pub fn upload_status_ok(status: u16) -> bool {
    status == 200 || status == 207
}

fn names_or_more(names_list: Vec<String>, t: &Translate<'_>) -> String {
    summarize_names(&names_list, |count| t("files.moreNames", &[("count", count.to_string())]), 5)
}

/// `uploadDroppedItems(dropped, target)`: upload dropped files and folders
/// into the chat's folder and mention what is there.
///
/// `collect` and `upload` are the async browser calls (`collectDroppedItems`
/// and the file API). A missing cwd warns and stops. Upload failure is turned
/// into a notice through the same message the source uses (`errorMessage`).
pub fn upload_dropped_items(
    dropped: &[DroppedItem],
    cwd: Option<&str>,
    sink: &mut dyn ChatDropSink,
    composer: Option<&mut dyn ChatDropComposer>,
    t: &Translate<'_>,
    collect: impl FnOnce(&[DroppedItem]) -> CollectedUpload,
    upload: impl FnOnce(&str, &[UploadItem], &str) -> Result<UploadResponse, String>,
) {
    let Some(cwd) = cwd else {
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Warning,
            message: t("chat.dropNeedsCwd", &[]),
        });
        return;
    };

    let CollectedUpload { items, empty, failed } = collect(dropped);
    if !failed.is_empty() {
        let listed: Vec<String> = failed.iter().map(|item| format!("{}: {}", item.name, item.error)).collect();
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Error,
            message: t("chat.dropFailed", &[("message", names_or_more(listed, t))]),
        });
    }
    if !empty.is_empty() {
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Warning,
            message: t("files.folderEmpty", &[("names", empty.join(", "))]),
        });
    }
    if items.is_empty() {
        return;
    }
    let total = upload_total_bytes(&items);
    if total > MAX_UPLOAD_TOTAL_BYTES {
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Error,
            message: t(
                "files.uploadTooLarge",
                &[
                    ("size", format_image_bytes(total as f64)),
                    ("limit", format_image_bytes(MAX_UPLOAD_TOTAL_BYTES as f64)),
                ],
            ),
        });
        return;
    }

    let response = match upload(cwd, &items, CHAT_DROP_UPLOAD_CONFLICT_STRATEGY) {
        Ok(response) => response,
        Err(message) => {
            sink.add_notice(DropNotice {
                notice_type: NoticeType::Error,
                message: t("chat.dropFailed", &[("message", message)]),
            });
            return;
        }
    };
    if !upload_status_ok(response.status) {
        let message = format!("HTTP {}", response.status);
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Error,
            message: t("chat.dropFailed", &[("message", message)]),
        });
        return;
    }

    let mut present = response.uploaded.clone();
    present.extend(response.skipped.iter().cloned());
    let mentions = drop_mention_text(&items, &present);
    if !mentions.is_empty() {
        if let Some(composer) = composer {
            composer.insert_text(&mentions);
        }
    }
    if !response.uploaded.is_empty() {
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Success,
            message: t("chat.dropUploaded", &[("count", response.uploaded.len().to_string())]),
        });
        sink.files_uploaded();
    }
    if !response.skipped.is_empty() {
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Warning,
            message: t(
                "chat.dropAlreadyExists",
                &[("names", names_or_more(response.skipped.clone(), t))],
            ),
        });
    }
    if !response.errors.is_empty() {
        let listed: Vec<String> = response
            .errors
            .iter()
            .map(|failure| format!("{}: {}", failure.name, failure.error))
            .collect();
        sink.add_notice(DropNotice {
            notice_type: NoticeType::Error,
            message: t("chat.dropFailed", &[("message", names_or_more(listed, t))]),
        });
    }
}

/// What `dropIntoChat` does with the dropped items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropAction {
    SessionReference(String),
    Text(String),
    AttachImages,
    Upload,
    Nothing,
}

/// `dropIntoChat`: a session row quotes it, an explorer mention is inserted,
/// images attach, and files/folders upload. Returns the actions for the host
/// to perform (images attach and upload can both apply).
pub fn drop_into_chat_actions(
    items: &[DroppedItem],
    session: Option<&str>,
    mention: Option<&str>,
) -> Vec<DropAction> {
    if let Some(session) = session {
        return vec![DropAction::SessionReference(session.to_string())];
    }
    if let Some(mention) = mention {
        return vec![DropAction::Text(mention.to_string())];
    }
    let SplitDroppedItems { images, uploads } = split_dropped_items(items);
    let mut actions = Vec::new();
    if !images.is_empty() {
        actions.push(DropAction::AttachImages);
    }
    if !uploads.is_empty() {
        actions.push(DropAction::Upload);
    }
    if actions.is_empty() {
        actions.push(DropAction::Nothing);
    }
    actions
}

/// `attachFilesToChat(files, target)`: files picked with the attach button are
/// a drop of plain files.
pub fn attach_files_to_chat(files: &[(String, u64, bool)]) -> Vec<DroppedItem> {
    files
        .iter()
        .map(|(path, size, is_image)| DroppedItem::File { path: path.clone(), size: *size, is_image: *is_image })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translator(key: &str, values: &[(&str, String)]) -> String {
        if values.is_empty() {
            return key.to_string();
        }
        let rendered: Vec<String> = values.iter().map(|(name, value)| format!("{name}={value}")).collect();
        format!("{key}({})", rendered.join(","))
    }

    fn item(path: &str, size: u64) -> UploadItem {
        UploadItem { path: path.into(), size }
    }

    #[test]
    fn collect_reads_files_and_folders_in_order() {
        let dropped = vec![
            DroppedItem::File { path: "a.txt".into(), size: 1, is_image: false },
            DroppedItem::Folder {
                name: "dir".into(),
                files: Ok(vec![item("dir/b.txt", 2), item("dir/sub/c.txt", 3)]),
            },
            DroppedItem::Folder { name: "empty".into(), files: Ok(vec![]) },
            DroppedItem::Folder { name: "bad".into(), files: Err("denied".into()) },
        ];
        let collected = collect_dropped_items(&dropped);
        let paths: Vec<&str> = collected.items.iter().map(|item| item.path.as_str()).collect();
        assert_eq!(paths, vec!["a.txt", "dir/b.txt", "dir/sub/c.txt"]);
        assert_eq!(collected.empty, vec!["empty"]);
        assert_eq!(collected.failed, vec![UploadError { name: "bad".into(), error: "denied".into() }]);
    }

    #[test]
    fn split_attaches_only_image_files() {
        let dropped = vec![
            DroppedItem::File { path: "p.png".into(), size: 1, is_image: true },
            DroppedItem::File { path: "n.txt".into(), size: 1, is_image: false },
            DroppedItem::Folder { name: "imgs".into(), files: Ok(vec![item("imgs/x.png", 1)]) },
        ];
        let split = split_dropped_items(&dropped);
        assert_eq!(split.images.len(), 1);
        assert_eq!(split.uploads.len(), 2);
    }

    #[test]
    fn total_bytes_sums_sizes() {
        assert_eq!(upload_total_bytes(&[item("a", 2), item("b", 3)]), 5);
        assert_eq!(upload_total_bytes(&[]), 0);
        assert_eq!(upload_total_bytes(&[item("a", u64::MAX), item("b", 2)]), u64::MAX);
    }

    #[test]
    fn top_entries_are_unique_first_segments() {
        let paths = vec!["a.txt".to_string(), "dir/b".to_string(), "dir/c".to_string(), "other/d/e".to_string()];
        assert_eq!(
            upload_top_entries(&paths),
            vec![
                UploadTopEntry { path: "a.txt".into(), is_dir: false },
                UploadTopEntry { path: "dir".into(), is_dir: true },
                UploadTopEntry { path: "other".into(), is_dir: true },
            ]
        );
    }

    #[test]
    fn mention_text_quotes_and_marks_directories() {
        assert_eq!(build_at_mention_text("src/main.rs", false), "src/main.rs ");
        assert_eq!(build_at_mention_text("my dir/file", false), "\"my dir/file\" ");
        assert_eq!(build_at_mention_text("dir", true), "dir/ ");
        assert_eq!(build_at_mention_text("!date", false), "./!date ");
        assert_eq!(build_at_mention_text("/export", false), "\"/export\" ");
        assert_eq!(build_at_mentions_text(&[]), "");
    }

    #[test]
    fn drop_mentions_follow_upload_order_and_presence() {
        let items = vec![item("dir/b.txt", 1), item("a.txt", 1), item("skipped/x", 1)];
        let present = vec!["a.txt".to_string(), "dir/b.txt".to_string()];
        assert_eq!(drop_mention_text(&items, &present), "dir/ a.txt ");
        assert_eq!(drop_mention_text(&items, &[]), "");
    }

    #[test]
    fn summarize_names_limits_and_reports_more() {
        let names: Vec<String> = (0..7).map(|index| index.to_string()).collect();
        assert_eq!(summarize_names(&names[..3], |_| "more".into(), 5), "0, 1, 2");
        assert_eq!(summarize_names(&names, |count| format!("+{count}"), 5), "0, 1, 2, 3, 4 +2");
    }

    #[test]
    fn drop_priority_is_session_then_mention_then_split() {
        let images = vec![DroppedItem::File { path: "a.png".into(), size: 1, is_image: true }];
        let mixed = vec![
            DroppedItem::File { path: "a.png".into(), size: 1, is_image: true },
            DroppedItem::File { path: "b.txt".into(), size: 1, is_image: false },
        ];
        assert_eq!(drop_into_chat_actions(&mixed, Some("s"), Some("m")), vec![DropAction::SessionReference("s".into())]);
        assert_eq!(drop_into_chat_actions(&mixed, None, Some("m")), vec![DropAction::Text("m".into())]);
        assert_eq!(drop_into_chat_actions(&mixed, None, None), vec![DropAction::AttachImages, DropAction::Upload]);
        assert_eq!(drop_into_chat_actions(&images, None, None), vec![DropAction::AttachImages]);
        assert_eq!(drop_into_chat_actions(&[], None, None), vec![DropAction::Nothing]);
    }

    #[test]
    fn attach_button_builds_plain_file_items() {
        let files = vec![("a.png".to_string(), 4, true), ("b.txt".to_string(), 5, false)];
        assert_eq!(
            attach_files_to_chat(&files),
            vec![
                DroppedItem::File { path: "a.png".into(), size: 4, is_image: true },
                DroppedItem::File { path: "b.txt".into(), size: 5, is_image: false },
            ]
        );
    }

    struct Sink {
        notices: Vec<DropNotice>,
        uploads: usize,
    }
    impl ChatDropSink for Sink {
        fn add_notice(&mut self, notice: DropNotice) {
            self.notices.push(notice);
        }
        fn files_uploaded(&mut self) {
            self.uploads += 1;
        }
    }

    struct Composer {
        inserted: Vec<String>,
    }
    impl ChatDropComposer for Composer {
        fn insert_text(&mut self, text: &str) {
            self.inserted.push(text.to_string());
        }
        fn add_session_reference(&mut self, _session_id: &str) {}
        fn add_images(&mut self, _files: &[DroppedItem]) {}
    }

    #[test]
    fn upload_needs_a_cwd() {
        let mut sink = Sink { notices: vec![], uploads: 0 };
        let mut composer = Composer { inserted: vec![] };
        upload_dropped_items(
            &[],
            None,
            &mut sink,
            Some(&mut composer),
            &translator,
            |_| CollectedUpload::default(),
            |_, _, _| panic!("must not upload"),
        );
        assert_eq!(
            sink.notices,
            vec![DropNotice { notice_type: NoticeType::Warning, message: "chat.dropNeedsCwd".into() }]
        );
    }

    #[test]
    fn upload_success_inserts_mentions_and_reports() {
        let dropped = vec![DroppedItem::File { path: "dir/a.txt".into(), size: 1, is_image: false }];
        let mut sink = Sink { notices: vec![], uploads: 0 };
        let mut composer = Composer { inserted: vec![] };
        upload_dropped_items(
            &dropped,
            Some("/work"),
            &mut sink,
            Some(&mut composer),
            &translator,
            |items| collect_dropped_items(items),
            |cwd, items, strategy| {
                assert_eq!(cwd, "/work");
                assert_eq!(strategy, "skip");
                assert_eq!(items.len(), 1);
                Ok(UploadResponse {
                    status: 207,
                    uploaded: vec!["dir/a.txt".into()],
                    skipped: vec![],
                    errors: vec![],
                })
            },
        );
        assert_eq!(composer.inserted, vec!["dir/ "]);
        assert_eq!(sink.uploads, 1);
        assert_eq!(sink.notices.len(), 1);
        assert_eq!(sink.notices[0].notice_type, NoticeType::Success);
        assert_eq!(sink.notices[0].message, "chat.dropUploaded(count=1)");
    }

    #[test]
    fn upload_limit_is_checked_before_uploading() {
        let dropped = vec![DroppedItem::File { path: "big".into(), size: MAX_UPLOAD_TOTAL_BYTES + 1, is_image: false }];
        let mut sink = Sink { notices: vec![], uploads: 0 };
        upload_dropped_items(
            &dropped,
            Some("/work"),
            &mut sink,
            None,
            &translator,
            |items| collect_dropped_items(items),
            |_, _, _| panic!("must not upload"),
        );
        assert_eq!(sink.notices[0].notice_type, NoticeType::Error);
        assert!(sink.notices[0].message.starts_with("files.uploadTooLarge("));
        assert_eq!(sink.uploads, 0);
    }

    #[test]
    fn failed_and_empty_folders_are_reported() {
        let dropped = vec![
            DroppedItem::Folder { name: "bad".into(), files: Err("denied".into()) },
            DroppedItem::Folder { name: "empty".into(), files: Ok(vec![]) },
        ];
        let mut sink = Sink { notices: vec![], uploads: 0 };
        upload_dropped_items(
            &dropped,
            Some("/work"),
            &mut sink,
            None,
            &translator,
            |items| collect_dropped_items(items),
            |_, _, _| panic!("must not upload"),
        );
        assert_eq!(sink.notices.len(), 2);
        assert_eq!(sink.notices[0].notice_type, NoticeType::Error);
        assert_eq!(sink.notices[0].message, "chat.dropFailed(message=bad: denied)");
        assert_eq!(sink.notices[1].notice_type, NoticeType::Warning);
        assert_eq!(sink.notices[1].message, "files.folderEmpty(names=empty)");
    }

    #[test]
    fn http_failure_and_thrown_error_become_notices() {
        let dropped = vec![DroppedItem::File { path: "a".into(), size: 1, is_image: false }];
        let mut sink = Sink { notices: vec![], uploads: 0 };
        upload_dropped_items(
            &dropped,
            Some("/w"),
            &mut sink,
            None,
            &translator,
            |items| collect_dropped_items(items),
            |_, _, _| Ok(UploadResponse { status: 500, ..Default::default() }),
        );
        assert_eq!(sink.notices[0].message, "chat.dropFailed(message=HTTP 500)");

        let mut sink = Sink { notices: vec![], uploads: 0 };
        upload_dropped_items(
            &dropped,
            Some("/w"),
            &mut sink,
            None,
            &translator,
            |items| collect_dropped_items(items),
            |_, _, _| Err("network".into()),
        );
        assert_eq!(sink.notices[0].message, "chat.dropFailed(message=network)");
    }

    #[test]
    fn skipped_and_error_results_are_reported() {
        let dropped = vec![DroppedItem::File { path: "a".into(), size: 1, is_image: false }];
        let mut sink = Sink { notices: vec![], uploads: 0 };
        upload_dropped_items(
            &dropped,
            Some("/w"),
            &mut sink,
            None,
            &translator,
            |items| collect_dropped_items(items),
            |_, _, _| Ok(UploadResponse {
                status: 200,
                uploaded: vec![],
                skipped: vec!["a".into()],
                errors: vec![UploadError { name: "b".into(), error: "x".into() }],
            }),
        );
        assert_eq!(sink.notices[0].notice_type, NoticeType::Warning);
        assert_eq!(sink.notices[0].message, "chat.dropAlreadyExists(names=a)");
        assert_eq!(sink.notices[1].notice_type, NoticeType::Error);
        assert_eq!(sink.notices[1].message, "chat.dropFailed(message=b: x)");
        assert_eq!(sink.uploads, 0);
    }
}
