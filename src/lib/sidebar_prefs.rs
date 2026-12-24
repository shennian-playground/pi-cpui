//! Translated from pi-web lib/sidebar-prefs.ts, function by function.
//!
//! Per-browser sidebar preferences: the active tab (sessions or files), the user's
//! explicit project group expand/collapse choices, the archive view's folded projects,
//! whether the pinned section is collapsed, the session list's mode (by project or
//! recent) and the recent list's folded date sections, whether the files section below
//! the sessions is collapsed, whether the files tab or section lists ignored files,
//! whether the Git changes panel shows a flat list or a folder tree, and the folders the
//! worktree listing last found outside git.
//! Best-effort localStorage, like the other sidebar memories: privacy mode or quota
//! errors fall back to defaults.

use crate::lib::session_tree::{RecentSection, SidebarListMode, RECENT_SECTIONS};
use crate::lib::tab_session::StorageLike;
use crate::lib::tool_fields::{json_stringify, JsonValue};

pub const SIDEBAR_TAB_STORAGE_KEY: &str = "pi-web:sidebar-tab";
pub const GROUP_EXPANSION_STORAGE_KEY: &str = "pi-web:sidebar-groups-v2";
/// The group choices before v2. A group that stopped being current was saved there as
/// open, so every project ever visited came back expanded; its `true` entries cannot be
/// told from the user's own, and only its collapses move to v2 (load_group_expansion).
pub const LEGACY_GROUP_EXPANSION_STORAGE_KEY: &str = "pi-web:sidebar-groups";
pub const ARCHIVE_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-archive-collapsed";
pub const PINNED_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-pins-collapsed";
pub const LIST_MODE_STORAGE_KEY: &str = "pi-web:sidebar-list-mode";
pub const RECENT_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-recent-collapsed";
pub const SHOW_IGNORED_FILES_STORAGE_KEY: &str = "pi-web:sidebar-files-show-ignored";
pub const FILES_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-files-collapsed";
pub const CHANGES_VIEW_MODE_STORAGE_KEY: &str = "pi-web:sidebar-changes-view-mode";
pub const NON_GIT_CWDS_STORAGE_KEY: &str = "pi-web:sidebar-non-git-cwds";
/// Keys nothing reads now: the sessions/explorer split's, which the two tabs replaced,
/// and the group choices before v2 (load_group_expansion reads them only while v2 is
/// missing).
pub const RETIRED_STORAGE_KEYS: [&str; 3] = [
    "pi-web:file-explorer:open",
    "pi-web:sidebar-session-pane-height",
    LEGACY_GROUP_EXPANSION_STORAGE_KEY,
];

/// Oldest choices are dropped beyond this many project keys.
pub const MAX_GROUP_EXPANSION_ENTRIES: usize = 300;
/// Oldest folders are dropped beyond this many.
pub const MAX_NON_GIT_CWDS: usize = 50;

/// `SidebarTab`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarTab {
    Sessions,
    Files,
}

impl SidebarTab {
    pub fn as_str(self) -> &'static str {
        match self {
            SidebarTab::Sessions => "sessions",
            SidebarTab::Files => "files",
        }
    }
}

/// Flat list (default) or folder tree for the Git changes panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangesViewMode {
    List,
    Tree,
}

impl ChangesViewMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ChangesViewMode::List => "list",
            ChangesViewMode::Tree => "tree",
        }
    }
}

/// `Object.entries()` of a JSON object.
fn object_entries(value: &JsonValue) -> Option<&[(String, JsonValue)]> {
    match value {
        JsonValue::Object(entries) => Some(entries),
        _ => None,
    }
}

fn array_items(value: &JsonValue) -> Option<&[JsonValue]> {
    match value {
        JsonValue::Array(items) => Some(items),
        _ => None,
    }
}

fn text_of(value: &JsonValue) -> Option<&str> {
    match value {
        JsonValue::Text(text) => Some(text),
        _ => None,
    }
}

/// `cleanGroupExpansion()`: only boolean entries survive; `__proto__` is never a project
/// key.
pub fn clean_group_expansion(value: Option<&JsonValue>) -> Vec<(String, bool)> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(entries) = object_entries(value) else {
        return Vec::new();
    };
    let mut result: Vec<(String, bool)> = Vec::new();
    for (key, expanded) in entries {
        if key == "__proto__" {
            continue;
        }
        let JsonValue::Bool(expanded) = expanded else {
            continue;
        };
        result.push((key.clone(), *expanded));
    }
    result
}

/// `JSON.stringify(Object.fromEntries(entries))`: an object of booleans.
pub fn group_expansion_json(entries: &[(String, bool)]) -> String {
    json_stringify(&JsonValue::Object(
        entries
            .iter()
            .map(|(key, expanded)| (key.clone(), JsonValue::Bool(*expanded)))
            .collect(),
    ))
}

/// `JSON.stringify(keys)`: an array of strings.
fn strings_json(keys: &[String]) -> String {
    json_stringify(&JsonValue::Array(
        keys.iter().cloned().map(JsonValue::Text).collect(),
    ))
}

/// `loadGroupExpansion()`'s answer: the saved choices, and — when a browser without v2
/// had old choices — what to save as v2 at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupExpansionLoad {
    pub value: Vec<(String, bool)>,
    /// The legacy collapses, to be saved as v2 so the old key can go.
    pub migrated: Option<Vec<(String, bool)>>,
}

/// `loadGroupExpansion()`: the saved group choices. A browser without v2 yet takes the
/// collapses of the old key and saves them as v2 at once, so the old key can go
/// (forget_retired_sidebar_keys, after this) and is never read again; its expansions are
/// dropped: the defaults (current and pinned projects open) come back once.
pub fn load_group_expansion(
    storage: Option<&dyn StorageLike>,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> GroupExpansionLoad {
    let Some(storage) = storage else {
        return GroupExpansionLoad::default();
    };
    if let Some(raw) = storage.get_item(GROUP_EXPANSION_STORAGE_KEY) {
        return GroupExpansionLoad {
            value: clean_group_expansion(parse(&raw).as_ref()),
            migrated: None,
        };
    }
    let legacy = match storage.get_item(LEGACY_GROUP_EXPANSION_STORAGE_KEY) {
        // No old choices either: nothing saved, nothing migrated.
        None => return GroupExpansionLoad::default(),
        // Unreadable: nothing to keep, and the key goes with the retired ones.
        Some(raw) => clean_group_expansion(parse(&raw).as_ref()),
    };
    let collapsed = collapsed_of_legacy(&legacy);
    GroupExpansionLoad {
        value: collapsed.clone(),
        migrated: Some(collapsed),
    }
}

/// The legacy collapses: a group saved as expanded is not the user's choice.
pub fn collapsed_of_legacy(legacy: &[(String, bool)]) -> Vec<(String, bool)> {
    legacy
        .iter()
        .filter(|(_, expanded)| !*expanded)
        .cloned()
        .collect()
}

/// `saveGroupExpansion()`: keeps at most 300 entries, dropping the oldest by insertion
/// order. To mark a choice as recent, delete the key before setting it again.
pub fn save_group_expansion(value: &[(String, bool)], storage: &mut dyn StorageLike) {
    let mut cleaned: Vec<(String, bool)> = Vec::new();
    for (key, expanded) in value {
        if key == "__proto__" {
            continue;
        }
        cleaned.push((key.clone(), *expanded));
    }
    let kept = if cleaned.len() > MAX_GROUP_EXPANSION_ENTRIES {
        cleaned[cleaned.len() - MAX_GROUP_EXPANSION_ENTRIES..].to_vec()
    } else {
        cleaned
    };
    storage.set_item(GROUP_EXPANSION_STORAGE_KEY, &group_expansion_json(&kept));
}

/// `loadArchiveCollapsed()`'s rule, on an already parsed value: the archive view's folded
/// projects (project keys, oldest choice first), deduped keeping the first, the newest
/// 300.
pub fn parse_archive_collapsed(value: Option<&JsonValue>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(items) = array_items(value) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = Vec::new();
    for item in items {
        let Some(key) = text_of(item) else {
            continue;
        };
        if key.is_empty() || keys.iter().any(|seen| seen == key) {
            continue;
        }
        keys.push(key.to_string());
    }
    let start = keys.len().saturating_sub(MAX_GROUP_EXPANSION_ENTRIES);
    keys[start..].to_vec()
}

/// `loadArchiveCollapsed()`: the archive view's folded projects. Its groups are open
/// unless folded here: apart from the main tree's choices, so folding a project's archive
/// never folds its live sessions.
pub fn load_archive_collapsed(
    storage: Option<&dyn StorageLike>,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> Vec<String> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match storage.get_item(ARCHIVE_COLLAPSED_STORAGE_KEY) {
        None => Vec::new(),
        Some(raw) => parse_archive_collapsed(parse(&raw).as_ref()),
    }
}

/// `saveArchiveCollapsed()`: keeps the newest 300 keys; to mark one as recent, put it
/// last.
pub fn save_archive_collapsed(keys: &[String], storage: &mut dyn StorageLike) {
    let mut unique: Vec<String> = Vec::new();
    for key in keys {
        if !unique.contains(key) {
            unique.push(key.clone());
        }
    }
    let start = unique.len().saturating_sub(MAX_GROUP_EXPANSION_ENTRIES);
    storage.set_item(
        ARCHIVE_COLLAPSED_STORAGE_KEY,
        &strings_json(&unique[start..]),
    );
}

pub fn load_sidebar_tab(storage: Option<&dyn StorageLike>) -> SidebarTab {
    let Some(storage) = storage else {
        return SidebarTab::Sessions;
    };
    match storage.get_item(SIDEBAR_TAB_STORAGE_KEY).as_deref() {
        Some("files") => SidebarTab::Files,
        _ => SidebarTab::Sessions,
    }
}

pub fn save_sidebar_tab(tab: SidebarTab, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(SIDEBAR_TAB_STORAGE_KEY, tab.as_str());
    }
}

pub fn load_pinned_collapsed(storage: Option<&dyn StorageLike>) -> bool {
    let Some(storage) = storage else {
        return false;
    };
    storage.get_item(PINNED_COLLAPSED_STORAGE_KEY).as_deref() == Some("true")
}

pub fn save_pinned_collapsed(collapsed: bool, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(PINNED_COLLAPSED_STORAGE_KEY, &collapsed.to_string());
    }
}

/// `loadListMode()`: the session list's mode: by project unless the browser saved the
/// recent list.
pub fn load_list_mode(storage: Option<&dyn StorageLike>) -> SidebarListMode {
    let Some(storage) = storage else {
        return SidebarListMode::Projects;
    };
    match storage.get_item(LIST_MODE_STORAGE_KEY).as_deref() {
        Some("recent") => SidebarListMode::Recent,
        _ => SidebarListMode::Projects,
    }
}

pub fn save_list_mode(mode: SidebarListMode, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(LIST_MODE_STORAGE_KEY, mode.as_str());
    }
}

/// `loadRecentCollapsed()`'s rule, on an already parsed value: the recent list's folded
/// date sections; open unless saved here. Unknown names are dropped.
pub fn parse_recent_collapsed(value: Option<&JsonValue>) -> Vec<RecentSection> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(items) = array_items(value) else {
        return Vec::new();
    };
    RECENT_SECTIONS
        .iter()
        .copied()
        .filter(|section| {
            items
                .iter()
                .any(|item| text_of(item) == Some(section.as_str()))
        })
        .collect()
}

pub fn load_recent_collapsed(
    storage: Option<&dyn StorageLike>,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> Vec<RecentSection> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match storage.get_item(RECENT_COLLAPSED_STORAGE_KEY) {
        None => Vec::new(),
        Some(raw) => parse_recent_collapsed(parse(&raw).as_ref()),
    }
}

pub fn save_recent_collapsed(
    sections: &[RecentSection],
    storage: Option<&mut dyn StorageLike>,
) {
    let Some(storage) = storage else {
        return;
    };
    let kept: Vec<String> = RECENT_SECTIONS
        .iter()
        .filter(|section| sections.contains(section))
        .map(|section| section.as_str().to_string())
        .collect();
    storage.set_item(RECENT_COLLAPSED_STORAGE_KEY, &strings_json(&kept));
}

/// `loadShowIgnoredFiles()`: the files tab's (or section's) ignored-files switch; off
/// unless the browser saved it on.
pub fn load_show_ignored_files(storage: Option<&dyn StorageLike>) -> bool {
    let Some(storage) = storage else {
        return false;
    };
    storage.get_item(SHOW_IGNORED_FILES_STORAGE_KEY).as_deref() == Some("true")
}

pub fn save_show_ignored_files(show: bool, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(SHOW_IGNORED_FILES_STORAGE_KEY, &show.to_string());
    }
}

/// `loadFilesCollapsed()`: the files section below the sessions folded to its header row;
/// open unless the browser saved it folded. The tabs layout ignores it.
pub fn load_files_collapsed(storage: Option<&dyn StorageLike>) -> bool {
    let Some(storage) = storage else {
        return false;
    };
    storage.get_item(FILES_COLLAPSED_STORAGE_KEY).as_deref() == Some("true")
}

pub fn save_files_collapsed(collapsed: bool, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(FILES_COLLAPSED_STORAGE_KEY, &collapsed.to_string());
    }
}

/// `loadChangesViewMode()`: flat list unless the browser saved tree mode for the Git
/// changes panel.
pub fn load_changes_view_mode(storage: Option<&dyn StorageLike>) -> ChangesViewMode {
    let Some(storage) = storage else {
        return ChangesViewMode::List;
    };
    match storage.get_item(CHANGES_VIEW_MODE_STORAGE_KEY).as_deref() {
        Some("tree") => ChangesViewMode::Tree,
        _ => ChangesViewMode::List,
    }
}

pub fn save_changes_view_mode(mode: ChangesViewMode, storage: Option<&mut dyn StorageLike>) {
    if let Some(storage) = storage {
        storage.set_item(CHANGES_VIEW_MODE_STORAGE_KEY, mode.as_str());
    }
}

/// `loadNonGitCwds()`'s rule, on an already parsed value: folders, oldest first, the
/// newest 50.
pub fn parse_non_git_cwds(value: Option<&JsonValue>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(items) = array_items(value) else {
        return Vec::new();
    };
    let mut cwds: Vec<String> = Vec::new();
    for item in items {
        let Some(cwd) = text_of(item) else {
            continue;
        };
        if cwd.is_empty() {
            continue;
        }
        cwds.push(cwd.to_string());
    }
    let start = cwds.len().saturating_sub(MAX_NON_GIT_CWDS);
    cwds[start..].to_vec()
}

/// `loadNonGitCwds()`: folders the worktree listing last found outside any git
/// repository, oldest first. The sidebar knows them before its listing answers, after a
/// reload too, so such a folder never shows the "checking" worktree box only to drop it
/// and widen the project box (the default dated folder is one).
pub fn load_non_git_cwds(
    storage: Option<&dyn StorageLike>,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> Vec<String> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match storage.get_item(NON_GIT_CWDS_STORAGE_KEY) {
        None => Vec::new(),
        Some(raw) => parse_non_git_cwds(parse(&raw).as_ref()),
    }
}

/// `rememberCwdGitStatus()`'s decision: what a listing found for `cwd` — a folder outside
/// git becomes the newest, one in git leaves the list (it may have become a repository).
/// `None` when nothing changes (nothing is written then).
pub fn next_non_git_cwds(known: &[String], cwd: &str, is_git: bool) -> Option<Vec<String>> {
    let index = known.iter().position(|other| other == cwd);
    if is_git {
        if index.is_none() {
            return None;
        }
    } else if index.is_some_and(|index| index == known.len() - 1) {
        return None;
    }
    let mut next: Vec<String> = known.iter().filter(|other| *other != cwd).cloned().collect();
    if !is_git {
        next.push(cwd.to_string());
    }
    let start = next.len().saturating_sub(MAX_NON_GIT_CWDS);
    Some(next[start..].to_vec())
}

/// `rememberCwdGitStatus()`: records what a listing found for `cwd`. Read, then written,
/// so the folders another tab saved stay; nothing is written when nothing changes.
pub fn remember_cwd_git_status(
    cwd: &str,
    is_git: bool,
    storage: Option<&mut dyn StorageLike>,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) {
    let Some(storage) = storage else {
        return;
    };
    if cwd.is_empty() {
        return;
    }
    let known = load_non_git_cwds(Some(&*storage), parse);
    let Some(next) = next_non_git_cwds(&known, cwd, is_git) else {
        return;
    };
    storage.set_item(NON_GIT_CWDS_STORAGE_KEY, &strings_json(&next));
}

/// `forgetRetiredSidebarKeys()`: drops the retired keys. Best-effort, like the rest. Runs
/// after load_group_expansion, which moves the old group choices it keeps to v2.
pub fn forget_retired_sidebar_keys(storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    for key in RETIRED_STORAGE_KEYS {
        storage.remove_item(key);
    }
}

// TODO(untranslated): `getBrowserStorage()` (browser-storage.ts) and the `try/catch`
// around each `localStorage` call — privacy mode and quota errors fall back to the
// defaults. The rules and the key names are above.

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MemoryStorage {
        items: Vec<(String, String)>,
    }

    impl MemoryStorage {
        fn with(items: &[(&str, &str)]) -> Self {
            Self {
                items: items
                    .iter()
                    .map(|(key, value)| (key.to_string(), value.to_string()))
                    .collect(),
            }
        }
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.items
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
        }

        fn set_item(&mut self, key: &str, value: &str) {
            match self.items.iter_mut().find(|(name, _)| name == key) {
                Some((_, existing)) => *existing = value.to_string(),
                None => self.items.push((key.to_string(), value.to_string())),
            }
        }

        fn remove_item(&mut self, key: &str) {
            self.items.retain(|(name, _)| name != key);
        }
    }

    /// A stand-in for `JSON.parse` on the values these keys hold.
    fn parse(raw: &str) -> Option<JsonValue> {
        let raw = raw.trim();
        if let Some(inner) = raw.strip_prefix('[') {
            let inner = inner.strip_suffix(']')?;
            if inner.trim().is_empty() {
                return Some(JsonValue::Array(Vec::new()));
            }
            let items = inner
                .split(',')
                .map(|item| {
                    let item = item.trim();
                    match item.strip_prefix('"')?.strip_suffix('"') {
                        Some(text) => Some(JsonValue::Text(text.to_string())),
                        None => None,
                    }
                })
                .collect::<Option<Vec<JsonValue>>>()?;
            return Some(JsonValue::Array(items));
        }
        let inner = raw.strip_prefix('{')?.strip_suffix('}')?;
        if inner.trim().is_empty() {
            return Some(JsonValue::Object(Vec::new()));
        }
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        for pair in inner.split(',') {
            let (key, value) = pair.split_once(':')?;
            let key = key.trim().trim_matches('"').to_string();
            let value = value.trim();
            let value = match value {
                "true" => JsonValue::Bool(true),
                "false" => JsonValue::Bool(false),
                other => JsonValue::Text(other.trim_matches('"').to_string()),
            };
            entries.push((key, value));
        }
        Some(JsonValue::Object(entries))
    }

    #[test]
    fn every_tab_and_mode_reads_its_own_key() {
        let storage = MemoryStorage::with(&[
            (SIDEBAR_TAB_STORAGE_KEY, "files"),
            (LIST_MODE_STORAGE_KEY, "recent"),
            (CHANGES_VIEW_MODE_STORAGE_KEY, "tree"),
            (PINNED_COLLAPSED_STORAGE_KEY, "true"),
            (FILES_COLLAPSED_STORAGE_KEY, "true"),
            (SHOW_IGNORED_FILES_STORAGE_KEY, "true"),
        ]);
        assert_eq!(load_sidebar_tab(Some(&storage)), SidebarTab::Files);
        assert_eq!(load_list_mode(Some(&storage)), SidebarListMode::Recent);
        assert_eq!(
            load_changes_view_mode(Some(&storage)),
            ChangesViewMode::Tree
        );
        assert!(load_pinned_collapsed(Some(&storage)));
        assert!(load_files_collapsed(Some(&storage)));
        assert!(load_show_ignored_files(Some(&storage)));
        // Without storage everything falls back to its default.
        assert_eq!(load_sidebar_tab(None), SidebarTab::Sessions);
        assert_eq!(load_list_mode(None), SidebarListMode::Projects);
        assert_eq!(load_changes_view_mode(None), ChangesViewMode::List);
        assert!(!load_pinned_collapsed(None));
        assert!(!load_files_collapsed(None));
        assert!(!load_show_ignored_files(None));
        // An unknown value is the default too.
        let odd = MemoryStorage::with(&[(SIDEBAR_TAB_STORAGE_KEY, "nope")]);
        assert_eq!(load_sidebar_tab(Some(&odd)), SidebarTab::Sessions);
    }

    #[test]
    fn a_saved_value_is_written_back_as_json() {
        let mut storage = MemoryStorage::default();
        save_sidebar_tab(SidebarTab::Files, Some(&mut storage));
        save_list_mode(SidebarListMode::Recent, Some(&mut storage));
        save_changes_view_mode(ChangesViewMode::Tree, Some(&mut storage));
        save_pinned_collapsed(true, Some(&mut storage));
        save_files_collapsed(false, Some(&mut storage));
        save_show_ignored_files(true, Some(&mut storage));
        assert_eq!(storage.get_item(SIDEBAR_TAB_STORAGE_KEY).as_deref(), Some("files"));
        assert_eq!(storage.get_item(LIST_MODE_STORAGE_KEY).as_deref(), Some("recent"));
        assert_eq!(
            storage.get_item(CHANGES_VIEW_MODE_STORAGE_KEY).as_deref(),
            Some("tree")
        );
        assert_eq!(storage.get_item(PINNED_COLLAPSED_STORAGE_KEY).as_deref(), Some("true"));
        assert_eq!(storage.get_item(FILES_COLLAPSED_STORAGE_KEY).as_deref(), Some("false"));
        assert_eq!(
            storage.get_item(SHOW_IGNORED_FILES_STORAGE_KEY).as_deref(),
            Some("true")
        );
        // No storage is no write, and no panic.
        save_sidebar_tab(SidebarTab::Files, None);
    }

    #[test]
    fn only_boolean_group_choices_survive() {
        let cleaned = clean_group_expansion(Some(&JsonValue::Object(vec![
            ("/repo".to_string(), JsonValue::Bool(true)),
            ("__proto__".to_string(), JsonValue::Bool(true)),
            ("/other".to_string(), JsonValue::Text("yes".to_string())),
            ("/third".to_string(), JsonValue::Bool(false)),
        ])));
        assert_eq!(
            cleaned,
            vec![
                ("/repo".to_string(), true),
                ("/third".to_string(), false)
            ]
        );
        assert!(clean_group_expansion(None).is_empty());
        assert!(clean_group_expansion(Some(&JsonValue::Array(vec![]))).is_empty());
        assert!(clean_group_expansion(Some(&JsonValue::Null)).is_empty());
        assert_eq!(
            group_expansion_json(&[("/repo".to_string(), true)]),
            "{\"/repo\":true}"
        );
    }

    #[test]
    fn the_legacy_choices_move_their_collapses_to_v2() {
        let storage = MemoryStorage::with(&[(
            LEGACY_GROUP_EXPANSION_STORAGE_KEY,
            "{\"/a\":false,\"/b\":true}",
        )]);
        let load = load_group_expansion(Some(&storage), &parse);
        assert_eq!(load.value, vec![("/a".to_string(), false)]);
        assert_eq!(load.migrated, Some(vec![("/a".to_string(), false)]));
        // With v2 there, the old key is not read at all.
        let with_v2 = MemoryStorage::with(&[
            (GROUP_EXPANSION_STORAGE_KEY, "{\"/c\":true}"),
            (LEGACY_GROUP_EXPANSION_STORAGE_KEY, "{\"/a\":false}"),
        ]);
        let load = load_group_expansion(Some(&with_v2), &parse);
        assert_eq!(load.value, vec![("/c".to_string(), true)]);
        assert_eq!(load.migrated, None);
        // No storage, no legacy key: nothing.
        assert_eq!(load_group_expansion(None, &parse), GroupExpansionLoad::default());
        let empty = MemoryStorage::default();
        assert_eq!(
            load_group_expansion(Some(&empty), &parse),
            GroupExpansionLoad::default()
        );
        // An unreadable old value is dropped, and v2 gets an empty object.
        let broken = MemoryStorage::with(&[(LEGACY_GROUP_EXPANSION_STORAGE_KEY, "nonsense")]);
        let load = load_group_expansion(Some(&broken), &parse);
        assert!(load.value.is_empty());
        assert_eq!(load.migrated, Some(Vec::new()));
    }

    #[test]
    fn a_group_save_keeps_the_newest_three_hundred() {
        let mut storage = MemoryStorage::default();
        let value: Vec<(String, bool)> = (0..MAX_GROUP_EXPANSION_ENTRIES + 2)
            .map(|index| (format!("/p{}", index), index % 2 == 0))
            .collect();
        save_group_expansion(&value, &mut storage);
        let saved = parse(&storage.get_item(GROUP_EXPANSION_STORAGE_KEY).unwrap()).unwrap();
        let entries = object_entries(&saved).unwrap();
        assert_eq!(entries.len(), MAX_GROUP_EXPANSION_ENTRIES);
        assert_eq!(entries[0].0, "/p2");
        assert_eq!(entries[MAX_GROUP_EXPANSION_ENTRIES - 1].0, "/p301");
    }

    #[test]
    fn the_archive_folds_are_deduped_and_capped() {
        let parsed = parse_archive_collapsed(Some(&JsonValue::Array(vec![
            JsonValue::Text("/a".to_string()),
            JsonValue::Text("".to_string()),
            JsonValue::Text("/a".to_string()),
            JsonValue::Number(1.0),
            JsonValue::Text("/b".to_string()),
        ])));
        assert_eq!(parsed, vec!["/a".to_string(), "/b".to_string()]);
        assert!(parse_archive_collapsed(Some(&JsonValue::Object(vec![]))).is_empty());
        assert!(parse_archive_collapsed(None).is_empty());

        let mut storage = MemoryStorage::default();
        save_archive_collapsed(
            &["/a".to_string(), "/b".to_string(), "/a".to_string()],
            &mut storage,
        );
        assert_eq!(
            storage.get_item(ARCHIVE_COLLAPSED_STORAGE_KEY).as_deref(),
            Some("[\"/a\",\"/b\"]")
        );
        let load = MemoryStorage::with(&[(
            ARCHIVE_COLLAPSED_STORAGE_KEY,
            "[\"/x\",\"/x\",\"/y\"]",
        )]);
        assert_eq!(
            load_archive_collapsed(Some(&load), &parse),
            vec!["/x".to_string(), "/y".to_string()]
        );
        let none = MemoryStorage::default();
        assert!(load_archive_collapsed(Some(&none), &parse).is_empty());
    }

    #[test]
    fn the_recent_folds_keep_the_known_sections_in_order() {
        assert_eq!(
            parse_recent_collapsed(Some(&JsonValue::Array(vec![
                JsonValue::Text("week".to_string()),
                JsonValue::Text("today".to_string()),
                JsonValue::Text("nope".to_string()),
            ]))),
            vec![RecentSection::Today, RecentSection::Week]
        );
        assert!(parse_recent_collapsed(None).is_empty());
        assert!(parse_recent_collapsed(Some(&JsonValue::Text("today".to_string()))).is_empty());

        let mut storage = MemoryStorage::default();
        save_recent_collapsed(
            &[RecentSection::Earlier, RecentSection::Today],
            Some(&mut storage),
        );
        assert_eq!(
            storage.get_item(RECENT_COLLAPSED_STORAGE_KEY).as_deref(),
            Some("[\"today\",\"earlier\"]")
        );
        save_recent_collapsed(&[RecentSection::Today], None);
    }

    #[test]
    fn a_folder_outside_git_becomes_the_newest() {
        let known = vec!["/a".to_string(), "/b".to_string()];
        // Already the newest outside git: nothing to write.
        assert_eq!(next_non_git_cwds(&known, "/b", false), None);
        // A folder in git that is not listed: nothing to write.
        assert_eq!(next_non_git_cwds(&known, "/c", true), None);
        // A new folder outside git goes last.
        assert_eq!(
            next_non_git_cwds(&known, "/c", false),
            Some(vec!["/a".to_string(), "/b".to_string(), "/c".to_string()])
        );
        // A listed folder that is in git leaves.
        assert_eq!(
            next_non_git_cwds(&known, "/a", true),
            Some(vec!["/b".to_string()])
        );
        // A listed folder outside git that is not the newest moves to the end.
        assert_eq!(
            next_non_git_cwds(&known, "/a", false),
            Some(vec!["/b".to_string(), "/a".to_string()])
        );
        assert!(next_non_git_cwds(&[], "/a", true).is_none());
    }

    #[test]
    fn remembering_a_folder_reads_then_writes() {
        let mut storage = MemoryStorage::with(&[(NON_GIT_CWDS_STORAGE_KEY, "[\"/a\"]")]);
        remember_cwd_git_status("/b", false, Some(&mut storage), &parse);
        assert_eq!(
            storage.get_item(NON_GIT_CWDS_STORAGE_KEY).as_deref(),
            Some("[\"/a\",\"/b\"]")
        );
        // Nothing changes: no write (the value keeps its bytes).
        remember_cwd_git_status("/b", false, Some(&mut storage), &parse);
        assert_eq!(
            storage.get_item(NON_GIT_CWDS_STORAGE_KEY).as_deref(),
            Some("[\"/a\",\"/b\"]")
        );
        // A folder that became a repository leaves.
        remember_cwd_git_status("/a", true, Some(&mut storage), &parse);
        assert_eq!(
            storage.get_item(NON_GIT_CWDS_STORAGE_KEY).as_deref(),
            Some("[\"/b\"]")
        );
        // No storage, or no folder: nothing.
        remember_cwd_git_status("/c", false, None, &parse);
        remember_cwd_git_status("", false, Some(&mut storage), &parse);
        assert_eq!(
            storage.get_item(NON_GIT_CWDS_STORAGE_KEY).as_deref(),
            Some("[\"/b\"]")
        );
        let parsed = parse_non_git_cwds(parse("[\"/x\",\"\",\"/y\"]").as_ref());
        assert_eq!(parsed, vec!["/x".to_string(), "/y".to_string()]);
        assert!(parse_non_git_cwds(None).is_empty());
    }

    #[test]
    fn the_retired_keys_are_dropped() {
        let mut storage = MemoryStorage::with(&[
            ("pi-web:file-explorer:open", "true"),
            (LEGACY_GROUP_EXPANSION_STORAGE_KEY, "{}"),
            (SIDEBAR_TAB_STORAGE_KEY, "files"),
        ]);
        forget_retired_sidebar_keys(Some(&mut storage));
        assert!(storage.get_item("pi-web:file-explorer:open").is_none());
        assert!(storage.get_item(LEGACY_GROUP_EXPANSION_STORAGE_KEY).is_none());
        assert!(storage.get_item("pi-web:sidebar-session-pane-height").is_none());
        // The current keys stay.
        assert_eq!(storage.get_item(SIDEBAR_TAB_STORAGE_KEY).as_deref(), Some("files"));
        forget_retired_sidebar_keys(None);
    }
}
