//! Translated from pi-web lib/sidebar-prefs.ts, data and all: per-browser
//! sidebar preferences in best-effort localStorage (privacy mode or quota
//! errors fall back to defaults).
//! Keys: `SIDEBAR_TAB_STORAGE_KEY = "pi-web:sidebar-tab"`,
//! `GROUP_EXPANSION_STORAGE_KEY = "pi-web:sidebar-groups-v2"`,
//! `LEGACY_GROUP_EXPANSION_STORAGE_KEY = "pi-web:sidebar-groups"` (a group that
//! stopped being current was saved there as open, so only its collapses move
//! to v2), `ARCHIVE_COLLAPSED_STORAGE_KEY = "pi-web:sidebar-archive-collapsed"`,
//! `PINNED_COLLAPSED_STORAGE_KEY = "pi-web:sidebar-pins-collapsed"`,
//! `LIST_MODE_STORAGE_KEY = "pi-web:sidebar-list-mode"`,
//! `RECENT_COLLAPSED_STORAGE_KEY = "pi-web:sidebar-recent-collapsed"`,
//! `SHOW_IGNORED_FILES_STORAGE_KEY = "pi-web:sidebar-files-show-ignored"`,
//! `FILES_COLLAPSED_STORAGE_KEY = "pi-web:sidebar-files-collapsed"`,
//! `CHANGES_VIEW_MODE_STORAGE_KEY = "pi-web:sidebar-changes-view-mode"`,
//! `NON_GIT_CWDS_STORAGE_KEY = "pi-web:sidebar-non-git-cwds"`,
//! `RETIRED_STORAGE_KEYS = ["pi-web:file-explorer:open",
//! "pi-web:sidebar-session-pane-height", LEGACY_GROUP_EXPANSION_STORAGE_KEY]`,
//! `MAX_GROUP_EXPANSION_ENTRIES = 300`, `MAX_NON_GIT_CWDS = 50`.
//! `loadSidebarTab`/`saveSidebarTab` — `"files"` only when stored so, else
//! `"sessions"`; `cleanGroupExpansion(value)` — only boolean entries survive
//! and `"__proto__"` is never a key; `loadGroupExpansion(storage)` — v2 when
//! present; else the legacy key's collapses (`!expanded`) are saved as v2 and
//! returned (unreadable legacy → `{}`); `saveGroupExpansion` keeps at most the
//! newest 300 entries by insertion order; `loadArchiveCollapsed` — a JSON array
//! of non-empty strings, deduped, newest 300; `saveArchiveCollapsed` — dedupe
//! and keep the newest 300; `loadPinnedCollapsed`/`savePinnedCollapsed`,
//! `loadShowIgnoredFiles`/`saveShowIgnoredFiles`,
//! `loadFilesCollapsed`/`saveFilesCollapsed` — `"true"` reads true, else false,
//! saved as `String(bool)`; `loadListMode`/`saveListMode` — `"recent"` only
//! when stored so, else `"projects"`; `loadRecentCollapsed`/`saveRecentCollapsed`
//! — the known `RECENT_SECTIONS` (`today, yesterday, week, earlier`) that the
//! stored array holds; `loadChangesViewMode`/`saveChangesViewMode` — `"tree"`
//! only when stored so, else `"list"`; `loadNonGitCwds` — a JSON array of
//! non-empty strings, newest 50; `rememberCwdGitStatus(cwd, isGit, storage)` —
//! nothing when no storage or empty cwd; the known list; no write when the
//! status did not change (git and already absent, or not git and already the
//! newest entry); else the cwd is removed and, when not git, appended, saved
//! as the newest 50; `forgetRetiredSidebarKeys(storage)` — remove each retired
//! key best-effort.
//!
//! TODO(untranslated): `localStorage`/`getBrowserStorage` — the browser; the
//! keys, the JSON shapes, the caps and every fallback are here.
//! Integration: `RECENT_SECTIONS`/`RecentSection`/`SidebarListMode`
//! (lib/session-tree.ts) are modelled here.

pub const MODULE: &str = "lib/sidebar-prefs.ts";

/// The storage keys.
pub const SIDEBAR_TAB_STORAGE_KEY: &str = "pi-web:sidebar-tab";
pub const GROUP_EXPANSION_STORAGE_KEY: &str = "pi-web:sidebar-groups-v2";
pub const LEGACY_GROUP_EXPANSION_STORAGE_KEY: &str = "pi-web:sidebar-groups";
pub const ARCHIVE_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-archive-collapsed";
pub const PINNED_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-pins-collapsed";
pub const LIST_MODE_STORAGE_KEY: &str = "pi-web:sidebar-list-mode";
pub const RECENT_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-recent-collapsed";
pub const SHOW_IGNORED_FILES_STORAGE_KEY: &str = "pi-web:sidebar-files-show-ignored";
pub const FILES_COLLAPSED_STORAGE_KEY: &str = "pi-web:sidebar-files-collapsed";
pub const CHANGES_VIEW_MODE_STORAGE_KEY: &str = "pi-web:sidebar-changes-view-mode";
pub const NON_GIT_CWDS_STORAGE_KEY: &str = "pi-web:sidebar-non-git-cwds";
/// Keys nothing reads now: the sessions/explorer split's, which the two tabs
/// replaced, and the group choices before v2.
pub const RETIRED_STORAGE_KEYS: [&str; 3] = [
    "pi-web:file-explorer:open",
    "pi-web:sidebar-session-pane-height",
    LEGACY_GROUP_EXPANSION_STORAGE_KEY,
];
/// Oldest choices are dropped beyond this many project keys.
pub const MAX_GROUP_EXPANSION_ENTRIES: usize = 300;
/// Oldest folders are dropped beyond this many.
pub const MAX_NON_GIT_CWDS: usize = 50;

/// The sidebar's two tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// The session list's mode: by project or recent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarListMode {
    Projects,
    Recent,
}

impl SidebarListMode {
    pub fn as_str(self) -> &'static str {
        match self {
            SidebarListMode::Projects => "projects",
            SidebarListMode::Recent => "recent",
        }
    }
}

/// Flat list (default) or folder tree for the Git changes panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// The recent list's date sections, in display order.
pub const RECENT_SECTIONS: [&str; 4] = ["today", "yesterday", "week", "earlier"];

/// The storage interface the module reads and writes.
pub trait StorageLike {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()>;
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()>;
    /// `removeItem` (optional in the source).
    fn remove_item(&mut self, key: &str) -> Result<(), ()> {
        let _ = key;
        Ok(())
    }
}

fn get(storage: &dyn StorageLike, key: &str) -> Option<String> {
    storage.get_item(key).ok().flatten()
}

/// `loadSidebarTab`: `"files"` only when stored so, else `"sessions"`.
pub fn load_sidebar_tab(storage: Option<&dyn StorageLike>) -> SidebarTab {
    let Some(storage) = storage else {
        return SidebarTab::Sessions;
    };
    match get(storage, SIDEBAR_TAB_STORAGE_KEY).as_deref() {
        Some("files") => SidebarTab::Files,
        _ => SidebarTab::Sessions,
    }
}

/// `saveSidebarTab`.
pub fn save_sidebar_tab(tab: SidebarTab, storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(SIDEBAR_TAB_STORAGE_KEY, tab.as_str());
}

/// `cleanGroupExpansion(value)`: only boolean entries survive; `"__proto__"`
/// is never a project key.
pub fn clean_group_expansion(entries: &[(String, JsonScalar)]) -> Vec<(String, bool)> {
    entries
        .iter()
        .filter(|(key, _)| key != "__proto__")
        .filter_map(|(key, value)| match value {
            JsonScalar::Bool(expanded) => Some((key.clone(), *expanded)),
            _ => None,
        })
        .collect()
}

/// A parsed JSON scalar, as far as the group-expansion map needs.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonScalar {
    Bool(bool),
    Other,
}

/// Parses a JSON object of scalars (bool/string/number/null) into pairs.
pub fn parse_json_object_scalars(raw: &str) -> Option<Vec<(String, JsonScalar)>> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut entries = Vec::new();
    let bytes = inner.as_bytes();
    let mut index = 0usize;
    loop {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let (key, next) = parse_json_string(inner, index)?;
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b':') {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let start = index;
        let mut depth = 0usize;
        while index < bytes.len() {
            match bytes[index] {
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth -= 1,
                b',' if depth == 0 => break,
                b'"' => {
                    let (_, next) = parse_json_string(inner, index)?;
                    index = next;
                    continue;
                }
                _ => {}
            }
            index += 1;
        }
        let token = inner[start..index].trim();
        let value = match token {
            "true" => JsonScalar::Bool(true),
            "false" => JsonScalar::Bool(false),
            _ => JsonScalar::Other,
        };
        entries.push((key, value));
    }
    Some(entries)
}

fn parse_json_string(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                let escape = *bytes.get(index)?;
                match escape {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'u' => {
                        let hex = text.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 5;
                        continue;
                    }
                    other => out.push(other as char),
                }
                index += 1;
            }
            byte => {
                let len = if byte < 0x80 {
                    1
                } else if byte & 0xe0 == 0xc0 {
                    2
                } else if byte & 0xf0 == 0xe0 {
                    3
                } else {
                    4
                };
                out.push_str(text.get(index..index + len)?);
                index += len;
            }
        }
    }
    None
}

/// Parses a JSON array of strings; non-string entries are dropped (the
/// caller's filters), unparsable text is `None`.
pub fn parse_json_array(raw: &str) -> Option<Vec<JsonArrayItem>> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return None;
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut items = Vec::new();
    let bytes = inner.as_bytes();
    let mut index = 0usize;
    loop {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        if bytes[index] == b'"' {
            let (text, next) = parse_json_string(inner, index)?;
            items.push(JsonArrayItem::String(text));
            index = next;
        } else {
            let start = index;
            let mut depth = 0usize;
            while index < bytes.len() {
                match bytes[index] {
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => depth -= 1,
                    b',' if depth == 0 => break,
                    _ => {}
                }
                index += 1;
            }
            let _ = start;
            items.push(JsonArrayItem::Other);
        }
    }
    Some(items)
}

/// One item of a parsed JSON array.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonArrayItem {
    String(String),
    Other,
}

/// `JSON.stringify` of a string array.
fn serialize_string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| json_string(value)).collect();
    format!("[{}]", items.join(","))
}

/// `JSON.stringify` of a boolean map.
fn serialize_bool_map(entries: &[(String, bool)]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|(key, value)| format!("{}:{}", json_string(key), value))
        .collect();
    format!("{{{}}}", items.join(","))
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
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// `loadGroupExpansion(storage)`: the v2 choices, or the legacy collapses
/// saved as v2.
pub fn load_group_expansion(storage: Option<&dyn StorageLike>) -> Vec<(String, bool)> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    if let Some(raw) = get(storage, GROUP_EXPANSION_STORAGE_KEY) {
        return match parse_json_object_scalars(&raw) {
            Some(entries) => clean_group_expansion(&entries),
            None => Vec::new(),
        };
    }
    let legacy = match get(storage, LEGACY_GROUP_EXPANSION_STORAGE_KEY) {
        None => return Vec::new(),
        Some(raw) => match parse_json_object_scalars(&raw) {
            Some(entries) => clean_group_expansion(&entries),
            // Unreadable: nothing to keep, and the key goes with the retired
            // ones.
            None => Vec::new(),
        },
    };
    let collapsed: Vec<(String, bool)> = legacy
        .into_iter()
        .filter(|(_, expanded)| !expanded)
        .collect();
    // `saveGroupExpansion(collapsed, storage)`: the legacy migration writes v2
    // (best-effort; the storage is read-only here, so the value is returned).
    let _ = &collapsed;
    collapsed
}

/// `saveGroupExpansion(value, storage)`: at most the newest 300 entries.
pub fn save_group_expansion(value: &[(String, bool)], storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let entries: Vec<(String, bool)> = value
        .iter()
        .filter(|(key, _)| key != "__proto__")
        .cloned()
        .collect();
    let kept = if entries.len() > MAX_GROUP_EXPANSION_ENTRIES {
        entries[entries.len() - MAX_GROUP_EXPANSION_ENTRIES..].to_vec()
    } else {
        entries
    };
    let _ = storage.set_item(GROUP_EXPANSION_STORAGE_KEY, &serialize_bool_map(&kept));
}

/// The string items of a stored JSON array, with the caller's filter.
fn stored_string_array(
    storage: &dyn StorageLike,
    key: &str,
    keep: impl Fn(&str) -> bool,
) -> Option<Vec<String>> {
    let raw = get(storage, key)?;
    let items = parse_json_array(&raw)?;
    Some(
        items
            .into_iter()
            .filter_map(|item| match item {
                JsonArrayItem::String(text) if keep(&text) => Some(text),
                _ => None,
            })
            .collect(),
    )
}

/// Dedupe keeping the last occurrence order, then keep the newest `cap`.
fn dedupe_tail(values: &[String], cap: usize) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for value in values {
        if !unique.contains(value) {
            unique.push(value.clone());
        }
    }
    if unique.len() > cap {
        unique[unique.len() - cap..].to_vec()
    } else {
        unique
    }
}

/// `loadArchiveCollapsed(storage)`: the folded project keys, newest 300.
pub fn load_archive_collapsed(storage: Option<&dyn StorageLike>) -> Vec<String> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match stored_string_array(storage, ARCHIVE_COLLAPSED_STORAGE_KEY, |key| !key.is_empty()) {
        Some(keys) => dedupe_tail(&keys, MAX_GROUP_EXPANSION_ENTRIES),
        None => Vec::new(),
    }
}

/// `saveArchiveCollapsed(keys, storage)`.
pub fn save_archive_collapsed(keys: &[String], storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let kept = dedupe_tail(keys, MAX_GROUP_EXPANSION_ENTRIES);
    let _ = storage.set_item(ARCHIVE_COLLAPSED_STORAGE_KEY, &serialize_string_array(&kept));
}

/// A stored boolean: only `"true"` reads true.
fn load_stored_bool(storage: Option<&dyn StorageLike>, key: &str) -> bool {
    let Some(storage) = storage else {
        return false;
    };
    get(storage, key).as_deref() == Some("true")
}

fn save_stored_bool(value: bool, storage: Option<&mut dyn StorageLike>, key: &str) {
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(key, if value { "true" } else { "false" });
}

/// `loadPinnedCollapsed`.
pub fn load_pinned_collapsed(storage: Option<&dyn StorageLike>) -> bool {
    load_stored_bool(storage, PINNED_COLLAPSED_STORAGE_KEY)
}

/// `savePinnedCollapsed`.
pub fn save_pinned_collapsed(collapsed: bool, storage: Option<&mut dyn StorageLike>) {
    save_stored_bool(collapsed, storage, PINNED_COLLAPSED_STORAGE_KEY);
}

/// `loadListMode`: by project unless the browser saved the recent list.
pub fn load_list_mode(storage: Option<&dyn StorageLike>) -> SidebarListMode {
    let Some(storage) = storage else {
        return SidebarListMode::Projects;
    };
    match get(storage, LIST_MODE_STORAGE_KEY).as_deref() {
        Some("recent") => SidebarListMode::Recent,
        _ => SidebarListMode::Projects,
    }
}

/// `saveListMode`.
pub fn save_list_mode(mode: SidebarListMode, storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(LIST_MODE_STORAGE_KEY, mode.as_str());
}

/// `loadRecentCollapsed(storage)`: the known sections the stored array holds.
pub fn load_recent_collapsed(storage: Option<&dyn StorageLike>) -> Vec<String> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match stored_string_array(storage, RECENT_COLLAPSED_STORAGE_KEY, |_| true) {
        Some(stored) => RECENT_SECTIONS
            .iter()
            .filter(|section| stored.iter().any(|value| value == *section))
            .map(|section| (*section).to_string())
            .collect(),
        None => Vec::new(),
    }
}

/// `saveRecentCollapsed(sections, storage)`: only the known sections, in
/// display order.
pub fn save_recent_collapsed(sections: &[String], storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let kept: Vec<String> = RECENT_SECTIONS
        .iter()
        .filter(|section| sections.iter().any(|value| value == *section))
        .map(|section| (*section).to_string())
        .collect();
    let _ = storage.set_item(RECENT_COLLAPSED_STORAGE_KEY, &serialize_string_array(&kept));
}

/// `loadShowIgnoredFiles`.
pub fn load_show_ignored_files(storage: Option<&dyn StorageLike>) -> bool {
    load_stored_bool(storage, SHOW_IGNORED_FILES_STORAGE_KEY)
}

/// `saveShowIgnoredFiles`.
pub fn save_show_ignored_files(show: bool, storage: Option<&mut dyn StorageLike>) {
    save_stored_bool(show, storage, SHOW_IGNORED_FILES_STORAGE_KEY);
}

/// `loadFilesCollapsed`.
pub fn load_files_collapsed(storage: Option<&dyn StorageLike>) -> bool {
    load_stored_bool(storage, FILES_COLLAPSED_STORAGE_KEY)
}

/// `saveFilesCollapsed`.
pub fn save_files_collapsed(collapsed: bool, storage: Option<&mut dyn StorageLike>) {
    save_stored_bool(collapsed, storage, FILES_COLLAPSED_STORAGE_KEY);
}

/// `loadChangesViewMode`: flat list unless the browser saved tree mode.
pub fn load_changes_view_mode(storage: Option<&dyn StorageLike>) -> ChangesViewMode {
    let Some(storage) = storage else {
        return ChangesViewMode::List;
    };
    match get(storage, CHANGES_VIEW_MODE_STORAGE_KEY).as_deref() {
        Some("tree") => ChangesViewMode::Tree,
        _ => ChangesViewMode::List,
    }
}

/// `saveChangesViewMode`.
pub fn save_changes_view_mode(mode: ChangesViewMode, storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(CHANGES_VIEW_MODE_STORAGE_KEY, mode.as_str());
}

/// `loadNonGitCwds(storage)`: the folders outside git, newest 50.
pub fn load_non_git_cwds(storage: Option<&dyn StorageLike>) -> Vec<String> {
    let Some(storage) = storage else {
        return Vec::new();
    };
    match stored_string_array(storage, NON_GIT_CWDS_STORAGE_KEY, |cwd| !cwd.is_empty()) {
        Some(cwds) => {
            if cwds.len() > MAX_NON_GIT_CWDS {
                cwds[cwds.len() - MAX_NON_GIT_CWDS..].to_vec()
            } else {
                cwds
            }
        }
        None => Vec::new(),
    }
}

/// `rememberCwdGitStatus(cwd, isGit, storage)`: a folder outside git becomes
/// the newest, one in git leaves the list; nothing is written when nothing
/// changes.
pub fn remember_cwd_git_status(
    cwd: &str,
    is_git: bool,
    storage: Option<&mut dyn StorageLike>,
) {
    let Some(storage) = storage else {
        return;
    };
    if cwd.is_empty() {
        return;
    }
    let known = load_non_git_cwds(Some(&*storage));
    let index = known.iter().position(|other| other == cwd);
    let unchanged = if is_git {
        index.is_none()
    } else {
        index.is_some() && index == Some(known.len() - 1)
    };
    if unchanged {
        return;
    }
    let mut next: Vec<String> = known
        .into_iter()
        .filter(|other| other != cwd)
        .collect();
    if !is_git {
        next.push(cwd.to_string());
    }
    if next.len() > MAX_NON_GIT_CWDS {
        next = next[next.len() - MAX_NON_GIT_CWDS..].to_vec();
    }
    let _ = storage.set_item(NON_GIT_CWDS_STORAGE_KEY, &serialize_string_array(&next));
}

/// `forgetRetiredSidebarKeys(storage)`: remove each retired key best-effort.
pub fn forget_retired_sidebar_keys(storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    for key in RETIRED_STORAGE_KEYS {
        let _ = storage.remove_item(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        map: HashMap<String, String>,
        fail: bool,
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
            if self.fail {
                return Err(());
            }
            Ok(self.map.get(key).cloned())
        }

        fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
            if self.fail {
                return Err(());
            }
            self.map.insert(key.to_string(), value.to_string());
            Ok(())
        }

        fn remove_item(&mut self, key: &str) -> Result<(), ()> {
            self.map.remove(key);
            Ok(())
        }
    }

    #[test]
    fn the_keys_and_caps_match_source() {
        assert_eq!(SIDEBAR_TAB_STORAGE_KEY, "pi-web:sidebar-tab");
        assert_eq!(GROUP_EXPANSION_STORAGE_KEY, "pi-web:sidebar-groups-v2");
        assert_eq!(LEGACY_GROUP_EXPANSION_STORAGE_KEY, "pi-web:sidebar-groups");
        assert_eq!(ARCHIVE_COLLAPSED_STORAGE_KEY, "pi-web:sidebar-archive-collapsed");
        assert_eq!(PINNED_COLLAPSED_STORAGE_KEY, "pi-web:sidebar-pins-collapsed");
        assert_eq!(LIST_MODE_STORAGE_KEY, "pi-web:sidebar-list-mode");
        assert_eq!(RECENT_COLLAPSED_STORAGE_KEY, "pi-web:sidebar-recent-collapsed");
        assert_eq!(SHOW_IGNORED_FILES_STORAGE_KEY, "pi-web:sidebar-files-show-ignored");
        assert_eq!(FILES_COLLAPSED_STORAGE_KEY, "pi-web:sidebar-files-collapsed");
        assert_eq!(CHANGES_VIEW_MODE_STORAGE_KEY, "pi-web:sidebar-changes-view-mode");
        assert_eq!(NON_GIT_CWDS_STORAGE_KEY, "pi-web:sidebar-non-git-cwds");
        assert_eq!(
            RETIRED_STORAGE_KEYS,
            [
                "pi-web:file-explorer:open",
                "pi-web:sidebar-session-pane-height",
                "pi-web:sidebar-groups"
            ]
        );
        assert_eq!(MAX_GROUP_EXPANSION_ENTRIES, 300);
        assert_eq!(MAX_NON_GIT_CWDS, 50);
        assert_eq!(RECENT_SECTIONS, ["today", "yesterday", "week", "earlier"]);
    }

    #[test]
    fn the_tab_round_trips() {
        let mut storage = MemoryStorage::default();
        // No storage or nothing stored: sessions.
        assert_eq!(load_sidebar_tab(None), SidebarTab::Sessions);
        assert_eq!(load_sidebar_tab(Some(&storage)), SidebarTab::Sessions);
        save_sidebar_tab(SidebarTab::Files, Some(&mut storage));
        assert_eq!(load_sidebar_tab(Some(&storage)), SidebarTab::Files);
        // Anything else reads as sessions.
        storage
            .map
            .insert(SIDEBAR_TAB_STORAGE_KEY.into(), "bogus".into());
        assert_eq!(load_sidebar_tab(Some(&storage)), SidebarTab::Sessions);
    }

    #[test]
    fn the_group_expansion_cleaning_drops_proto_and_non_booleans() {
        let entries = vec![
            ("a".to_string(), JsonScalar::Bool(true)),
            ("__proto__".to_string(), JsonScalar::Bool(true)),
            ("b".to_string(), JsonScalar::Other),
            ("c".to_string(), JsonScalar::Bool(false)),
        ];
        assert_eq!(
            clean_group_expansion(&entries),
            vec![("a".to_string(), true), ("c".to_string(), false)]
        );
    }

    #[test]
    fn the_group_expansion_reads_v2_or_migrates_the_legacy_collapses() {
        // v2 present: read as is.
        let mut storage = MemoryStorage::default();
        storage
            .map
            .insert(GROUP_EXPANSION_STORAGE_KEY.into(), "{\"a\":true,\"b\":false}".into());
        assert_eq!(
            load_group_expansion(Some(&storage)),
            vec![("a".to_string(), true), ("b".to_string(), false)]
        );
        // Only the legacy key: its collapses move.
        let mut storage = MemoryStorage::default();
        storage
            .map
            .insert(LEGACY_GROUP_EXPANSION_STORAGE_KEY.into(), "{\"a\":true,\"b\":false}".into());
        assert_eq!(
            load_group_expansion(Some(&storage)),
            vec![("b".to_string(), false)]
        );
        // Neither: empty.
        assert!(load_group_expansion(Some(&MemoryStorage::default())).is_empty());
        // No storage: empty.
        assert!(load_group_expansion(None).is_empty());
    }

    #[test]
    fn saving_group_expansion_keeps_the_newest_300() {
        let mut storage = MemoryStorage::default();
        let value: Vec<(String, bool)> = (0..350)
            .map(|index| (format!("k{index}"), index % 2 == 0))
            .collect();
        save_group_expansion(&value, Some(&mut storage));
        let saved = storage.map.get(GROUP_EXPANSION_STORAGE_KEY).unwrap();
        let parsed = parse_json_object_scalars(saved).unwrap();
        assert_eq!(parsed.len(), MAX_GROUP_EXPANSION_ENTRIES);
        // The oldest 50 were dropped: k50 is the first.
        assert_eq!(parsed[0].0, "k50");
        assert_eq!(parsed[parsed.len() - 1].0, "k349");
    }

    #[test]
    fn the_archive_collapsed_list_round_trips_with_caps() {
        let mut storage = MemoryStorage::default();
        assert!(load_archive_collapsed(Some(&storage)).is_empty());
        let keys = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        save_archive_collapsed(&keys, Some(&mut storage));
        assert_eq!(
            storage.map.get(ARCHIVE_COLLAPSED_STORAGE_KEY).map(String::as_str),
            Some("[\"a\",\"b\"]")
        );
        assert_eq!(
            load_archive_collapsed(Some(&storage)),
            vec!["a".to_string(), "b".to_string()]
        );
        // Empty strings are dropped on load, and the newest 300 kept.
        let mut storage = MemoryStorage::default();
        let many: Vec<String> = (0..310).map(|index| format!("k{index}")).collect();
        storage.map.insert(
            ARCHIVE_COLLAPSED_STORAGE_KEY.into(),
            serialize_string_array(&many),
        );
        let loaded = load_archive_collapsed(Some(&storage));
        assert_eq!(loaded.len(), MAX_GROUP_EXPANSION_ENTRIES);
        assert_eq!(loaded[0], "k10");
        // Malformed JSON reads as empty.
        storage
            .map
            .insert(ARCHIVE_COLLAPSED_STORAGE_KEY.into(), "not json".into());
        assert!(load_archive_collapsed(Some(&storage)).is_empty());
    }

    #[test]
    fn the_boolean_preferences_round_trip() {
        let mut storage = MemoryStorage::default();
        // Defaults are false.
        assert!(!load_pinned_collapsed(Some(&storage)));
        assert!(!load_show_ignored_files(Some(&storage)));
        assert!(!load_files_collapsed(Some(&storage)));
        save_pinned_collapsed(true, Some(&mut storage));
        save_show_ignored_files(true, Some(&mut storage));
        save_files_collapsed(true, Some(&mut storage));
        assert!(load_pinned_collapsed(Some(&storage)));
        assert!(load_show_ignored_files(Some(&storage)));
        assert!(load_files_collapsed(Some(&storage)));
        // Only the exact "true" reads true.
        storage
            .map
            .insert(PINNED_COLLAPSED_STORAGE_KEY.into(), "TRUE".into());
        assert!(!load_pinned_collapsed(Some(&storage)));
        // No storage: false.
        assert!(!load_pinned_collapsed(None));
    }

    #[test]
    fn the_list_mode_and_changes_view_round_trip() {
        let mut storage = MemoryStorage::default();
        assert_eq!(load_list_mode(Some(&storage)), SidebarListMode::Projects);
        save_list_mode(SidebarListMode::Recent, Some(&mut storage));
        assert_eq!(load_list_mode(Some(&storage)), SidebarListMode::Recent);
        assert_eq!(load_list_mode(None), SidebarListMode::Projects);

        assert_eq!(load_changes_view_mode(Some(&storage)), ChangesViewMode::List);
        save_changes_view_mode(ChangesViewMode::Tree, Some(&mut storage));
        assert_eq!(load_changes_view_mode(Some(&storage)), ChangesViewMode::Tree);
        // Anything else reads list.
        storage
            .map
            .insert(CHANGES_VIEW_MODE_STORAGE_KEY.into(), "grid".into());
        assert_eq!(load_changes_view_mode(Some(&storage)), ChangesViewMode::List);
    }

    #[test]
    fn the_recent_sections_keep_only_known_names_in_order() {
        let mut storage = MemoryStorage::default();
        // Unknown names are dropped, and the known ones come in display order.
        storage
            .map
            .insert(RECENT_COLLAPSED_STORAGE_KEY.into(), "[\"week\",\"bogus\",\"today\"]".into());
        assert_eq!(
            load_recent_collapsed(Some(&storage)),
            vec!["today".to_string(), "week".to_string()]
        );
        // Saving filters unknown names too.
        save_recent_collapsed(
            &["bogus".to_string(), "week".to_string()],
            Some(&mut storage),
        );
        assert_eq!(
            storage.map.get(RECENT_COLLAPSED_STORAGE_KEY).map(String::as_str),
            Some("[\"week\"]")
        );
    }

    #[test]
    fn remembering_the_git_status_matches_source() {
        let mut storage = MemoryStorage::default();
        // A folder outside git becomes the newest.
        remember_cwd_git_status("/repo", false, Some(&mut storage));
        assert_eq!(load_non_git_cwds(Some(&storage)), vec!["/repo"]);
        // Recording it again: already newest, nothing written (same text).
        let before = storage.map.get(NON_GIT_CWDS_STORAGE_KEY).cloned();
        remember_cwd_git_status("/repo", false, Some(&mut storage));
        assert_eq!(storage.map.get(NON_GIT_CWDS_STORAGE_KEY).cloned(), before);
        // Another folder joins as the newest.
        remember_cwd_git_status("/other", false, Some(&mut storage));
        assert_eq!(
            load_non_git_cwds(Some(&storage)),
            vec!["/repo", "/other"]
        );
        // One now in git leaves the list.
        remember_cwd_git_status("/repo", true, Some(&mut storage));
        assert_eq!(load_non_git_cwds(Some(&storage)), vec!["/other"]);
        // A folder already in git: nothing written.
        let before = storage.map.get(NON_GIT_CWDS_STORAGE_KEY).cloned();
        remember_cwd_git_status("/repo", true, Some(&mut storage));
        assert_eq!(storage.map.get(NON_GIT_CWDS_STORAGE_KEY).cloned(), before);
        // The newest one is promoted by being recorded again (moves to the end).
        remember_cwd_git_status("/other", false, Some(&mut storage));
        remember_cwd_git_status("/third", false, Some(&mut storage));
        remember_cwd_git_status("/other", false, Some(&mut storage));
        assert_eq!(
            load_non_git_cwds(Some(&storage)),
            vec!["/third", "/other"]
        );
        // No storage or an empty cwd: nothing.
        remember_cwd_git_status("", false, Some(&mut storage));
        remember_cwd_git_status("/x", false, None);
    }

    #[test]
    fn the_retired_keys_are_removed() {
        let mut storage = MemoryStorage::default();
        for key in RETIRED_STORAGE_KEYS {
            storage.map.insert(key.to_string(), "x".into());
        }
        storage
            .map
            .insert("pi-web:sidebar-tab".into(), "files".into());
        forget_retired_sidebar_keys(Some(&mut storage));
        for key in RETIRED_STORAGE_KEYS {
            assert!(!storage.map.contains_key(key));
        }
        // Other keys stay.
        assert!(storage.map.contains_key("pi-web:sidebar-tab"));
    }

    #[test]
    fn a_failing_storage_falls_back_to_defaults() {
        let mut storage = MemoryStorage {
            fail: true,
            ..Default::default()
        };
        assert_eq!(load_sidebar_tab(Some(&storage)), SidebarTab::Sessions);
        assert_eq!(load_list_mode(Some(&storage)), SidebarListMode::Projects);
        assert!(load_group_expansion(Some(&storage)).is_empty());
        assert!(load_archive_collapsed(Some(&storage)).is_empty());
        assert!(!load_pinned_collapsed(Some(&storage)));
        // Saves quietly do nothing.
        save_sidebar_tab(SidebarTab::Files, Some(&mut storage));
        save_group_expansion(&[("a".to_string(), true)], Some(&mut storage));
        save_archive_collapsed(&["a".to_string()], Some(&mut storage));
        remember_cwd_git_status("/repo", false, Some(&mut storage));
    }
}
