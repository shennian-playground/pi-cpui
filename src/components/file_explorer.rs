//! Translated from pi-web components/FileExplorer.tsx, function by function:
//! the row's menu, the tree's drop and link decisions, the changes list's
//! folders, the upload's result messages and the search panel's rules. The
//! React tree, the DOM drag events and the `<input type="file">` pickers are
//! not translated (see the TODO list at the bottom).
//!
//! Helpers this file needs but pi-cpui's `lib/` does not have yet are declared
//! here with a note on where integration should move them:
//! - `summarizeNames` / `uploadTopEntries` → `lib/file_upload_client.rs`
//! - `ChangesViewMode` / `loadChangesViewMode` / `saveChangesViewMode`
//!   → `lib/sidebar_prefs.rs`
//! - `get_relative_file_path` / `encode_file_path_for_api` → `lib/file_paths.rs`
//!   (the module lists them in `file_paths_exports()` but they are not written)

use crate::lib::file_paths::{
    get_file_directory, get_file_name, join_file_path, normalize_file_path_slashes,
};
use crate::lib::file_upload_client::{is_hidden_entry_name, MAX_UPLOAD_TOTAL_BYTES};
use crate::lib::model_image_limits::format_image_bytes;

pub const MODULE: &str = "components/FileExplorer.tsx";

/// A folder hovered this long during a drag opens, so a deep target is reachable.
pub const DRAG_EXPAND_DELAY_MS: u64 = 600;

/// Listed only while the explorer shows ignored files: dimmed like VS Code's
/// ignored entries, the reason in the name's tooltip.
pub const HIDDEN_ENTRY_OPACITY: f64 = 0.55;

/// The row's indent per depth level, and the row's own padding.
pub const ROW_INDENT: f64 = 14.0;
pub const ROW_PADDING_LEFT: f64 = 8.0;
pub const ROW_PADDING_RIGHT: f64 = 8.0;
pub const ROW_GAP: f64 = 4.0;
/// A change row's padding and gap: a flat list has no chevron to align to.
pub const CHANGE_ROW_PADDING_LEFT: f64 = 10.0;
pub const CHANGE_ROW_GAP: f64 = 6.0;
/// The badge and dot sizes, and the file icon's.
pub const BADGE_SIZE: f64 = 14.0;
pub const DOT_SIZE: f64 = 6.0;
pub const FILE_ICON_SIZE: f64 = 14.0;
pub const CHANGE_ICON_SIZE: f64 = 13.0;
pub const CHEVRON_SIZE: f64 = 10.0;
pub const CHEVRON_STROKE: f64 = 1.8;

/// `setTimeout(..., 150)` around the file-index search.
pub const SEARCH_DEBOUNCE_MS: u64 = 150;
/// `summarizeNames(names, more, limit = 5)`.
pub const SUMMARY_NAME_LIMIT: usize = 5;

/// `FILE_ENTRY_DRAG_MIME`, as `lib/file_manage_client.rs` spells it.
pub const FILE_ENTRY_DRAG_MIME: &str = "application/x-pi-web-file";

/// The file listing's URL parts.
pub const FILES_API: &str = "/api/files";
pub const GIT_STATUS_API: &str = "/api/git/status";
pub const FILE_INDEX_API: &str = "/api/file-index";

/// Why a listed entry is normally left out; only listings with `hidden=1`
/// report it. `always` never reaches a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiddenReason {
    Ignored,
    Excluded,
}

impl HiddenReason {
    pub fn as_str(self) -> &'static str {
        match self {
            HiddenReason::Ignored => "ignored",
            HiddenReason::Excluded => "excluded",
        }
    }

    /// `HIDDEN_REASON_KEYS[hidden]`.
    pub fn key(self) -> &'static str {
        match self {
            HiddenReason::Ignored => "files.hiddenIgnored",
            HiddenReason::Excluded => "files.hiddenExcluded",
        }
    }
}

/// `Exclude<FileTreeHiddenReason, "always">`: a listing reports these two, and
/// `always` is the filter's own value, never a row's.
pub fn hidden_reason_from(value: &str) -> Option<HiddenReason> {
    match value {
        "ignored" => Some(HiddenReason::Ignored),
        "excluded" => Some(HiddenReason::Excluded),
        _ => None,
    }
}

/// A row as `/api/files?type=list` returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
    pub outside_link_target: Option<String>,
    pub outside_link_encloses: bool,
    pub hidden: Option<HiddenReason>,
}

/// A node of the tree: the entry plus where it is and what it has listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileNode {
    pub name: String,
    pub full_path: String,
    pub is_dir: bool,
    pub size: u64,
    pub children: Option<Vec<FileNode>>,
    pub loaded: bool,
    pub outside_link_target: Option<String>,
    pub outside_link_encloses: bool,
    pub hidden: Option<HiddenReason>,
}

/// The `GitFileStatusKind` values, in `GIT_STATUS_KEYS`' order.
pub const GIT_STATUS_KINDS: [&str; 6] = [
    "modified",
    "added",
    "deleted",
    "renamed",
    "untracked",
    "conflict",
];

/// `GIT_STATUS_KEYS[status.status]`.
pub fn git_status_key(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "modified" => "files.modified",
        "added" => "files.added",
        "deleted" => "files.deleted",
        "renamed" => "files.renamed",
        "untracked" => "files.untracked",
        "conflict" => "files.conflict",
        _ => return None,
    })
}

/// `GIT_STATUS_COLORS[status.status]`.
pub fn git_status_color(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "modified" => "var(--warning)",
        "added" => "var(--success)",
        "deleted" => "var(--danger)",
        "renamed" => "#60a5fa",
        "untracked" => "var(--success)",
        "conflict" => "var(--danger)",
        _ => return None,
    })
}

/// The badge's `title` and `aria-label`: the translated status name.
pub fn git_status_label(kind: &str, t: &dyn Fn(&str) -> String) -> Option<String> {
    git_status_key(kind).map(|key| t(key))
}

/// One entry of a row's menu, as the source builds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMenuItem {
    pub id: &'static str,
    pub label: String,
    pub shortcut: Option<&'static str>,
    pub danger: bool,
    /// The row it selects; the icons are React elements, not translated.
    pub kind: FileMenuItemKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileMenuItemKind {
    Mention,
    CopyPath,
    Download,
    Reveal,
    Rename,
    NewFolder,
    Delete,
    Separator,
}

/// `buildFileMenuItems()`: what is done to the entry first, then where it is
/// and what it is called, Delete last in red. A mention needs a handler, a
/// download a file, a reveal a file manager's label, a new folder a directory.
/// `separator-edit` sits before Rename once at least one entry came before it.
pub fn build_file_menu_items(
    is_dir: bool,
    t: &dyn Fn(&str) -> String,
    has_mention: bool,
    file_manager_label: Option<&str>,
) -> Vec<FileMenuItem> {
    let mut items: Vec<FileMenuItem> = Vec::new();
    if has_mention {
        items.push(FileMenuItem {
            id: "mention",
            label: t("files.insertPath"),
            shortcut: None,
            danger: false,
            kind: FileMenuItemKind::Mention,
        });
    }
    items.push(FileMenuItem {
        id: "copy-path",
        label: t("files.copyPath"),
        shortcut: Some("C"),
        danger: false,
        kind: FileMenuItemKind::CopyPath,
    });
    if !is_dir {
        items.push(FileMenuItem {
            id: "download",
            label: t("files.downloadItem"),
            shortcut: None,
            danger: false,
            kind: FileMenuItemKind::Download,
        });
    }
    if let Some(label) = file_manager_label {
        items.push(FileMenuItem {
            id: "reveal",
            label: label.to_string(),
            shortcut: None,
            danger: false,
            kind: FileMenuItemKind::Reveal,
        });
    }
    if !items.is_empty() {
        items.push(FileMenuItem {
            id: "separator-edit",
            label: String::new(),
            shortcut: None,
            danger: false,
            kind: FileMenuItemKind::Separator,
        });
    }
    items.push(FileMenuItem {
        id: "rename",
        label: t("files.rename"),
        shortcut: Some("R"),
        danger: false,
        kind: FileMenuItemKind::Rename,
    });
    if is_dir {
        items.push(FileMenuItem {
            id: "new-folder",
            label: t("files.newFolder"),
            shortcut: Some("N"),
            danger: false,
            kind: FileMenuItemKind::NewFolder,
        });
    }
    items.push(FileMenuItem {
        id: "separator-delete",
        label: String::new(),
        shortcut: None,
        danger: false,
        kind: FileMenuItemKind::Separator,
    });
    items.push(FileMenuItem {
        id: "delete",
        label: format!("{}\u{2026}", t("files.delete")),
        shortcut: Some("D"),
        danger: true,
        kind: FileMenuItemKind::Delete,
    });
    items
}

/// The menu's ids in order, for a test to compare the source's list against.
pub fn menu_item_ids(items: &[FileMenuItem]) -> Vec<&'static str> {
    items.iter().map(|item| item.id).collect()
}

/// `isSameOrInside()`: the same path, or one inside it, after normalizing
/// slashes and dropping the ancestor's trailing slash.
pub fn is_same_or_inside(target: &str, ancestor: &str) -> bool {
    let a = normalize_file_path_slashes(target);
    let b = normalize_file_path_slashes(ancestor);
    let b = b.strip_suffix('/').unwrap_or(&b);
    a == b || a.starts_with(&format!("{b}/"))
}

/// `getRelativeFilePath()` from `lib/file-paths.ts`, which pi-cpui's module
/// does not have yet.
pub fn get_relative_file_path(file_path: &str, cwd: Option<&str>) -> String {
    let Some(cwd) = cwd else {
        return file_path.to_string();
    };
    let normalized_file = normalize_file_path_slashes(file_path);
    let normalized_cwd = normalize_file_path_slashes(cwd);
    let normalized_cwd = normalized_cwd.strip_suffix('/').unwrap_or(&normalized_cwd);
    let prefix = format!("{normalized_cwd}/");
    if normalized_file.starts_with(&prefix) {
        normalized_file[prefix.len()..].to_string()
    } else {
        file_path.to_string()
    }
}

/// `encodeFilePathForApi()`: every segment percent-encoded, and a UNC root kept
/// inside the first segment.
pub fn encode_file_path_for_api(file_path: &str) -> String {
    let normalized = normalize_file_path_slashes(file_path);
    let mut segments: Vec<String> = normalized
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.to_string())
        .collect();
    if normalized.starts_with("//") && !segments.is_empty() {
        segments[0] = format!("//{}", segments[0]);
    }
    segments
        .iter()
        .map(|segment| encode_uri_component(segment))
        .collect::<Vec<String>>()
        .join("/")
}

fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &str = "-_.!~*'()";
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric() || UNRESERVED.contains(ch) {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `fetchEntries()`' URL: `?type=list`, plus `&hidden=1` when the switch is on.
pub fn list_url(directory: &str, show_hidden: bool) -> String {
    let suffix = if show_hidden { "&hidden=1" } else { "" };
    format!(
        "{FILES_API}/{}?type=list{suffix}",
        encode_file_path_for_api(directory)
    )
}

/// The `type=allow-link` URL.
pub fn allow_link_url(link_path: &str) -> String {
    format!(
        "{FILES_API}/{}?type=allow-link",
        encode_file_path_for_api(link_path)
    )
}

/// The `type=upload-check` URL.
pub fn upload_check_url(directory: &str) -> String {
    format!(
        "{FILES_API}/{}?type=upload-check",
        encode_file_path_for_api(directory)
    )
}

/// The `type=download` URL.
pub fn download_url(full_path: &str) -> String {
    format!(
        "{FILES_API}/{}?type=download",
        encode_file_path_for_api(full_path)
    )
}

/// The `allowOutsideLink()` body: `{ target }`, the path the operator was shown.
pub fn allow_link_body(target: &str) -> String {
    format!("{{\"target\":{}}}", json_string(target))
}

/// The `upload-check` body: `{ paths }`.
pub fn upload_check_body(paths: &[String]) -> String {
    let items: Vec<String> = paths.iter().map(|path| json_string(path)).collect();
    format!("{{\"paths\":[{}]}}", items.join(","))
}

/// `fetchGitStatus()`' URL: `/api/git/status?cwd=…`.
pub fn git_status_url(cwd: &str) -> String {
    format!("{GIT_STATUS_API}?cwd={}", encode_uri_component(cwd))
}

/// The file index's URL: `?cwd=…&q=…`.
pub fn file_index_url(cwd: &str, query: &str) -> String {
    format!(
        "{FILE_INDEX_API}?cwd={}&q={}",
        encode_uri_component(cwd),
        encode_uri_component(query)
    )
}

/// `responseError()`: the fallback with the status, replaced by the body's
/// `error` when it has one.
pub fn response_error(fallback: &str, status: u16, body_error: Option<&str>) -> String {
    match body_error {
        Some(error) => error.to_string(),
        None => format!("{fallback} (HTTP {status})"),
    }
}

/// `fetchEntries()`' node for one entry: a directory starts empty and unloaded,
/// a file loaded, its children `undefined`.
pub fn node_from_entry(directory: &str, entry: &FileEntry) -> FileNode {
    FileNode {
        name: entry.name.clone(),
        full_path: join_file_path(directory, &entry.name),
        is_dir: entry.is_dir,
        size: entry.size,
        children: if entry.is_dir { Some(Vec::new()) } else { None },
        loaded: !entry.is_dir,
        outside_link_target: entry.outside_link_target.clone(),
        outside_link_encloses: entry.outside_link_encloses,
        hidden: entry.hidden,
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The row's state, as `TreeNode` derives it before drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowState {
    pub renaming: bool,
    pub open: bool,
    /// `node.hidden ?? parentHidden`: inside a hidden directory every entry
    /// inherits the reason, because Git has no answer there.
    pub hidden: Option<HiddenReason>,
    pub is_drop_target: bool,
    pub highlighted: bool,
    pub contains_git_changes: bool,
    /// Where a dragged row dropped on this one lands.
    pub move_target_directory: String,
}

pub fn row_state(
    node: &FileNode,
    depth: usize,
    expanded: &dyn Fn(&str) -> bool,
    renaming_path: Option<&str>,
    parent_hidden: Option<HiddenReason>,
    drop_target_path: Option<&str>,
    highlighted: bool,
    has_git_status: bool,
    changed_directory: bool,
) -> RowState {
    let _ = depth;
    let open = expanded(&node.full_path);
    let hidden = node.hidden.or(parent_hidden);
    RowState {
        renaming: renaming_path == Some(node.full_path.as_str()),
        open,
        hidden,
        is_drop_target: node.is_dir && drop_target_path == Some(node.full_path.as_str()),
        highlighted,
        contains_git_changes: node.is_dir && (has_git_status || changed_directory),
        move_target_directory: if node.is_dir {
            node.full_path.clone()
        } else {
            get_file_directory(&node.full_path)
        },
    }
}

/// The name's `title`: the full path, and on a second line why it is dimmed.
pub fn entry_title(
    full_path: &str,
    hidden: Option<HiddenReason>,
    t: &dyn Fn(&str) -> String,
) -> String {
    match hidden {
        None => full_path.to_string(),
        Some(reason) => format!("{full_path}\n{}", t(reason.key())),
    }
}

/// The dimming the icon and the name take: `hidden ? HIDDEN_ENTRY_OPACITY : 1`.
pub fn entry_opacity(hidden: Option<HiddenReason>) -> f64 {
    if hidden.is_some() {
        HIDDEN_ENTRY_OPACITY
    } else {
        1.0
    }
}

/// The name's colour, as the source's two values.
pub fn entry_text_color(hidden: Option<HiddenReason>) -> &'static str {
    if hidden.is_some() {
        "var(--text-muted)"
    } else {
        "var(--text)"
    }
}

/// The chevron's transform: `open ? "rotate(90deg)" : "none"`.
pub fn chevron_transform(open: bool) -> &'static str {
    if open {
        "rotate(90deg)"
    } else {
        "none"
    }
}

/// The drag feedback: a row's drag over this one, then a file drop. `None`
/// means the event is left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropEffect {
    Move,
    Copy,
    None,
}

/// The drop effect `TreeNode`'s `onDragOver` picks. A dragged row may only land
/// in a directory that is neither its own folder nor inside itself; a `Files`
/// drag may only land on a directory.
pub fn drop_effect(
    dragging_row: bool,
    dragging_types: &[&str],
    is_dir: bool,
    can_drop_into_target: bool,
) -> DropEffect {
    if dragging_row && dragging_types.contains(&FILE_ENTRY_DRAG_MIME) {
        return if can_drop_into_target {
            DropEffect::Move
        } else {
            DropEffect::None
        };
    }
    if !is_dir || !dragging_types.contains(&"Files") {
        return DropEffect::None;
    }
    DropEffect::Copy
}

/// `canDropInto()`: the dragged row is not this folder's parent, and the folder
/// is neither the row itself nor inside it.
pub fn can_drop_into(dragging_path: Option<&str>, directory: &str) -> bool {
    let Some(dragging_path) = dragging_path else {
        return false;
    };
    !is_same_or_inside(directory, dragging_path)
        && normalize_file_path_slashes(directory)
            != normalize_file_path_slashes(&get_file_directory(dragging_path))
}

/// The drag-expand timer: a hovered closed folder opens after
/// `DRAG_EXPAND_DELAY_MS`, so a deep target is reachable.
pub fn drag_expand_pending(
    is_drop_target: bool,
    dragging_row: bool,
    open: bool,
    pending_link: bool,
) -> bool {
    is_drop_target && dragging_row && !open && !pending_link
}

/// `pendingLinkTarget`: a link leading outside the browsable roots is refused
/// until its target is allowed, so it asks instead of listing.
pub fn pending_link_target<'a>(
    outside_link_target: Option<&'a str>,
    allowed_link_target: Option<&str>,
) -> Option<&'a str> {
    let target = outside_link_target?;
    if Some(target) == allowed_link_target {
        None
    } else {
        Some(target)
    }
}

/// `handleClick`: a directory toggles, a file opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowClick {
    Toggle,
    Open,
}

pub fn row_click(is_dir: bool) -> RowClick {
    if is_dir {
        RowClick::Toggle
    } else {
        RowClick::Open
    }
}

/// The toggle's next value, and whether the listing must load because of it.
pub fn toggle_result(open: bool, loaded: bool, pending_link: bool) -> (bool, bool) {
    let next = !open;
    (next, next && !loaded && !pending_link)
}

/// `loadChildren()`: an already loaded directory is only listed again when the
/// caller forces it.
pub fn should_list(loaded: bool, force: bool) -> bool {
    force || !loaded
}

/// A `showHidden` change: an open directory reloads now, a collapsed one is
/// marked unloaded so it lists itself when it next opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiddenSwitch {
    Nothing,
    Reload,
    Unload,
}

pub fn hidden_switch(loaded: bool, open: bool, pending_link: bool) -> HiddenSwitch {
    if !loaded {
        return HiddenSwitch::Nothing;
    }
    if open && !pending_link {
        HiddenSwitch::Reload
    } else {
        HiddenSwitch::Unload
    }
}

/// A `refreshToken` change, on the same terms.
pub fn refresh_switch(loaded: bool, open: bool, pending_link: bool) -> HiddenSwitch {
    if !loaded || pending_link {
        return HiddenSwitch::Nothing;
    }
    if open {
        HiddenSwitch::Reload
    } else {
        HiddenSwitch::Unload
    }
}

/// A mounted directory that is open lists itself: a restored set, a hidden
/// folder left expanded, a drag hovering it, or the menu's New folder.
pub fn lists_on_mount(
    is_dir: bool,
    open: bool,
    loaded: bool,
    loading: bool,
    pending_link: bool,
) -> bool {
    is_dir && open && !loaded && !loading && !pending_link
}

/// `allowEnclosingLink`: a link to `/`, `~` or a parent of the project opens far
/// more than a sibling folder, so it asks first.
pub fn link_asks_confirmation(encloses: bool) -> bool {
    encloses
}

/// `handleAllowLink`'s `title` and `aria-label`.
pub fn outside_link_label(target: &str, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t("files.outsideLink", &[("target", target)])
}

/// The confirm dialog's text before allowing a link that encloses the project.
pub fn enclosing_link_confirm(target: &str, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t("files.allowEnclosingLinkConfirm", &[("target", target)])
}

/// `allowOutsideLink()`'s failure message.
pub const ALLOW_LINK_FAILED: &str = "Failed to allow the linked folder";
pub const LIST_FAILED: &str = "Failed to load files";

/// `fetchGitStatus()`'s failure message, with the status filled in.
pub fn git_status_failed(status: u16) -> String {
    format!("Failed to load Git status (HTTP {status})")
}

/// The search panel's failure: `new Error("Search failed")`.
pub const SEARCH_FAILED: &str = "Search failed";

/// A Git status row as `/api/git/status` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitFileStatus {
    pub file_path: String,
    pub status: String,
    pub code: String,
}

/// A change row's name split: the directory part ellipsizes, the file name stays
/// fully visible. A tree row has no directory part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRowName {
    pub dir_part: String,
    pub base_name: String,
    pub name: String,
}

pub fn change_row_name(file_path: &str, cwd: &str, tree_mode: bool) -> ChangeRowName {
    let name = get_file_name(file_path);
    let rel = get_relative_file_path(file_path, Some(cwd));
    let last_slash = rel.rfind('/');
    let dir_part = if !tree_mode {
        match last_slash {
            Some(index) => rel[..index + 1].to_string(),
            None => String::new(),
        }
    } else {
        String::new()
    };
    let base_name = if tree_mode {
        name.clone()
    } else {
        match last_slash {
            Some(index) => rel[index + 1..].to_string(),
            None => rel.clone(),
        }
    };
    ChangeRowName {
        dir_part,
        base_name,
        name,
    }
}

/// `getFileName()` of a change, and the relative path a mention inserts.
pub fn change_row_mention(file_path: &str, cwd: &str) -> String {
    get_relative_file_path(file_path, Some(cwd))
}

/// `gitStatusByPath`: normalized path → status.
pub fn git_status_by_path(files: &[GitFileStatus]) -> Vec<(String, GitFileStatus)> {
    files
        .iter()
        .map(|status| {
            (
                normalize_file_path_slashes(&status.file_path),
                status.clone(),
            )
        })
        .collect()
}

/// The lookup a row makes: `gitStatusByPath.get(normalizeFilePathSlashes(path))`.
pub fn git_status_of<'a>(
    by_path: &'a [(String, GitFileStatus)],
    full_path: &str,
) -> Option<&'a GitFileStatus> {
    let key = normalize_file_path_slashes(full_path);
    by_path
        .iter()
        .find(|(path, _)| path == &key)
        .map(|(_, status)| status)
}

/// `changedDirectoryPaths`: every directory between a changed file and the cwd,
/// so a folder above a change shows the dot.
pub fn changed_directory_paths(cwd: &str, files: &[GitFileStatus]) -> Vec<String> {
    let mut directories: Vec<String> = Vec::new();
    let normalized_cwd = normalize_file_path_slashes(cwd);
    let normalized_cwd = normalized_cwd
        .strip_suffix('/')
        .unwrap_or(&normalized_cwd)
        .to_string();
    for status in files {
        let mut directory = get_file_directory(&normalize_file_path_slashes(&status.file_path));
        while directory == normalized_cwd || directory.starts_with(&format!("{normalized_cwd}/")) {
            if !directories.contains(&directory) {
                directories.push(directory.clone());
            }
            if directory == normalized_cwd {
                break;
            }
            let parent = get_file_directory(&directory);
            if parent == directory {
                break;
            }
            directory = parent;
        }
    }
    directories
}

/// `changesByRelativePath`: the change's path relative to the cwd, without the
/// leading slashes, as the tree keys it.
pub fn changes_by_relative_path(
    cwd: &str,
    files: &[GitFileStatus],
) -> Vec<(String, GitFileStatus)> {
    files
        .iter()
        .map(|status| {
            let relative =
                normalize_file_path_slashes(&get_relative_file_path(&status.file_path, Some(cwd)));
            let relative = relative.trim_start_matches('/').to_string();
            (relative, status.clone())
        })
        .collect()
}

/// A changes folder's open state: folders stay open unless collapsed here, so a
/// refresh or a newly changed folder never folds them.
pub fn changes_folder_open(collapsed: &dyn Fn(&str) -> bool, path: &str) -> bool {
    !collapsed(path)
}

/// The toggle's new set: `open ? delete : add`.
pub fn toggled_paths(paths: &[String], path: &str, open: bool) -> Vec<String> {
    let mut next: Vec<String> = paths.to_vec();
    if open {
        if !next.iter().any(|existing| existing == path) {
            next.push(path.to_string());
        }
    } else {
        next.retain(|existing| existing != path);
    }
    next
}

/// `handleChangesViewModeToggle`: `list` and `tree` swap.
pub fn next_changes_view_mode(mode: &str) -> &'static str {
    if mode == "list" {
        "tree"
    } else {
        "list"
    }
}

/// The toggle button's label: `changesViewMode === "list" ? files.viewAsTree : files.viewAsList`.
pub fn changes_view_toggle_key(mode: &str) -> &'static str {
    if mode == "list" {
        "files.viewAsTree"
    } else {
        "files.viewAsList"
    }
}

/// `aria-pressed={changesViewMode === "tree"}`.
pub fn changes_view_pressed(mode: &str) -> bool {
    mode == "tree"
}

/// `loadChangesViewMode()`: only `"tree"` is a tree, anything else is the list.
pub fn changes_view_mode_from(raw: Option<&str>) -> &'static str {
    if raw == Some("tree") {
        "tree"
    } else {
        "list"
    }
}

/// `summarizeNames()`: at most `limit` names, then how many were left out.
pub fn summarize_names(names: &[String], more: &dyn Fn(usize) -> String, limit: usize) -> String {
    if names.len() <= limit {
        return names.join(", ");
    }
    let shown = names[..limit].join(", ");
    format!("{shown} {}", more(names.len() - limit))
}

/// `uploadTopEntries()`: a file, or the top folder of a file uploaded inside
/// one, in upload order.
pub fn upload_top_entries(paths: &[String]) -> Vec<(String, bool)> {
    let mut seen: Vec<String> = Vec::new();
    let mut entries: Vec<(String, bool)> = Vec::new();
    for upload_path in paths {
        let (top, is_dir) = match upload_path.find('/') {
            Some(slash) => (upload_path[..slash].to_string(), true),
            None => (upload_path.clone(), false),
        };
        if seen.contains(&top) {
            continue;
        }
        seen.push(top.clone());
        entries.push((top, is_dir));
    }
    entries
}

/// `uploadTotalBytes()`.
pub fn upload_total_bytes(sizes: &[u64]) -> u64 {
    sizes.iter().copied().sum()
}

/// `total > MAX_UPLOAD_TOTAL_BYTES`.
pub fn upload_too_large(total: u64) -> bool {
    total > MAX_UPLOAD_TOTAL_BYTES as u64
}

/// `files.uploadTooLarge`'s two numbers.
pub fn upload_too_large_text(total: u64, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(
        "files.uploadTooLarge",
        &[
            ("size", format_image_bytes(total as f64).as_str()),
            (
                "limit",
                format_image_bytes(MAX_UPLOAD_TOTAL_BYTES as f64).as_str(),
            ),
        ],
    )
}

/// `files.uploading`'s progress.
pub fn uploading_text(progress: u32, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(
        "files.uploading",
        &[("progress", progress.to_string().as_str())],
    )
}

/// The upload's busy phase: `uploadPhase !== "idle"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadPhase {
    Idle,
    Checking,
    Uploading,
}

impl UploadPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            UploadPhase::Idle => "idle",
            UploadPhase::Checking => "checking",
            UploadPhase::Uploading => "uploading",
        }
    }

    pub fn busy(self) -> bool {
        !matches!(self, UploadPhase::Idle)
    }

    /// The `aria-label`: `uploadPhase === "checking" ? files.checking : files.uploading`.
    pub fn status_key(self) -> &'static str {
        if matches!(self, UploadPhase::Checking) {
            "files.checking"
        } else {
            "files.uploading"
        }
    }
}

/// The `upload-check` answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UploadResponse {
    pub uploaded: Vec<String>,
    pub skipped: Vec<String>,
    /// `{ name, error? }`.
    pub errors: Vec<(String, Option<String>)>,
    pub conflicts: Vec<String>,
    pub non_replaceable: Vec<String>,
    pub error: Option<String>,
}

/// `applyUploadResult()`'s notice parts, in the source's order: uploaded,
/// skipped, failed (with reasons), then the notes from reading a folder.
pub fn upload_result_parts(
    data: &UploadResponse,
    notes: &[String],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    if !data.uploaded.is_empty() {
        parts.push(t(
            "files.uploadedCount",
            &[("count", data.uploaded.len().to_string().as_str())],
        ));
    }
    if !data.skipped.is_empty() {
        parts.push(t(
            "files.skippedCount",
            &[("count", data.skipped.len().to_string().as_str())],
        ));
    }
    if !data.errors.is_empty() {
        let names: Vec<String> = data
            .errors
            .iter()
            .map(|(name, error)| match error {
                Some(error) => format!("{name} ({error})"),
                None => name.clone(),
            })
            .collect();
        let failures = summarize_names(
            &names,
            &|count| t("files.moreNames", &[("count", count.to_string().as_str())]),
            SUMMARY_NAME_LIMIT,
        );
        parts.push(format!(
            "{}: {failures}",
            t(
                "files.failedCount",
                &[("count", data.errors.len().to_string().as_str())]
            )
        ));
    }
    parts.extend(notes.iter().cloned());
    parts
}

/// The notice's `sticky`: `errors.length > 0 || notes.length > 0`.
pub fn upload_notice_sticky(data: &UploadResponse, notes: &[String]) -> bool {
    !data.errors.is_empty() || !notes.is_empty()
}

/// The highlight after an upload: `added.map((entry) => joinFilePath(directory, entry.path))`.
pub fn uploaded_highlights(directory: &str, uploaded: &[String]) -> Vec<String> {
    upload_top_entries(uploaded)
        .iter()
        .map(|(path, _)| join_file_path(directory, path))
        .collect()
}

/// The mention action's paths: the uploaded top entries, relative to the cwd.
pub fn upload_mention_paths(
    directory: &str,
    cwd: &str,
    uploaded: &[String],
) -> Vec<(String, bool)> {
    upload_top_entries(uploaded)
        .iter()
        .map(|(path, is_dir)| {
            (
                get_relative_file_path(&join_file_path(directory, path), Some(cwd)),
                *is_dir,
            )
        })
        .collect()
}

/// `prepareUpload()`'s notes: the folders that held nothing, then each failure.
pub fn prepare_upload_notes(
    empty: &[String],
    failed: &[(String, String)],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if !empty.is_empty() {
        notes.push(t(
            "files.folderEmpty",
            &[("names", empty.join(", ").as_str())],
        ));
    }
    for (name, error) in failed {
        notes.push(format!("{name}: {error}"));
    }
    notes
}

/// The conflict question: the one-file and many-file summaries, then the files
/// that cannot be replaced.
pub fn conflict_message(
    conflicts: &[String],
    non_replaceable: &[String],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let names = |list: &[String]| {
        summarize_names(
            list,
            &|count| t("files.moreNames", &[("count", count.to_string().as_str())]),
            SUMMARY_NAME_LIMIT,
        )
    };
    let first = if conflicts.len() == 1 {
        t(
            "files.conflictSummaryOne",
            &[("files", names(conflicts).as_str())],
        )
    } else {
        t(
            "files.conflictSummary",
            &[
                ("count", conflicts.len().to_string().as_str()),
                ("files", names(conflicts).as_str()),
            ],
        )
    };
    let mut parts = vec![first];
    if !non_replaceable.is_empty() {
        parts.push(t(
            "files.cannotReplace",
            &[("files", names(non_replaceable).as_str())],
        ));
    }
    parts.join(" \u{b7} ")
}

/// `performUpload()`'s status handling: a 409 with conflicts asks; a status
/// outside 2xx throws the body's error or the fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    AskConflict,
    Ok,
    Failed,
}

pub fn upload_status(status: u16, has_conflicts: bool) -> UploadStatus {
    if status == 409 && has_conflicts {
        return UploadStatus::AskConflict;
    }
    if !(200..300).contains(&status) {
        return UploadStatus::Failed;
    }
    UploadStatus::Ok
}

/// `throw new Error(data.error ?? \`Upload failed (HTTP ${status})\`)`.
pub fn upload_failure_message(status: u16, body_error: Option<&str>) -> String {
    match body_error {
        Some(error) => error.to_string(),
        None => format!("Upload failed (HTTP {status})"),
    }
}

/// `throw new Error(data.error ?? \`Upload check failed (HTTP ${res.status})\`)`.
pub fn upload_check_failure_message(status: u16, body_error: Option<&str>) -> String {
    match body_error {
        Some(error) => error.to_string(),
        None => format!("Upload check failed (HTTP {status})"),
    }
}

/// The strategy `performUpload()` is called with: a plain drop checks first and
/// then uploads with `error`, a conflict answer replaces or skips.
pub const UPLOAD_STRATEGY_ERROR: &str = "error";
pub const UPLOAD_STRATEGY_OVERWRITE: &str = "overwrite";
pub const UPLOAD_STRATEGY_SKIP: &str = "skip";

/// The mention's path and whether it is a directory, from a row's drag data.
pub fn row_mention(relative_path: &str, is_dir: bool) -> String {
    crate::lib::file_fuzzy::build_at_mention_text(relative_path, is_dir)
}

/// The drag data the row writes: `JSON.stringify({ path, mention })`.
pub fn row_drag_data(full_path: &str, mention: &str) -> String {
    format!(
        "{{\"path\":{},\"mention\":{}}}",
        json_string(full_path),
        json_string(mention)
    )
}

/// `remapExpanded()`: a moved or renamed folder stays open under its new path.
pub fn remap_expanded(paths: &[String], from: &str, to: &str) -> (Vec<String>, bool) {
    let mut changed = false;
    let mut next: Vec<String> = Vec::new();
    for path in paths {
        if is_same_or_inside(path, from) {
            next.push(format!("{to}{}", &path[from.len()..]));
            changed = true;
        } else {
            next.push(path.clone());
        }
    }
    (next, changed)
}

/// `performMove()`'s notice: a rename names the file, a move names the folder
/// it went into (relative to the cwd, else its name, else the cwd itself).
pub fn move_notice(
    renamed: bool,
    name: &str,
    directory: &str,
    cwd: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    if renamed {
        return t("files.renamedTo", &[("name", name)]);
    }
    let relative = get_relative_file_path(directory, Some(cwd));
    let shown = if relative.is_empty() {
        let cwd_name = get_file_name(cwd);
        if cwd_name.is_empty() {
            cwd.to_string()
        } else {
            cwd_name
        }
    } else {
        relative
    };
    t(
        "files.movedTo",
        &[("name", name), ("directory", shown.as_str())],
    )
}

/// `submitCreateFolder()`: the created folder is opened unless it is the cwd.
pub fn folder_to_open(directory: &str, cwd: &str) -> Option<String> {
    if directory != cwd {
        Some(directory.to_string())
    } else {
        None
    }
}

/// The drop hint's text: moving a row or uploading files, and the directory the
/// drop would land in (relative to the cwd, else its name, else the cwd).
pub fn drop_hint_text(
    dragging_row: bool,
    drop_target: Option<&str>,
    cwd: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let directory = match drop_target {
        Some(path) => {
            let relative = get_relative_file_path(path, Some(cwd));
            if relative.is_empty() {
                path.to_string()
            } else {
                relative
            }
        }
        None => {
            let name = get_file_name(cwd);
            if name.is_empty() {
                cwd.to_string()
            } else {
                name
            }
        }
    };
    let key = if dragging_row {
        "files.dropToMove"
    } else {
        "files.dropToUpload"
    };
    t(key, &[("directory", directory.as_str())])
}

/// The changes header's `aria-label`: the count and the two line totals.
pub fn change_stats_label(
    count: usize,
    additions: i64,
    deletions: i64,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t(
        "files.changeStats",
        &[
            ("count", count.to_string().as_str()),
            ("additions", additions.to_string().as_str()),
            ("deletions", deletions.to_string().as_str()),
        ],
    )
}

/// `files.changedCount`.
pub fn changed_count_label(count: usize, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(
        "files.changedCount",
        &[("count", count.to_string().as_str())],
    )
}

/// The two line totals' colours: `GIT_STATUS_COLORS.added` and `.deleted`.
pub const ADDITIONS_COLOR: &str = "var(--success)";
pub const DELETIONS_COLOR: &str = "var(--danger)";

/// `fetchGitStatus()`'s answer, reduced to what the panel reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitStatusResponse {
    pub is_git_repository: bool,
    pub files: Vec<GitFileStatus>,
    pub additions: i64,
    pub deletions: i64,
}

/// `isGitRepository ? status.files : []`, and the same for the totals.
pub fn git_status_of_response(response: &GitStatusResponse) -> (Vec<GitFileStatus>, i64, i64) {
    if response.is_git_repository {
        (
            response.files.clone(),
            response.additions,
            response.deletions,
        )
    } else {
        (Vec::new(), 0, 0)
    }
}

/// The changes section: `!changesCollapsed && gitFiles.length > 0`.
pub fn shows_changes(changes_collapsed: bool, git_file_count: usize) -> bool {
    !changes_collapsed && git_file_count > 0
}

/// The tree section: `(changesCollapsed || gitFiles.length === 0) && (!fileSearchOpen || !hasSearchQuery)`.
pub fn shows_tree(
    changes_collapsed: bool,
    git_file_count: usize,
    file_search_open: bool,
    has_search_query: bool,
) -> bool {
    (changes_collapsed || git_file_count == 0) && (!file_search_open || !has_search_query)
}

/// `hasSearchQuery`: a query of only spaces is no query.
pub fn has_search_query(query: &str) -> bool {
    !query.trim().is_empty()
}

/// `refreshToken`: `${refreshKey ?? 0}:${treeRefreshKey}`.
pub fn refresh_token(refresh_key: Option<u64>, tree_refresh_key: u64) -> String {
    format!("{}:{tree_refresh_key}", refresh_key.unwrap_or(0))
}

/// `searchRoots`: every search hit's path as a node of the search tree.
pub fn search_roots(cwd: &str, paths: &[String]) -> Vec<FileNode> {
    crate::lib::search_tree::build_search_tree(paths)
        .into_iter()
        .map(|node| search_node_to_file_node(cwd, &node))
        .collect()
}

fn search_node_to_file_node(cwd: &str, node: &crate::lib::search_tree::SearchTreeNode) -> FileNode {
    FileNode {
        name: node.name.clone(),
        full_path: join_file_path(cwd, &node.path),
        is_dir: node.is_dir,
        size: 0,
        children: Some(
            node.children
                .iter()
                .map(|child| search_node_to_file_node(cwd, child))
                .collect(),
        ),
        loaded: true,
        outside_link_target: None,
        outside_link_encloses: false,
        hidden: None,
    }
}

/// The directories a search's results need open: every folder above a hit,
/// as full paths.
pub fn search_directories(cwd: &str, paths: &[String]) -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    for relative in paths {
        let parts: Vec<&str> = relative.split('/').collect();
        let mut path = String::new();
        for part in parts.iter().take(parts.len().saturating_sub(1)) {
            path = if path.is_empty() {
                part.to_string()
            } else {
                format!("{path}/{part}")
            };
            let full = join_file_path(cwd, &path);
            if !dirs.contains(&full) {
                dirs.push(full);
            }
        }
    }
    dirs
}

/// The search panel's body: loading, an error, nothing found, or the results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchState {
    Loading,
    Error,
    Empty,
    Results,
}

pub fn search_state(loading: bool, error: bool, result_count: usize) -> SearchState {
    if loading {
        return SearchState::Loading;
    }
    if error {
        return SearchState::Error;
    }
    if result_count == 0 {
        SearchState::Empty
    } else {
        SearchState::Results
    }
}

/// The search panel's message keys, in `search_state`'s order.
pub fn search_state_key(state: SearchState) -> Option<&'static str> {
    match state {
        SearchState::Loading => Some("sidebar.searchingFiles"),
        SearchState::Error => Some("i18n.networkError"),
        SearchState::Empty => Some("sidebar.noMatchingFiles"),
        SearchState::Results => None,
    }
}

/// `(data.matches ?? []).filter((entry) => !entry.isDir).map((entry) => entry.path)`.
pub fn search_paths(matches: &[(String, bool)]) -> Vec<String> {
    matches
        .iter()
        .filter(|(_, is_dir)| !is_dir)
        .map(|(path, _)| path.clone())
        .collect()
}

/// A search hit's node key: `${searchQuery}:${node.fullPath}`.
pub fn search_node_key(query: &str, full_path: &str) -> String {
    format!("{query}:{full_path}")
}

/// An opened directory that is a folder to open when the search closes.
pub fn hidden_folder_switch(show_hidden: bool, listed_show_hidden: bool) -> bool {
    show_hidden != listed_show_hidden
}

/// `isHiddenEntryName()` re-exported, so a caller of this file does not need
/// the upload module.
pub fn is_hidden_entry(name: &str) -> bool {
    is_hidden_entry_name(name)
}

// TODO(untranslated): TreeNode — the React row and its DOM drag handlers
// (onDragStart/onDragOver/onDrop writing FILE_ENTRY_DRAG_MIME), the context-menu
// anchor (pointer position, or the element's rect when the keyboard key reports
// none) and the `useEffect` bodies that fetch listings. Their decisions are
// translated above (row_state, drop_effect, can_drop_into, pending_link_target,
// hidden_switch, refresh_switch, lists_on_mount).
// TODO(untranslated): FileExplorer's `return (...)` — the upload pickers
// (`<input type="file" webkitdirectory>`), the search input's focus and the
// FileManageContext provider, which are React plumbing.
// TODO(untranslated): InlineNameInput — the input's selection range (the name
// without its extension, as Finder and VS Code select it) and the
// Enter/Escape/blur handling, which are DOM events. The rule is kept in
// `inline_name_selection`.
// TODO(untranslated): collectDroppedItems()/readDroppedFolder() — the File and
// Directory Entries API; pi-cpui has no browser handle. `prepare_upload_notes`
// keeps the message those results produce.
// TODO(untranslated): copyText() and the `<a download>` click — browser APIs.

/// `InlineNameInput`'s initial selection: from 0 to the last dot of a file's
/// name, so a rename keeps the extension.
pub fn inline_name_selection(initial: &str, is_dir: bool) -> (usize, usize) {
    let chars: Vec<char> = initial.chars().collect();
    let dot = if is_dir { None } else { initial.rfind('.') };
    let end = match dot {
        // `dot > 0`: a leading dot (a dot file) selects the whole name.
        Some(byte_index) if byte_index > 0 => initial[..byte_index].chars().count(),
        _ => chars.len(),
    };
    (0, end)
}

/// `finish()`: a submitted, non-empty name that differs from the initial one is
/// submitted; anything else cancels.
pub fn inline_name_finish(initial: &str, value: &str, submit: bool) -> Option<String> {
    let name = value.trim();
    if submit && !name.is_empty() && name != initial {
        Some(name.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message;

    fn en(key: &str) -> String {
        message(key)
            .unwrap_or_else(|| panic!("missing i18n key {key}"))
            .to_string()
    }

    fn t(key: &str) -> String {
        en(key)
    }

    fn tp(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    fn file_entry(name: &str, is_dir: bool) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            is_dir,
            size: 0,
            modified: String::new(),
            outside_link_target: None,
            outside_link_encloses: false,
            hidden: None,
        }
    }

    fn node(name: &str, full_path: &str, is_dir: bool) -> FileNode {
        FileNode {
            name: name.to_string(),
            full_path: full_path.to_string(),
            is_dir,
            size: 0,
            children: Some(Vec::new()),
            loaded: false,
            outside_link_target: None,
            outside_link_encloses: false,
            hidden: None,
        }
    }

    fn git_status(path: &str, kind: &str, code: &str) -> GitFileStatus {
        GitFileStatus {
            file_path: path.to_string(),
            status: kind.to_string(),
            code: code.to_string(),
        }
    }

    #[test]
    fn module_and_constants_match_source() {
        assert_eq!(MODULE, "components/FileExplorer.tsx");
        assert_eq!(DRAG_EXPAND_DELAY_MS, 600);
        assert_eq!(HIDDEN_ENTRY_OPACITY, 0.55);
        assert_eq!(ROW_INDENT, 14.0);
        assert_eq!(ROW_PADDING_LEFT, 8.0);
        assert_eq!(ROW_PADDING_RIGHT, 8.0);
        assert_eq!(ROW_GAP, 4.0);
        assert_eq!(CHANGE_ROW_PADDING_LEFT, 10.0);
        assert_eq!(CHANGE_ROW_GAP, 6.0);
        assert_eq!(BADGE_SIZE, 14.0);
        assert_eq!(DOT_SIZE, 6.0);
        assert_eq!(FILE_ICON_SIZE, 14.0);
        assert_eq!(CHANGE_ICON_SIZE, 13.0);
        assert_eq!(CHEVRON_SIZE, 10.0);
        assert_eq!(CHEVRON_STROKE, 1.8);
        assert_eq!(SEARCH_DEBOUNCE_MS, 150);
        assert_eq!(SUMMARY_NAME_LIMIT, 5);
        assert_eq!(FILE_ENTRY_DRAG_MIME, "application/x-pi-web-file");
        assert_eq!(ADDITIONS_COLOR, "var(--success)");
        assert_eq!(DELETIONS_COLOR, "var(--danger)");
        assert_eq!(ALLOW_LINK_FAILED, "Failed to allow the linked folder");
        assert_eq!(LIST_FAILED, "Failed to load files");
        assert_eq!(SEARCH_FAILED, "Search failed");
        assert_eq!(UPLOAD_STRATEGY_ERROR, "error");
        assert_eq!(UPLOAD_STRATEGY_OVERWRITE, "overwrite");
        assert_eq!(UPLOAD_STRATEGY_SKIP, "skip");
    }

    #[test]
    fn hidden_reasons_exclude_always() {
        assert_eq!(hidden_reason_from("ignored"), Some(HiddenReason::Ignored));
        assert_eq!(hidden_reason_from("excluded"), Some(HiddenReason::Excluded));
        // `always` is the filter's own value, never a row's.
        assert_eq!(hidden_reason_from("always"), None);
        assert_eq!(hidden_reason_from(""), None);
        assert_eq!(HiddenReason::Ignored.as_str(), "ignored");
        assert_eq!(HiddenReason::Excluded.as_str(), "excluded");
        assert_eq!(HiddenReason::Ignored.key(), "files.hiddenIgnored");
        assert_eq!(HiddenReason::Excluded.key(), "files.hiddenExcluded");
    }

    #[test]
    fn git_status_maps_every_kind() {
        assert_eq!(GIT_STATUS_KINDS.len(), 6);
        for kind in GIT_STATUS_KINDS {
            assert!(git_status_key(kind).is_some(), "key for {kind}");
            assert!(git_status_color(kind).is_some(), "colour for {kind}");
            assert!(!t(git_status_key(kind).unwrap()).is_empty());
        }
        assert_eq!(git_status_key("modified"), Some("files.modified"));
        assert_eq!(git_status_key("untracked"), Some("files.untracked"));
        assert_eq!(git_status_color("renamed"), Some("#60a5fa"));
        assert_eq!(git_status_color("conflict"), Some("var(--danger)"));
        assert_eq!(git_status_key("nope"), None);
        assert_eq!(git_status_color("nope"), None);
        assert_eq!(
            git_status_label("added", &t).as_deref(),
            Some(en("files.added").as_str())
        );
        assert_eq!(git_status_label("nope", &t), None);
    }

    #[test]
    fn the_file_menu_matches_the_source_order() {
        // A directory with a mention handler and a file manager.
        let items = build_file_menu_items(true, &t, true, Some("Show in Finder"));
        assert_eq!(
            menu_item_ids(&items),
            vec![
                "mention",
                "copy-path",
                "reveal",
                "separator-edit",
                "rename",
                "new-folder",
                "separator-delete",
                "delete",
            ]
        );
        assert_eq!(items[0].label, en("files.insertPath"));
        assert_eq!(items[1].shortcut, Some("C"));
        assert_eq!(items[1].label, en("files.copyPath"));
        // The reveal entry takes the file manager's own label.
        assert_eq!(items[2].label, "Show in Finder");
        assert_eq!(items[3].kind, FileMenuItemKind::Separator);
        assert_eq!(items[4].label, en("files.rename"));
        assert_eq!(items[4].shortcut, Some("R"));
        assert_eq!(items[5].shortcut, Some("N"));
        assert_eq!(items[7].label, format!("{}…", en("files.delete")));
        assert!(items[7].danger);
        assert!(!items[6].danger);

        // A file: no new-folder entry, but a download one.
        let file_items = build_file_menu_items(false, &t, true, None);
        assert_eq!(
            menu_item_ids(&file_items),
            vec![
                "mention",
                "copy-path",
                "download",
                "separator-edit",
                "rename",
                "separator-delete",
                "delete",
            ]
        );
        assert_eq!(file_items[2].label, en("files.downloadItem"));

        // No mention handler and no file manager: Copy path is the only entry
        // before the separator.
        let plain = build_file_menu_items(false, &t, false, None);
        assert_eq!(
            menu_item_ids(&plain),
            vec![
                "copy-path",
                "download",
                "separator-edit",
                "rename",
                "separator-delete",
                "delete",
            ]
        );
        // A file with a manager: the reveal entry sits after the download.
        let with_manager = build_file_menu_items(false, &t, false, Some("Reveal"));
        assert_eq!(
            menu_item_ids(&with_manager),
            vec![
                "copy-path",
                "download",
                "reveal",
                "separator-edit",
                "rename",
                "separator-delete",
                "delete",
            ]
        );
        assert_eq!(with_manager[2].label, "Reveal");
    }

    #[test]
    fn same_or_inside_normalizes_slashes_and_the_trailing_slash() {
        assert!(is_same_or_inside("/repo/a", "/repo/a"));
        assert!(is_same_or_inside("/repo/a/b", "/repo/a"));
        // A trailing slash on the ancestor does not change the answer.
        assert!(is_same_or_inside("/repo/a/b", "/repo/a/"));
        // A sibling with the same prefix is not inside.
        assert!(!is_same_or_inside("/repo-ab/x", "/repo-a"));
        assert!(!is_same_or_inside("/repo/a", "/repo/a/b"));
        // Windows separators are normalized first.
        assert!(is_same_or_inside("C:\\repo\\a\\b", "C:\\repo\\a"));
    }

    #[test]
    fn relative_paths_and_api_encoding_match_source() {
        assert_eq!(
            get_relative_file_path("/repo/a/b.txt", None),
            "/repo/a/b.txt"
        );
        assert_eq!(
            get_relative_file_path("/repo/a/b.txt", Some("/repo")),
            "a/b.txt"
        );
        // A cwd with a trailing slash still matches.
        assert_eq!(
            get_relative_file_path("/repo/a/b.txt", Some("/repo/")),
            "a/b.txt"
        );
        // Outside the cwd the full path stays.
        assert_eq!(
            get_relative_file_path("/other/a.txt", Some("/repo")),
            "/other/a.txt"
        );
        // A prefix that is not a whole folder does not match.
        assert_eq!(
            get_relative_file_path("/repo-other/a.txt", Some("/repo")),
            "/repo-other/a.txt"
        );

        assert_eq!(
            encode_file_path_for_api("/repo/a b/c.txt"),
            "repo/a%20b/c.txt"
        );
        assert_eq!(encode_file_path_for_api("/repo/é.txt"), "repo/%C3%A9.txt");
        // A UNC root lives inside the first segment.
        assert_eq!(encode_file_path_for_api("//host/share"), "%2F%2Fhost/share");

        assert_eq!(list_url("/repo", false), "/api/files/repo?type=list");
        assert_eq!(
            list_url("/repo", true),
            "/api/files/repo?type=list&hidden=1"
        );
        assert_eq!(
            allow_link_url("/repo/link"),
            "/api/files/repo/link?type=allow-link"
        );
        assert_eq!(
            upload_check_url("/repo"),
            "/api/files/repo?type=upload-check"
        );
        assert_eq!(
            download_url("/repo/a.txt"),
            "/api/files/repo/a.txt?type=download"
        );
        assert_eq!(git_status_url("/repo"), "/api/git/status?cwd=%2Frepo");
        assert_eq!(
            file_index_url("/repo", "a b"),
            "/api/file-index?cwd=%2Frepo&q=a%20b"
        );
    }

    #[test]
    fn request_bodies_match_source() {
        assert_eq!(allow_link_body("/tmp"), "{\"target\":\"/tmp\"}");
        assert_eq!(
            upload_check_body(&["a.txt".to_string(), "b/c.txt".to_string()]),
            "{\"paths\":[\"a.txt\",\"b/c.txt\"]}"
        );
        assert_eq!(
            row_drag_data("/repo/a.txt", "/repo/a.txt "),
            "{\"path\":\"/repo/a.txt\",\"mention\":\"/repo/a.txt \"}"
        );
        // Quotes are escaped.
        assert_eq!(allow_link_body("a\"b"), "{\"target\":\"a\\\"b\"}");
    }

    #[test]
    fn error_messages_match_source() {
        assert_eq!(
            response_error("Failed to load files", 500, None),
            "Failed to load files (HTTP 500)"
        );
        assert_eq!(
            response_error("Failed to load files", 500, Some("nope")),
            "nope"
        );
        assert_eq!(
            git_status_failed(404),
            "Failed to load Git status (HTTP 404)"
        );
        assert_eq!(
            upload_failure_message(500, None),
            "Upload failed (HTTP 500)"
        );
        assert_eq!(upload_failure_message(500, Some("too big")), "too big");
        assert_eq!(
            upload_check_failure_message(413, None),
            "Upload check failed (HTTP 413)"
        );
        assert_eq!(upload_check_failure_message(413, Some("no")), "no");
    }

    #[test]
    fn entries_become_nodes() {
        let dir_node = node_from_entry("/repo", &file_entry("src", true));
        assert_eq!(dir_node.full_path, "/repo/src");
        assert_eq!(dir_node.children, Some(Vec::new()));
        assert!(!dir_node.loaded);
        let file_node = node_from_entry("/repo", &file_entry("a.txt", false));
        assert_eq!(file_node.children, None);
        assert!(file_node.loaded);
        // The link fields are carried over.
        let mut link = file_entry("out", true);
        link.outside_link_target = Some("/tmp".into());
        link.outside_link_encloses = true;
        let link_node = node_from_entry("/repo", &link);
        assert_eq!(link_node.outside_link_target.as_deref(), Some("/tmp"));
        assert!(link_node.outside_link_encloses);
    }

    #[test]
    fn the_row_state_inherits_the_hidden_reason() {
        let dir = node("src", "/repo/src", true);
        let open = |path: &str| path == "/repo/src";
        let state = row_state(&dir, 0, &open, None, None, None, false, false, false);
        assert!(state.open);
        assert!(!state.renaming);
        assert_eq!(state.hidden, None);
        assert_eq!(state.move_target_directory, "/repo/src");

        let renamed = row_state(
            &dir,
            0,
            &open,
            Some("/repo/src"),
            None,
            None,
            false,
            false,
            false,
        );
        assert!(renamed.renaming);

        // Inside a hidden directory every entry inherits the reason.
        let mut hidden_dir = node("ignored", "/repo/ignored", true);
        hidden_dir.hidden = Some(HiddenReason::Excluded);
        let inside = row_state(
            &node("a.txt", "/repo/ignored/a.txt", false),
            1,
            &open,
            None,
            Some(HiddenReason::Ignored),
            None,
            false,
            false,
            false,
        );
        // The node's own reason wins over the parent's.
        let inherited = row_state(
            &hidden_dir,
            0,
            &open,
            None,
            Some(HiddenReason::Ignored),
            None,
            false,
            false,
            false,
        );
        assert_eq!(inherited.hidden, Some(HiddenReason::Excluded));
        assert_eq!(inside.hidden, Some(HiddenReason::Ignored));
        assert_eq!(inside.move_target_directory, "/repo/ignored");

        let target = row_state(
            &dir,
            0,
            &open,
            None,
            None,
            Some("/repo/src"),
            true,
            true,
            false,
        );
        assert!(target.is_drop_target);
        assert!(target.highlighted);
        assert!(target.contains_git_changes);
        // A file never contains changes, even with a status.
        let file_state = row_state(
            &node("a.txt", "/repo/a.txt", false),
            0,
            &open,
            None,
            None,
            Some("/repo/a.txt"),
            false,
            true,
            true,
        );
        assert!(!file_state.is_drop_target);
        assert!(!file_state.contains_git_changes);
    }

    #[test]
    fn entry_title_and_opacity_follow_the_reason() {
        assert_eq!(entry_title("/repo/a.txt", None, &t), "/repo/a.txt");
        assert_eq!(
            entry_title("/repo/a.txt", Some(HiddenReason::Ignored), &t),
            format!("/repo/a.txt\n{}", en("files.hiddenIgnored"))
        );
        assert_eq!(entry_opacity(None), 1.0);
        assert_eq!(entry_opacity(Some(HiddenReason::Ignored)), 0.55);
        assert_eq!(entry_text_color(None), "var(--text)");
        assert_eq!(
            entry_text_color(Some(HiddenReason::Excluded)),
            "var(--text-muted)"
        );
        assert_eq!(chevron_transform(true), "rotate(90deg)");
        assert_eq!(chevron_transform(false), "none");
    }

    #[test]
    fn drop_effects_match_the_drag_type() {
        assert_eq!(
            drop_effect(true, &[FILE_ENTRY_DRAG_MIME], true, true),
            DropEffect::Move
        );
        assert_eq!(
            drop_effect(true, &[FILE_ENTRY_DRAG_MIME], true, false),
            DropEffect::None
        );
        // A `Files` drag over a directory copies.
        assert_eq!(
            drop_effect(false, &["Files"], true, false),
            DropEffect::Copy
        );
        assert_eq!(
            drop_effect(false, &["Files"], false, true),
            DropEffect::None
        );
        // A row drag over a file is left alone.
        assert_eq!(
            drop_effect(true, &[FILE_ENTRY_DRAG_MIME], false, true),
            DropEffect::Move
        );
        assert_eq!(
            drop_effect(false, &["text/plain"], true, true),
            DropEffect::None
        );
    }

    #[test]
    fn can_drop_into_rejects_its_own_folder() {
        assert!(!can_drop_into(None, "/repo/a"));
        // Its own folder is no move.
        assert!(!can_drop_into(Some("/repo/a"), "/repo"));
        // Inside itself is no move.
        assert!(!can_drop_into(Some("/repo/a"), "/repo/a/b"));
        assert!(can_drop_into(Some("/repo/a"), "/repo/b"));
        // A file's own directory is the same test.
        assert!(!can_drop_into(Some("/repo/a.txt"), "/repo"));
        assert!(can_drop_into(Some("/repo/a.txt"), "/repo/src"));
    }

    #[test]
    fn the_drag_expand_timer_needs_a_closed_folder() {
        assert!(drag_expand_pending(true, true, false, false));
        assert!(!drag_expand_pending(false, true, false, false));
        assert!(!drag_expand_pending(true, false, false, false));
        assert!(!drag_expand_pending(true, true, true, false));
        assert!(!drag_expand_pending(true, true, false, true));
    }

    #[test]
    fn a_link_waits_for_its_target_to_be_allowed() {
        assert_eq!(pending_link_target(None, None), None);
        assert_eq!(pending_link_target(Some("/tmp"), None), Some("/tmp"));
        assert_eq!(pending_link_target(Some("/tmp"), Some("/tmp")), None);
        assert_eq!(
            pending_link_target(Some("/tmp"), Some("/other")),
            Some("/tmp")
        );
        assert!(link_asks_confirmation(true));
        assert!(!link_asks_confirmation(false));
        assert_eq!(
            outside_link_label("/tmp", &tp),
            tp("files.outsideLink", &[("target", "/tmp")])
        );
        assert_eq!(
            enclosing_link_confirm("/tmp", &tp),
            tp("files.allowEnclosingLinkConfirm", &[("target", "/tmp")])
        );
    }

    #[test]
    fn clicks_and_listings_follow_the_source() {
        assert_eq!(row_click(true), RowClick::Toggle);
        assert_eq!(row_click(false), RowClick::Open);
        // Opening a loaded directory needs no listing; opening a fresh one does.
        assert_eq!(toggle_result(false, false, false), (true, true));
        assert_eq!(toggle_result(false, true, false), (true, false));
        assert_eq!(toggle_result(true, false, false), (false, false));
        // A pending link is asked about instead of listed.
        assert_eq!(toggle_result(false, false, true), (true, false));
        assert!(should_list(false, false));
        assert!(should_list(true, true));
        assert!(!should_list(true, false));

        assert_eq!(hidden_switch(false, true, false), HiddenSwitch::Nothing);
        assert_eq!(hidden_switch(true, true, false), HiddenSwitch::Reload);
        assert_eq!(hidden_switch(true, false, false), HiddenSwitch::Unload);
        assert_eq!(hidden_switch(true, true, true), HiddenSwitch::Unload);
        assert_eq!(refresh_switch(false, true, false), HiddenSwitch::Nothing);
        assert_eq!(refresh_switch(true, true, true), HiddenSwitch::Nothing);
        assert_eq!(refresh_switch(true, true, false), HiddenSwitch::Reload);
        assert_eq!(refresh_switch(true, false, false), HiddenSwitch::Unload);

        assert!(lists_on_mount(true, true, false, false, false));
        assert!(!lists_on_mount(false, true, false, false, false));
        assert!(!lists_on_mount(true, false, false, false, false));
        assert!(!lists_on_mount(true, true, true, false, false));
        assert!(!lists_on_mount(true, true, false, true, false));
        assert!(!lists_on_mount(true, true, false, false, true));
        assert!(hidden_folder_switch(true, false));
        assert!(!hidden_folder_switch(true, true));
    }

    #[test]
    fn change_rows_split_the_directory_from_the_name() {
        let row = change_row_name("/repo/src/a.txt", "/repo", false);
        assert_eq!(row.dir_part, "src/");
        assert_eq!(row.base_name, "a.txt");
        assert_eq!(row.name, "a.txt");
        // A file at the cwd has no directory part.
        let root = change_row_name("/repo/a.txt", "/repo", false);
        assert_eq!(root.dir_part, "");
        assert_eq!(root.base_name, "a.txt");
        // A tree row shows the file name only.
        let tree = change_row_name("/repo/src/a.txt", "/repo", true);
        assert_eq!(tree.dir_part, "");
        assert_eq!(tree.base_name, "a.txt");
        // A path outside the cwd keeps its slashes in the name.
        let outside = change_row_name("/other/a.txt", "/repo", false);
        assert_eq!(outside.dir_part, "/other/");
        assert_eq!(outside.base_name, "a.txt");
        assert_eq!(change_row_mention("/repo/src/a.txt", "/repo"), "src/a.txt");
    }

    #[test]
    fn changed_directories_reach_the_cwd() {
        let files = vec![
            git_status("/repo/src/a.txt", "modified", "M"),
            git_status("/repo/src/deep/b.txt", "added", "A"),
            git_status("/other/c.txt", "added", "A"),
        ];
        let dirs = changed_directory_paths("/repo", &files);
        assert!(dirs.contains(&"/repo/src".to_string()));
        assert!(dirs.contains(&"/repo/src/deep".to_string()));
        assert!(dirs.contains(&"/repo".to_string()));
        // A file outside the cwd contributes nothing.
        assert!(!dirs.iter().any(|dir| dir.starts_with("/other")));
        // Each directory appears once.
        let mut sorted = dirs.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), dirs.len());

        let by_path = git_status_by_path(&files);
        assert_eq!(
            git_status_of(&by_path, "/repo/src/a.txt").map(|s| s.code.clone()),
            Some("M".into())
        );
        assert_eq!(git_status_of(&by_path, "/repo/none.txt"), None);
        // Windows separators are normalized before the lookup.
        let win = git_status_by_path(&[git_status("C:\\repo\\a.txt", "added", "A")]);
        assert!(git_status_of(&win, "C:\\repo\\a.txt").is_some());
    }

    #[test]
    fn the_changes_tree_keys_paths_relatively() {
        let files = vec![git_status("/repo/src/a.txt", "modified", "M")];
        let map = changes_by_relative_path("/repo", &files);
        assert_eq!(map[0].0, "src/a.txt");
        assert_eq!(map[0].1.code, "M");
        // Leading slashes are stripped.
        let outside = changes_by_relative_path("/repo", &[git_status("/other/a.txt", "added", "A")]);
        assert_eq!(outside[0].0, "other/a.txt");
        let tree = crate::lib::search_tree::build_search_tree(
            &map.iter()
                .map(|(path, _)| path.clone())
                .collect::<Vec<String>>(),
        );
        assert_eq!(tree[0].name, "src");
        assert!(!changes_folder_open(&|path: &str| path == "src", "src"));
        assert!(changes_folder_open(&|_path: &str| false, "src"));
    }

    #[test]
    fn the_changes_view_toggle_swaps() {
        assert_eq!(next_changes_view_mode("list"), "tree");
        assert_eq!(next_changes_view_mode("tree"), "list");
        assert_eq!(changes_view_toggle_key("list"), "files.viewAsTree");
        assert_eq!(changes_view_toggle_key("tree"), "files.viewAsList");
        assert!(changes_view_pressed("tree"));
        assert!(!changes_view_pressed("list"));
        assert_eq!(changes_view_mode_from(Some("tree")), "tree");
        assert_eq!(changes_view_mode_from(Some("list")), "list");
        assert_eq!(changes_view_mode_from(None), "list");
        assert_eq!(changes_view_mode_from(Some("nope")), "list");

        let paths = vec!["a".to_string()];
        assert_eq!(toggled_paths(&paths, "b", true), vec!["a", "b"]);
        // Adding twice keeps one entry.
        assert_eq!(toggled_paths(&paths, "a", true), vec!["a"]);
        assert_eq!(toggled_paths(&paths, "a", false), Vec::<String>::new());
    }

    #[test]
    fn names_are_summarized_at_five() {
        let names: Vec<String> = vec!["a".into(), "b".into()];
        assert_eq!(
            summarize_names(&names, &|count| format!("+{count}"), 5),
            "a, b"
        );
        let many: Vec<String> = (1..=7).map(|index| format!("f{index}")).collect();
        assert_eq!(
            summarize_names(&many, &|count| format!("+{count} more"), 5),
            "f1, f2, f3, f4, f5 +2 more"
        );
        assert_eq!(
            summarize_names(
                &many,
                &|count| tp("files.moreNames", &[("count", count.to_string().as_str())]),
                5
            ),
            format!(
                "f1, f2, f3, f4, f5 {}",
                tp("files.moreNames", &[("count", "2")])
            )
        );
    }

    #[test]
    fn upload_totals_and_top_entries() {
        assert_eq!(upload_total_bytes(&[1, 2, 3]), 6);
        assert_eq!(upload_total_bytes(&[]), 0);
        assert!(!upload_too_large(MAX_UPLOAD_TOTAL_BYTES as u64));
        assert!(upload_too_large(MAX_UPLOAD_TOTAL_BYTES as u64 + 1));
        assert!(
            upload_too_large_text(MAX_UPLOAD_TOTAL_BYTES as u64 + 1, &tp)
                .contains(&format_image_bytes(MAX_UPLOAD_TOTAL_BYTES as f64))
        );

        let paths = vec![
            "a.txt".to_string(),
            "folder/b.txt".to_string(),
            "folder/c.txt".to_string(),
            "a.txt".to_string(),
        ];
        assert_eq!(
            upload_top_entries(&paths),
            vec![("a.txt".to_string(), false), ("folder".to_string(), true)]
        );
        assert_eq!(
            uploaded_highlights("/repo", &paths),
            vec!["/repo/a.txt".to_string(), "/repo/folder".to_string()]
        );
        assert_eq!(
            upload_mention_paths("/repo", "/repo", &["folder/b.txt".to_string()]),
            vec![("folder".to_string(), true)]
        );
        assert_eq!(
            uploading_text(40, &tp),
            tp("files.uploading", &[("progress", "40")])
        );
    }

    #[test]
    fn the_upload_phase_and_status() {
        assert_eq!(UploadPhase::Idle.as_str(), "idle");
        assert_eq!(UploadPhase::Checking.as_str(), "checking");
        assert_eq!(UploadPhase::Uploading.as_str(), "uploading");
        assert!(!UploadPhase::Idle.busy());
        assert!(UploadPhase::Checking.busy());
        assert!(UploadPhase::Uploading.busy());
        assert_eq!(UploadPhase::Checking.status_key(), "files.checking");
        assert_eq!(UploadPhase::Uploading.status_key(), "files.uploading");

        assert_eq!(upload_status(409, true), UploadStatus::AskConflict);
        assert_eq!(upload_status(409, false), UploadStatus::Failed);
        assert_eq!(upload_status(200, false), UploadStatus::Ok);
        assert_eq!(upload_status(204, false), UploadStatus::Ok);
        assert_eq!(upload_status(300, false), UploadStatus::Failed);
        assert_eq!(upload_status(500, true), UploadStatus::Failed);
    }

    #[test]
    fn upload_notices_list_what_happened() {
        let data = UploadResponse {
            uploaded: vec!["a.txt".into()],
            skipped: vec!["b.txt".into()],
            errors: vec![
                ("c.txt".into(), Some("too big".into())),
                ("d.txt".into(), None),
            ],
            ..Default::default()
        };
        let parts = upload_result_parts(&data, &["note".to_string()], &tp);
        assert_eq!(parts[0], tp("files.uploadedCount", &[("count", "1")]));
        assert_eq!(parts[1], tp("files.skippedCount", &[("count", "1")]));
        assert_eq!(
            parts[2],
            format!(
                "{}: c.txt (too big), d.txt",
                tp("files.failedCount", &[("count", "2")])
            )
        );
        assert_eq!(parts[3], "note");
        assert!(upload_notice_sticky(&data, &[]));
        assert!(upload_notice_sticky(
            &UploadResponse::default(),
            &["note".to_string()]
        ));
        assert!(!upload_notice_sticky(&UploadResponse::default(), &[]));

        let empty = upload_result_parts(&UploadResponse::default(), &[], &tp);
        assert!(empty.is_empty());
    }

    #[test]
    fn upload_notes_and_conflicts() {
        let notes =
            prepare_upload_notes(&["empty".to_string()], &[("x".into(), "boom".into())], &tp);
        assert_eq!(notes[0], tp("files.folderEmpty", &[("names", "empty")]));
        assert_eq!(notes[1], "x: boom");
        assert!(prepare_upload_notes(&[], &[], &tp).is_empty());

        let one = conflict_message(&["a.txt".to_string()], &[], &tp);
        assert_eq!(one, tp("files.conflictSummaryOne", &[("files", "a.txt")]));
        let many = conflict_message(&["a".into(), "b".into()], &["c".into()], &tp);
        assert!(many.starts_with(&tp(
            "files.conflictSummary",
            &[("count", "2"), ("files", "a, b")]
        )));
        assert!(many.contains('\u{b7}'));
        assert!(many.contains(&tp("files.cannotReplace", &[("files", "c")])));
    }

    #[test]
    fn moving_renames_and_keeps_folders_open() {
        let paths = vec![
            "/repo/a".to_string(),
            "/repo/a/b".to_string(),
            "/repo/c".to_string(),
        ];
        let (next, changed) = remap_expanded(&paths, "/repo/a", "/repo/z");
        assert!(changed);
        assert_eq!(next, vec!["/repo/z", "/repo/z/b", "/repo/c"]);
        let (same, changed) = remap_expanded(&paths, "/repo/x", "/repo/y");
        assert!(!changed);
        assert_eq!(same, paths);

        assert_eq!(
            move_notice(true, "b.txt", "/repo/src", "/repo", &tp),
            tp("files.renamedTo", &[("name", "b.txt")])
        );
        assert_eq!(
            move_notice(false, "b.txt", "/repo/src", "/repo", &tp),
            tp("files.movedTo", &[("name", "b.txt"), ("directory", "src")])
        );
        // The cwd itself is not inside itself, so the whole path is shown.
        assert_eq!(
            move_notice(false, "b.txt", "/repo", "/repo", &tp),
            tp(
                "files.movedTo",
                &[("name", "b.txt"), ("directory", "/repo")]
            )
        );
        assert_eq!(
            folder_to_open("/repo/src", "/repo"),
            Some("/repo/src".into())
        );
        assert_eq!(folder_to_open("/repo", "/repo"), None);
    }

    #[test]
    fn the_drop_hint_names_the_directory() {
        assert_eq!(
            drop_hint_text(true, Some("/repo/src"), "/repo", &tp),
            tp("files.dropToMove", &[("directory", "src")])
        );
        assert_eq!(
            drop_hint_text(false, Some("/repo"), "/repo", &tp),
            tp("files.dropToUpload", &[("directory", "/repo")])
        );
        // Without a target the cwd's name is shown.
        assert_eq!(
            drop_hint_text(false, None, "/repo", &tp),
            tp("files.dropToUpload", &[("directory", "repo")])
        );
    }

    #[test]
    fn the_changes_header_counts() {
        assert_eq!(
            change_stats_label(3, 10, 2, &tp),
            tp(
                "files.changeStats",
                &[("count", "3"), ("additions", "10"), ("deletions", "2")]
            )
        );
        assert_eq!(
            changed_count_label(3, &tp),
            tp("files.changedCount", &[("count", "3")])
        );
        assert!(shows_changes(false, 1));
        assert!(!shows_changes(true, 1));
        assert!(!shows_changes(false, 0));
        assert!(shows_tree(true, 1, false, false));
        assert!(shows_tree(false, 0, false, false));
        assert!(!shows_tree(false, 1, false, false));
        assert!(!shows_tree(true, 1, true, true));
        assert!(shows_tree(true, 1, true, false));
        // A repository answer, and a non-repository one.
        let response = GitStatusResponse {
            is_git_repository: true,
            files: vec![git_status("/repo/a.txt", "added", "A")],
            additions: 3,
            deletions: 1,
        };
        assert_eq!(git_status_of_response(&response).0.len(), 1);
        assert_eq!(git_status_of_response(&response).1, 3);
        let plain = GitStatusResponse {
            is_git_repository: false,
            ..response
        };
        assert!(git_status_of_response(&plain).0.is_empty());
        assert_eq!(git_status_of_response(&plain).1, 0);
    }

    #[test]
    fn search_results_become_a_tree() {
        assert!(!has_search_query(""));
        assert!(!has_search_query("   "));
        assert!(has_search_query(" a "));
        let matches = vec![("a.txt".to_string(), false), ("src".to_string(), true)];
        assert_eq!(search_paths(&matches), vec!["a.txt"]);
        assert_eq!(refresh_token(None, 0), "0:0");
        assert_eq!(refresh_token(Some(4), 2), "4:2");

        let roots = search_roots("/repo", &["src/a.txt".to_string(), "b.txt".to_string()]);
        assert_eq!(roots.len(), 2);
        assert_eq!(roots[0].name, "src");
        assert_eq!(roots[0].full_path, "/repo/src");
        assert!(roots[0].is_dir);
        assert!(roots[0].loaded);
        assert_eq!(
            roots[0].children.as_ref().unwrap()[0].full_path,
            "/repo/src/a.txt"
        );
        assert_eq!(roots[1].name, "b.txt");

        assert_eq!(
            search_directories("/repo", &["src/deep/a.txt".to_string()]),
            vec!["/repo/src", "/repo/src/deep"]
        );
        assert!(search_directories("/repo", &["a.txt".to_string()]).is_empty());
        assert_eq!(search_node_key("q", "/repo/a.txt"), "q:/repo/a.txt");
    }

    #[test]
    fn the_search_panel_states() {
        assert_eq!(search_state(true, false, 0), SearchState::Loading);
        assert_eq!(search_state(false, true, 3), SearchState::Error);
        assert_eq!(search_state(false, false, 0), SearchState::Empty);
        assert_eq!(search_state(false, false, 1), SearchState::Results);
        assert_eq!(
            search_state_key(SearchState::Loading),
            Some("sidebar.searchingFiles")
        );
        assert_eq!(
            search_state_key(SearchState::Error),
            Some("i18n.networkError")
        );
        assert_eq!(
            search_state_key(SearchState::Empty),
            Some("sidebar.noMatchingFiles")
        );
        assert_eq!(search_state_key(SearchState::Results), None);
        assert!(is_hidden_entry(".git"));
        assert!(!is_hidden_entry("src"));
    }

    #[test]
    fn the_rename_input_selects_the_name_without_its_extension() {
        assert_eq!(inline_name_selection("a.txt", false), (0, 1));
        assert_eq!(inline_name_selection("a.tar.gz", false), (0, 5));
        // A directory has no extension to keep.
        assert_eq!(inline_name_selection("a.txt", true), (0, 5));
        // A dot file keeps its whole name.
        assert_eq!(inline_name_selection(".env", false), (0, 4));
        assert_eq!(inline_name_selection("", false), (0, 0));
        assert_eq!(inline_name_selection("é.txt", false), (0, 1));

        assert_eq!(
            inline_name_finish("a.txt", " b.txt ", true).as_deref(),
            Some("b.txt")
        );
        // The same name, an empty one or a cancelled one cancels.
        assert_eq!(inline_name_finish("a.txt", "a.txt", true), None);
        assert_eq!(inline_name_finish("a.txt", "  ", true), None);
        assert_eq!(inline_name_finish("a.txt", "b.txt", false), None);
    }

    #[test]
    fn the_row_mention_and_drag_data() {
        // A directory keeps its slash and opens the menu; a file closes the token.
        assert_eq!(row_mention("src", true), "src/ ");
        assert_eq!(row_mention("a.txt", false), "a.txt ");
        // A path with a space is quoted.
        assert_eq!(row_mention("my dir", true), "\"my dir/\" ");
    }

    #[test]
    fn every_key_the_explorer_uses_exists() {
        let keys: &[&str] = &[
            "files.insertPath",
            "files.copyPath",
            "files.downloadItem",
            "files.rename",
            "files.newFolder",
            "files.delete",
            "files.outsideLink",
            "files.outsideLinkEncloses",
            "files.allowEnclosingLinkConfirm",
            "files.allowOutsideLinkTitle",
            "files.allowOutsideLink",
            "files.newlyUploaded",
            "files.containsChangedFiles",
            "files.hiddenIgnored",
            "files.hiddenExcluded",
            "files.more",
            "files.uploadedCount",
            "files.skippedCount",
            "files.failedCount",
            "files.moreNames",
            "files.mention",
            "files.conflictSummaryOne",
            "files.conflictSummary",
            "files.cannotReplace",
            "files.replace",
            "files.skipExisting",
            "files.folderEmpty",
            "files.uploadTooLarge",
            "files.checking",
            "files.uploading",
            "files.changeStats",
            "files.changedCount",
            "files.viewAsTree",
            "files.viewAsList",
            "files.loading",
            "files.noFiles",
            "files.dropToMove",
            "files.dropToUpload",
            "files.renamedTo",
            "files.movedTo",
            "files.undo",
            "files.deletedEntry",
            "files.copiedPath",
            "sidebar.searchFilesPlaceholder",
            "sidebar.searchFiles",
            "sidebar.clearSearch",
            "sidebar.searchingFiles",
            "sidebar.noMatchingFiles",
            "sidebar.fileActions",
            "sidebar.cancel",
            "files.deleteHeading",
            "files.deleteFolderNote",
            "files.deleteNote",
            "i18n.networkError",
        ];
        for key in keys {
            assert!(!en(key).is_empty(), "key {key}");
        }
        for kind in GIT_STATUS_KINDS {
            assert!(!en(git_status_key(kind).unwrap()).is_empty());
        }
        for reason in [HiddenReason::Ignored, HiddenReason::Excluded] {
            assert!(!en(reason.key()).is_empty());
        }
    }
}

#[cfg(test)]
mod file_explorer_depth_tests {
    use super::*;

    #[test]
    fn change_view_and_search_state_rules() {
        assert_eq!(next_changes_view_mode("list"), "tree");
        assert_eq!(next_changes_view_mode("tree"), "list");
        assert_eq!(next_changes_view_mode(""), "list");
        assert_eq!(changes_view_toggle_key("list"), "files.viewAsTree");
        assert_eq!(changes_view_toggle_key("tree"), "files.viewAsList");
        assert!(changes_view_pressed("tree"));
        assert!(!changes_view_pressed("list"));
        assert_eq!(changes_view_mode_from(Some("tree")), "tree");
        assert_eq!(changes_view_mode_from(Some("other")), "list");
        assert_eq!(changes_view_mode_from(None), "list");
        assert!(shows_changes(false, 1));
        assert!(!shows_changes(true, 1));
        assert!(!shows_changes(false, 0));
        assert!(shows_tree(true, 0, false, false));
        assert!(!shows_tree(false, 2, false, false));
        assert!(!shows_tree(true, 0, true, true));
        assert!(has_search_query("abc"));
        assert!(!has_search_query("   \t"));
        assert_eq!(refresh_token(None, 4), "0:4");
        assert_eq!(refresh_token(Some(7), 4), "7:4");
    }

    #[test]
    fn search_panel_states_and_messages() {
        assert_eq!(search_state(true, true, 5), SearchState::Loading);
        assert_eq!(search_state(false, true, 5), SearchState::Error);
        assert_eq!(search_state(false, false, 0), SearchState::Empty);
        assert_eq!(search_state(false, false, 2), SearchState::Results);
        assert_eq!(search_state_key(SearchState::Loading), Some("sidebar.searchingFiles"));
        assert_eq!(search_state_key(SearchState::Error), Some("i18n.networkError"));
        assert_eq!(search_state_key(SearchState::Empty), Some("sidebar.noMatchingFiles"));
        assert_eq!(search_state_key(SearchState::Results), None);
        let matches = vec![("/a".to_string(), false), ("/dir".to_string(), true), ("/b".to_string(), false)];
        assert_eq!(search_paths(&matches), vec!["/a".to_string(), "/b".to_string()]);
        assert_eq!(search_node_key("q", "/a"), "q:/a");
        assert!(hidden_folder_switch(true, false));
        assert!(!hidden_folder_switch(true, true));
        assert!(is_hidden_entry(".git"));
        assert!(!is_hidden_entry("src"));
    }

    #[test]
    fn inline_rename_selection_and_finish() {
        assert_eq!(inline_name_selection("note.txt", false), (0, 4));
        assert_eq!(inline_name_selection(".env", false), (0, 4));
        assert_eq!(inline_name_selection("a.b.c", false), (0, 3));
        assert_eq!(inline_name_selection("folder.name", true), (0, 11));
        assert_eq!(inline_name_finish("a", "b", true), Some("b".to_string()));
        assert_eq!(inline_name_finish("a", " a ", true), None);
        assert_eq!(inline_name_finish("a", "b", false), None);
        assert_eq!(inline_name_finish("a", "  ", true), None);
    }

    #[test]
    fn uploads_drag_data_and_names() {
        let names = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let more = |count: usize| format!("+{count} more");
        assert_eq!(summarize_names(&names, &more, 3), "a, b, c");
        assert_eq!(summarize_names(&names, &more, 2), "a, b +1 more");
        let entries = upload_top_entries(&[
            "dir/a.txt".into(),
            "dir/b.txt".into(),
            "top.txt".into(),
        ]);
        assert_eq!(entries, vec![("dir".to_string(), true), ("top.txt".to_string(), false)]);
        assert_eq!(upload_total_bytes(&[1, 2, 3]), 6);
        assert_eq!(upload_too_large(MAX_UPLOAD_TOTAL_BYTES as u64), false);
        assert_eq!(upload_too_large(MAX_UPLOAD_TOTAL_BYTES as u64 + 1), true);
        assert_eq!(folder_to_open("/a", "/a"), None);
        assert_eq!(folder_to_open("/a/b", "/a"), Some("/a/b".to_string()));
        let remapped = remap_expanded(&["/a".into(), "/a/b".into(), "/c".into()], "/a", "/x");
        assert_eq!(remapped.0, vec!["/x".to_string(), "/x/b".to_string(), "/c".to_string()]);
        assert!(remapped.1);
        let noop = remap_expanded(&["/c".into()], "/a", "/x");
        assert_eq!(noop.0, vec!["/c".to_string()]);
        assert!(!noop.1);
        assert_eq!(row_drag_data("/a", "/a"), "{\"path\":\"/a\",\"mention\":\"/a\"}");
        assert_eq!(UPLOAD_STRATEGY_ERROR, "error");
        assert_eq!(UPLOAD_STRATEGY_OVERWRITE, "overwrite");
        assert_eq!(UPLOAD_STRATEGY_SKIP, "skip");
    }
}
