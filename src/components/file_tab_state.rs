//! Translated from pi-web components/file-tab-state.ts, function by function:
//! `switchFileWorkspace`, `openFileTab`, `saveParkedFileViewerState`,
//! `updateKeptFileTabIds`, `saveFileViewerState`, `movedFilePath`,
//! `retargetFileTabs`, `dropDeletedFileTabs`, `retargetFileTabId`.
//!
//! pi-web's `Tab` (components/TabBar.tsx) and `FileViewerState`
//! (lib/file-viewer-state.ts) are declared here as the data these functions
//! carry: `lib/file_viewer_state.rs` has the display-mode enum and wrap rules
//! but not the state struct yet, and `components/tab_bar.rs` is another line's
//! file. Integration should move the structs to their owners.

use crate::lib::file_viewer_state::FileViewerDisplayMode;

pub const MODULE: &str = "components/file-tab-state.ts";

/// pi-web `lib/file-links.ts` `FileLineRange`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLineRange {
    pub start: u32,
    pub end: u32,
}

/// pi-web `lib/file-viewer-state.ts` `FileViewerState`.
#[derive(Clone, Debug, PartialEq)]
pub struct FileViewerState {
    pub display_mode: FileViewerDisplayMode,
    /// Undefined means the reader never chose: the file's own kind decides.
    pub wrap_lines: Option<bool>,
    pub scroll_top: f64,
    pub scroll_left: f64,
}

impl FileViewerState {
    fn at_top(display_mode: FileViewerDisplayMode, wrap_lines: Option<bool>) -> Self {
        Self {
            display_mode,
            wrap_lines,
            scroll_top: 0.0,
            scroll_left: 0.0,
        }
    }
}

/// The tab kinds pi-web's `Tab.kind` allows; `None` is a file tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabKind {
    Terminal,
    Agent,
    Side,
    Extension,
}

/// pi-web `components/TabBar.tsx` `Tab`.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: String,
    pub label: String,
    pub file_path: String,
    pub kind: Option<TabKind>,
    pub closing: bool,
    pub source_session_id: Option<String>,
    pub initial_display_mode: Option<FileViewerDisplayMode>,
    /// PDF page requested by the link that opened this tab (`#page=N`).
    pub page: Option<u32>,
    /// Lines requested by the link (`:42`, `:10-20`); dropped once its viewer reports.
    pub lines: Option<FileLineRange>,
    pub viewer_state: Option<FileViewerState>,
    pub viewer_revision: Option<u64>,
}

impl Tab {
    /// A file tab as the source builds one: `kind` unset, not closing, no viewer.
    pub fn file(id: &str, label: &str, file_path: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            file_path: file_path.to_string(),
            kind: None,
            closing: false,
            source_session_id: None,
            initial_display_mode: None,
            page: None,
            lines: None,
            viewer_state: None,
            viewer_revision: None,
        }
    }

    fn is_file(&self) -> bool {
        self.kind.is_none()
    }

    fn revision(&self) -> u64 {
        self.viewer_revision.unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileWorkspaceState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub open: bool,
}

// A parked workspace keeps the generation its tabs were live in: the viewer
// that unmounts after the switch reports under it, so its state lands in these
// tabs even when the workspace switched to has the same file open.
#[derive(Clone, Debug, PartialEq)]
pub struct ParkedFileWorkspace {
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub open: bool,
    pub generation: u64,
}

/// `Map<string, ParkedFileWorkspace>`: parked workspaces by workspace key.
pub type ParkedFileWorkspaces = Vec<(String, ParkedFileWorkspace)>;

fn take_parked(states: &mut ParkedFileWorkspaces, key: &str) -> Option<ParkedFileWorkspace> {
    let index = states.iter().position(|(held, _)| held == key)?;
    Some(states.remove(index).1)
}

fn set_parked(states: &mut ParkedFileWorkspaces, key: &str, workspace: ParkedFileWorkspace) {
    match states.iter_mut().find(|(held, _)| held == key) {
        Some((_, held)) => *held = workspace,
        None => states.push((key.to_string(), workspace)),
    }
}

pub fn switch_file_workspace(
    states: &mut ParkedFileWorkspaces,
    current_key: Option<&str>,
    next_key: &str,
    current: &FileWorkspaceState,
    generation: u64,
) -> FileWorkspaceState {
    if current_key == Some(next_key) {
        return current.clone();
    }
    if let Some(current_key) = current_key {
        set_parked(
            states,
            current_key,
            ParkedFileWorkspace {
                tabs: current.tabs.clone(),
                active_tab_id: current.active_tab_id.clone(),
                open: current.open,
                generation,
            },
        );
    }
    let Some(parked) = take_parked(states, next_key) else {
        // A workspace never visited: no tabs, nothing active, closed.
        return FileWorkspaceState {
            tabs: Vec::new(),
            active_tab_id: None,
            open: false,
        };
    };
    // Live tabs are never parked: the map holds only the workspaces left.
    FileWorkspaceState {
        tabs: parked.tabs,
        active_tab_id: parked.active_tab_id,
        open: parked.open,
    }
}

#[derive(Clone, Debug)]
pub struct OpenFileTabInput {
    pub file_name: String,
    pub file_path: String,
    /// `modeHint?: "diff"`
    pub mode_hint: Option<FileViewerDisplayMode>,
    pub page: Option<u32>,
    pub lines: Option<FileLineRange>,
    pub source_session_id: Option<String>,
    pub tab_id: String,
}

// A link to lines shows them in the source, whatever mode the tab was in.
fn line_link_viewer_state(previous: Option<&FileViewerState>) -> FileViewerState {
    FileViewerState {
        display_mode: FileViewerDisplayMode::Source,
        // An explicit wrap choice carries over; an unmade one stays unmade.
        wrap_lines: previous.and_then(|state| state.wrap_lines),
        scroll_top: 0.0,
        scroll_left: 0.0,
    }
}

pub fn open_file_tab(tabs: &[Tab], input: &OpenFileTabInput) -> Vec<Tab> {
    let existing = tabs.iter().find(|tab| tab.id == input.tab_id);
    let Some(existing) = existing else {
        let mut opened = Tab::file(&input.tab_id, &input.file_name, &input.file_path);
        opened.source_session_id = input.source_session_id.clone();
        opened.initial_display_mode = input.mode_hint;
        opened.page = input.page;
        opened.lines = input.lines;
        opened.viewer_state = if input.lines.is_some() {
            Some(line_link_viewer_state(None))
        } else if let Some(mode) = input.mode_hint {
            Some(FileViewerState::at_top(mode, None))
        } else {
            None
        };
        opened.viewer_revision = Some(0);
        let mut next = tabs.to_vec();
        next.push(opened);
        return next;
    };

    let source_changed =
        input.source_session_id.is_some() && existing.source_session_id != input.source_session_id;
    let source_unchanged = !source_changed;
    let page_changed = existing.page != input.page;
    // Every click on a line link goes to its lines again, even the same ones.
    if source_unchanged && input.mode_hint.is_none() && !page_changed && input.lines.is_none() {
        return tabs.to_vec();
    }

    tabs.iter()
        .map(|tab| {
            if tab.id != input.tab_id {
                return tab.clone();
            }
            let mut next = tab.clone();
            let mut bump_revision = false;
            if source_changed {
                next.source_session_id = input.source_session_id.clone();
                bump_revision = true;
            }
            if page_changed {
                next.page = input.page;
                bump_revision = true;
            }
            if let Some(mode) = input.mode_hint {
                next.initial_display_mode = Some(mode);
                // An explicit wrap choice carries over; an unmade one stays
                // unmade so the file's own kind still decides in the diff view.
                next.viewer_state = Some(FileViewerState::at_top(
                    mode,
                    tab.viewer_state.as_ref().and_then(|state| state.wrap_lines),
                ));
                bump_revision = true;
            }
            if input.lines.is_some() {
                next.lines = input.lines;
                next.viewer_state = Some(line_link_viewer_state(tab.viewer_state.as_ref()));
                bump_revision = true;
            }
            if bump_revision {
                next.viewer_revision = Some(tab.revision() + 1);
            }
            next
        })
        .collect()
}

pub fn save_parked_file_viewer_state(
    states: &mut ParkedFileWorkspaces,
    generation: u64,
    tab_id: &str,
    viewer_revision: u64,
    viewer_state: &FileViewerState,
) {
    for (_, workspace) in states.iter_mut() {
        if workspace.generation != generation {
            continue;
        }
        workspace.tabs =
            save_file_viewer_state(&workspace.tabs, tab_id, viewer_revision, viewer_state);
        // `return` in the source: only the first workspace of that generation.
        return;
    }
}

pub const MAX_KEPT_FILE_TABS: usize = 3;

pub fn update_kept_file_tab_ids(
    current_ids: &[String],
    open_tabs: &[Tab],
    active_tab_id: Option<&str>,
    max_kept: usize,
) -> Vec<String> {
    let open_ids: Vec<&str> = open_tabs.iter().map(|tab| tab.id.as_str()).collect();
    let mut next: Vec<String> = Vec::new();
    if let Some(active) = active_tab_id {
        if open_ids.contains(&active) && max_kept > 0 {
            next.push(active.to_string());
        }
    }
    for id in current_ids {
        if next.len() >= max_kept {
            break;
        }
        if open_ids.contains(&id.as_str()) && !next.iter().any(|held| held == id) {
            next.push(id.clone());
        }
    }
    if next.len() == current_ids.len() && next.iter().zip(current_ids).all(|(a, b)| a == b) {
        // The same list: the caller's identity is kept, which is a copy here.
        return current_ids.to_vec();
    }
    next
}

pub fn save_file_viewer_state(
    tabs: &[Tab],
    tab_id: &str,
    viewer_revision: u64,
    viewer_state: &FileViewerState,
) -> Vec<Tab> {
    let Some(index) = tabs.iter().position(|tab| tab.id == tab_id) else {
        return tabs.to_vec();
    };
    if tabs[index].revision() != viewer_revision {
        return tabs.to_vec();
    }
    let mut next = tabs.to_vec();
    // The viewer went to the link's lines on mount; from here on its own scroll
    // is the place to come back to.
    let mut tab = next[index].clone();
    tab.viewer_state = Some(viewer_state.clone());
    tab.lines = None;
    next[index] = tab;
    next
}

/// Where `file_path` is after `from` moved to `to`: the entry itself, or
/// anything below a moved folder.
pub fn moved_file_path(file_path: &str, from: &str, to: &str) -> Option<String> {
    if file_path == from {
        return Some(to.to_string());
    }
    for separator in ['/', '\\'] {
        let prefix = if from.ends_with(separator) {
            from.to_string()
        } else {
            format!("{from}{separator}")
        };
        // `to + filePath.slice(from.length)`, not the rest after the prefix: a
        // `from` with a trailing separator keeps the source's odd join.
        if file_path.starts_with(&prefix) {
            return Some(format!("{to}{}", &file_path[from.len()..]));
        }
    }
    None
}

/// The explorer moved or renamed `from`: its open tabs follow, keeping their
/// viewer state.
pub fn retarget_file_tabs(tabs: &[Tab], from: &str, to: &str) -> Vec<Tab> {
    let mut changed = false;
    let next: Vec<Tab> = tabs
        .iter()
        .map(|tab| {
            if !tab.is_file() {
                return tab.clone();
            }
            let Some(file_path) = moved_file_path(&tab.file_path, from, to) else {
                return tab.clone();
            };
            changed = true;
            // `filePath.split(/[\\/]/).at(-1) || tab.label`
            let label = file_path
                .rsplit(['/', '\\'])
                .next()
                .filter(|name| !name.is_empty())
                .map(|name| name.to_string())
                .unwrap_or_else(|| tab.label.clone());
            let mut next = tab.clone();
            next.id = format!("file:{file_path}");
            next.file_path = file_path;
            next.label = label;
            next
        })
        .collect();
    if changed {
        next
    } else {
        tabs.to_vec()
    }
}

/// The explorer deleted `deleted`: tabs of it, or of anything below it, close.
pub fn drop_deleted_file_tabs(tabs: &[Tab], deleted: &str) -> Vec<Tab> {
    let next: Vec<Tab> = tabs
        .iter()
        .filter(|tab| {
            tab.is_file() && moved_file_path(&tab.file_path, deleted, deleted).is_none()
                || !tab.is_file()
        })
        .cloned()
        .collect();
    if next.len() == tabs.len() {
        tabs.to_vec()
    } else {
        next
    }
}

/// A tab id after `from` moved to `to`, or the id unchanged.
pub fn retarget_file_tab_id(tab_id: &str, from: &str, to: &str) -> String {
    let Some(path) = tab_id.strip_prefix("file:") else {
        return tab_id.to_string();
    };
    match moved_file_path(path, from, to) {
        Some(file_path) => format!("file:{file_path}"),
        None => tab_id.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(tabs: &[Tab]) -> Vec<&str> {
        tabs.iter().map(|tab| tab.id.as_str()).collect()
    }

    #[test]
    fn module_matches_source() {
        assert!(MODULE.contains('/'));
    }

    #[test]
    fn workspace_switch_parks_and_restores() {
        let mut states: ParkedFileWorkspaces = Vec::new();
        let a = FileWorkspaceState {
            tabs: vec![Tab::file("file:/a.rs", "a.rs", "/a.rs")],
            active_tab_id: Some("file:/a.rs".into()),
            open: true,
        };
        // Switching to a never-visited workspace parks A and gives an empty B.
        let b = switch_file_workspace(&mut states, Some("A"), "B", &a, 7);
        assert!(b.tabs.is_empty());
        assert_eq!(b.active_tab_id, None);
        assert!(!b.open);
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].1.generation, 7);
        // Back to A: parked tabs return and A is no longer parked.
        let back = switch_file_workspace(&mut states, Some("B"), "A", &b, 8);
        assert_eq!(ids(&back.tabs), vec!["file:/a.rs"]);
        assert!(back.open);
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].0, "B");
        // The same key: the state comes back unchanged, nothing parked.
        let same = switch_file_workspace(&mut states, Some("A"), "A", &back, 9);
        assert_eq!(same, back);
        assert_eq!(states.len(), 1);
    }

    fn link(lines: FileLineRange) -> OpenFileTabInput {
        OpenFileTabInput {
            file_name: "a.rs".into(),
            file_path: "/a.rs".into(),
            mode_hint: None,
            page: None,
            lines: Some(lines),
            source_session_id: None,
            tab_id: "file:/a.rs".into(),
        }
    }

    #[test]
    fn open_new_tab_keeps_hints() {
        let opened = open_file_tab(&[], &link(FileLineRange { start: 10, end: 20 }));
        assert_eq!(opened.len(), 1);
        let tab = &opened[0];
        assert_eq!(tab.label, "a.rs");
        assert_eq!(tab.viewer_revision, Some(0));
        // A line link opens in the source, at the top.
        let state = tab.viewer_state.as_ref().unwrap();
        assert_eq!(state.display_mode, FileViewerDisplayMode::Source);
        assert_eq!(state.scroll_top, 0.0);
        assert_eq!(tab.lines, Some(FileLineRange { start: 10, end: 20 }));
    }

    #[test]
    fn open_new_tab_with_mode_hint() {
        let input = OpenFileTabInput {
            mode_hint: Some(FileViewerDisplayMode::Diff),
            lines: None,
            ..link(FileLineRange { start: 1, end: 1 })
        };
        let opened = open_file_tab(&[], &input);
        assert_eq!(
            opened[0].initial_display_mode,
            Some(FileViewerDisplayMode::Diff)
        );
        assert_eq!(
            opened[0].viewer_state.as_ref().unwrap().display_mode,
            FileViewerDisplayMode::Diff
        );
    }

    #[test]
    fn open_existing_tab_without_news_returns_same_tabs() {
        let tabs = open_file_tab(&[], &link(FileLineRange { start: 1, end: 2 }));
        let plain = OpenFileTabInput {
            lines: None,
            ..link(FileLineRange { start: 1, end: 1 })
        };
        // No mode hint, same page, no lines: nothing to do.
        assert_eq!(open_file_tab(&tabs, &plain), tabs);
    }

    #[test]
    fn open_existing_tab_with_lines_bumps_revision() {
        let tabs = vec![Tab::file("file:/a.rs", "a.rs", "/a.rs")];
        let next = open_file_tab(&tabs, &link(FileLineRange { start: 4, end: 6 }));
        assert_eq!(next[0].viewer_revision, Some(1));
        assert_eq!(next[0].lines, Some(FileLineRange { start: 4, end: 6 }));
    }

    #[test]
    fn mode_hint_carries_an_explicit_wrap_choice() {
        let mut tab = Tab::file("file:/a.rs", "a.rs", "/a.rs");
        tab.viewer_state = Some(FileViewerState::at_top(
            FileViewerDisplayMode::Source,
            Some(true),
        ));
        let input = OpenFileTabInput {
            mode_hint: Some(FileViewerDisplayMode::Diff),
            lines: None,
            ..link(FileLineRange { start: 1, end: 1 })
        };
        let next = open_file_tab(&[tab], &input);
        let state = next[0].viewer_state.as_ref().unwrap();
        assert_eq!(state.display_mode, FileViewerDisplayMode::Diff);
        assert_eq!(state.wrap_lines, Some(true));
    }

    #[test]
    fn save_viewer_state_needs_the_generation() {
        let tabs = vec![Tab::file("file:/a.rs", "a.rs", "/a.rs")];
        let state = FileViewerState::at_top(FileViewerDisplayMode::Preview, None);
        // Revision 0 matches the fresh tab.
        let saved = save_file_viewer_state(&tabs, "file:/a.rs", 0, &state);
        assert_eq!(
            saved[0].viewer_state.as_ref().unwrap().display_mode,
            FileViewerDisplayMode::Preview
        );
        // A stale revision and an unknown tab are both no-ops.
        assert_eq!(save_file_viewer_state(&tabs, "file:/a.rs", 1, &state), tabs);
        assert_eq!(save_file_viewer_state(&tabs, "file:/nope", 0, &state), tabs);
    }

    #[test]
    fn saving_viewer_state_drops_the_link_lines() {
        let tabs = vec![Tab {
            lines: Some(FileLineRange { start: 1, end: 2 }),
            ..Tab::file("file:/a.rs", "a.rs", "/a.rs")
        }];
        let saved = save_file_viewer_state(
            &tabs,
            "file:/a.rs",
            0,
            &FileViewerState::at_top(FileViewerDisplayMode::Source, None),
        );
        assert_eq!(saved[0].lines, None);
    }

    #[test]
    fn parked_state_saves_only_its_generation() {
        let mut states: ParkedFileWorkspaces = vec![
            (
                "old".into(),
                ParkedFileWorkspace {
                    tabs: vec![Tab::file("file:/a.rs", "a.rs", "/a.rs")],
                    active_tab_id: None,
                    open: true,
                    generation: 1,
                },
            ),
            (
                "new".into(),
                ParkedFileWorkspace {
                    tabs: vec![Tab::file("file:/a.rs", "a.rs", "/a.rs")],
                    active_tab_id: None,
                    open: true,
                    generation: 2,
                },
            ),
        ];
        let state = FileViewerState::at_top(FileViewerDisplayMode::Diff, None);
        save_parked_file_viewer_state(&mut states, 2, "file:/a.rs", 0, &state);
        assert!(states[0].1.tabs[0].viewer_state.is_none());
        assert_eq!(
            states[1].1.tabs[0]
                .viewer_state
                .as_ref()
                .unwrap()
                .display_mode,
            FileViewerDisplayMode::Diff
        );
    }

    #[test]
    fn kept_ids_keep_the_active_tab_first() {
        let tabs = vec![
            Tab::file("file:/a.rs", "a.rs", "/a.rs"),
            Tab::file("file:/b.rs", "b.rs", "/b.rs"),
        ];
        assert_eq!(
            update_kept_file_tab_ids(
                &["file:/a.rs".into()],
                &tabs,
                Some("file:/b.rs"),
                MAX_KEPT_FILE_TABS
            ),
            vec!["file:/b.rs", "file:/a.rs"]
        );
        // A closed tab drops out; the same list comes back otherwise.
        let current = vec!["file:/a.rs".to_string()];
        assert_eq!(
            update_kept_file_tab_ids(&current, &tabs, Some("file:/a.rs"), MAX_KEPT_FILE_TABS),
            current
        );
        // maxKept 0 keeps nothing.
        assert!(update_kept_file_tab_ids(&current, &tabs, Some("file:/a.rs"), 0).is_empty());
        // Only `maxKept` entries survive.
        let many: Vec<String> = vec!["file:/a.rs".into(), "file:/b.rs".into()];
        assert_eq!(
            update_kept_file_tab_ids(&many, &tabs, None, 1),
            vec!["file:/a.rs"]
        );
    }

    #[test]
    fn moved_path_rules() {
        assert_eq!(moved_file_path("/a", "/a", "/b").as_deref(), Some("/b"));
        assert_eq!(
            moved_file_path("/a/x.rs", "/a", "/b").as_deref(),
            Some("/b/x.rs")
        );
        // A folder boundary, not a name prefix.
        assert_eq!(moved_file_path("/ab/x.rs", "/a", "/b"), None);
        // A trailing separator on `from` still counts, and the join is the
        // source's `to + filePath.slice(from.length)`.
        assert_eq!(
            moved_file_path("/a/x.rs", "/a/", "/b").as_deref(),
            Some("/bx.rs")
        );
        assert_eq!(moved_file_path("/other/x.rs", "/a", "/b"), None);
    }

    #[test]
    fn retarget_keeps_non_file_tabs() {
        let mut terminal = Tab::file("terminal:1", "zsh", "");
        terminal.kind = Some(TabKind::Terminal);
        let tabs = vec![Tab::file("file:/a/x.rs", "x.rs", "/a/x.rs"), terminal];
        let next = retarget_file_tabs(&tabs, "/a", "/b");
        assert_eq!(next[0].id, "file:/b/x.rs");
        assert_eq!(next[0].file_path, "/b/x.rs");
        assert_eq!(next[0].label, "x.rs");
        assert_eq!(next[1].kind, Some(TabKind::Terminal));
        // Nothing moved: the same tabs come back.
        assert_eq!(retarget_file_tabs(&tabs, "/zzz", "/yyy"), tabs);
    }

    #[test]
    fn deleted_drops_the_tab_and_its_children() {
        let tabs = vec![
            Tab::file("file:/a/x.rs", "x.rs", "/a/x.rs"),
            Tab::file("file:/b.rs", "b.rs", "/b.rs"),
        ];
        let next = drop_deleted_file_tabs(&tabs, "/a");
        assert_eq!(ids(&next), vec!["file:/b.rs"]);
        assert_eq!(drop_deleted_file_tabs(&tabs, "/zzz"), tabs);
    }

    #[test]
    fn tab_id_retargets_only_file_ids() {
        assert_eq!(
            retarget_file_tab_id("file:/a/x.rs", "/a", "/b"),
            "file:/b/x.rs"
        );
        assert_eq!(retarget_file_tab_id("terminal:1", "/a", "/b"), "terminal:1");
        assert_eq!(retarget_file_tab_id("file:/z.rs", "/a", "/b"), "file:/z.rs");
    }
}
