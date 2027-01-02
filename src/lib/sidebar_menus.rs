//! Translated from pi-web lib/sidebar-menus.ts, data and all: the session
//! sidebar's popup menus as items — labels, icons by name, counts, disabled
//! states and their order. Pure, so the rules are testable without React.
//! `SidebarMenuIcon` (17 names: open-new-tab, message, pin, pin-off, pencil,
//! fork, dot-outline, dot, archive, restore, trash, folder, folder-open, file,
//! chevron, chevron-up, chevron-down), `SESSION_ACTION_LABEL_KEYS` (each action
//! id to its message key), `SESSION_ACTION_ICONS`, `sessionMenuItems(row, t,
//! run)` — one item per `sessionMenuEntries` entry (a separator gets id
//! `separator-<index>`); the delete label gets a trailing `…` ("Delete asks
//! first"), danger only for delete, `disabled` when `disabledReason` is set and
//! its text `sidebar.cannotArchiveRunning` for `"running"`;
//! `groupMenuItems(input, actions, t)` — pin-project (unpin when pinned),
//! the project name entries (rename-project → `sidebar.renameProject` /
//! pencil, reset-project-name → `sidebar.resetProjectName` / restore),
//! open-in-files, open-new-tab (shortcut T), open-in-file-manager only when
//! `fileManagerLabel` is not null, separator, move-up/move-down (disabled at
//! the band's edges via `adjacentProjectMove`), collapse-others (disabled when
//! every project's expansion already equals "only this one open"), expand-all
//! (disabled when all expanded), separator, archive-older (disabled at 0),
//! archive-all (disabled at 0), view-archived (disabled at 0), delete-all
//! (danger, disabled at 0, keeps the menu open then asks);
//! `archiveGroupMenuItems(count, actions, t)` — restore-all, separator,
//! delete-all (danger, both disabled at 0); `archiveMenuItems(input, actions,
//! t)` — collapse-all (disabled when all folded), expand-all (disabled when
//! none folded), separator, restore-all, delete-old (scope `old`), delete-all
//! (scope `all`), both deletes keeping the menu open; `uploadMenuItems(pick,
//! t)` — upload-files (icon file), upload-folder (icon folder);
//! `projectDeleteQuestion(project, deletable, t)` — heading
//! `sidebar.deleteProjectSessionsHeading` with the project name, headingTitle
//! the root, notes `sidebar.deleteProjectSessionsMessage` plus, when
//! `running > 0`, `sidebar.deleteProjectSessionsRunning`, count `ids.length`;
//! `archiveDeleteQuestion(scope, project, count, t)` — heading
//! `sidebar.deleteArchivedInProjectHeading` with a project, else
//! `sidebar.deleteOldArchivedHeading` for `old` or
//! `sidebar.deleteAllArchivedHeading`; headingTitle the project's root; notes
//! `sidebar.deleteArchivedMessage`; count.
//!
//! `onSelect` callbacks) — the components; the item shapes, labels, icons,
//! disabled rules, counts and order are here.
//! Integration: `Translate`/`MessageKey` (lib/i18n/types.ts),
//! `adjacentProjectMove`/`isGroupExpanded`/`SidebarProject` (lib/session-tree.ts)
//! and `ProjectMovePosition` (lib/session-ui-state-shared.ts) are callbacks or
//! modelled here.

pub const MODULE: &str = "lib/sidebar-menus.ts";

/// An item's icon, by name.
pub const SIDEBAR_MENU_ICONS: [&str; 17] = [
    "open-new-tab",
    "message",
    "pin",
    "pin-off",
    "pencil",
    "fork",
    "dot-outline",
    "dot",
    "archive",
    "restore",
    "trash",
    "folder",
    "folder-open",
    "file",
    "chevron",
    "chevron-up",
    "chevron-down",
];

/// The archive bar's deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveDeleteScope {
    All,
    Old,
}

impl ArchiveDeleteScope {
    pub fn as_str(self) -> &'static str {
        match self {
            ArchiveDeleteScope::All => "all",
            ArchiveDeleteScope::Old => "old",
        }
    }
}

/// A menu item as the sidebar renders it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarMenuEntry {
    /// `"item"` or `"separator"`.
    pub entry_type: &'static str,
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub shortcut: Option<&'static str>,
    pub danger: bool,
    pub disabled: bool,
    pub disabled_reason: Option<String>,
    /// A choice (`sidebar-menu-item.is-choice`): the leading slot shows a
    /// check when `Some(true)`, an empty slot when `Some(false)`; `None` is
    /// an action item (icon slot). Choices are what the filter narrows
    /// (`sidebarMenuHasFilter` counts them).
    pub checked: Option<bool>,
    /// An outline depth (`is-leveled`): indents the label instead of an icon.
    pub level: Option<u8>,
}

impl SidebarMenuEntry {
    fn separator(id: &str) -> Self {
        SidebarMenuEntry {
            entry_type: "separator",
            id: id.to_string(),
            label: String::new(),
            icon: None,
            shortcut: None,
            danger: false,
            disabled: false,
            disabled_reason: None,
            checked: None,
            level: None,
        }
    }
}

/// The session row's context in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRowContext {
    All,
    Pinned,
    Archive,
}

/// The family status fields the menu reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SidebarFamilyStatus {
    pub transient: bool,
    pub unread: bool,
    pub running: bool,
}

/// A project as the group menu reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarProject {
    pub key: String,
    pub root: String,
    pub name: String,
    pub pinned: bool,
    pub custom_name: Option<String>,
}

/// A project move position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectMovePosition {
    Before,
    After,
}

/// A move target: the anchor project and where to put this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMove {
    pub anchor_key: String,
    pub position: ProjectMovePosition,
}

/// The 11 session menu action ids (this module's copy of `sidebar-actions`'s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionMenuActionId {
    OpenNewTab,
    InsertIntoChat,
    CopyId,
    Pin,
    Unpin,
    Rename,
    Fork,
    MarkRead,
    MarkUnread,
    Archive,
    Unarchive,
    Delete,
}

impl SessionMenuActionId {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionMenuActionId::OpenNewTab => "open-new-tab",
            SessionMenuActionId::InsertIntoChat => "insert-into-chat",
            SessionMenuActionId::CopyId => "copy-id",
            SessionMenuActionId::Pin => "pin",
            SessionMenuActionId::Unpin => "unpin",
            SessionMenuActionId::Rename => "rename",
            SessionMenuActionId::Fork => "fork",
            SessionMenuActionId::MarkRead => "mark-read",
            SessionMenuActionId::MarkUnread => "mark-unread",
            SessionMenuActionId::Archive => "archive",
            SessionMenuActionId::Unarchive => "unarchive",
            SessionMenuActionId::Delete => "delete",
        }
    }

    /// `SESSION_ACTION_LABEL_KEYS[id]`.
    pub fn label_key(self) -> &'static str {
        match self {
            SessionMenuActionId::OpenNewTab => "sidebar.openInNewTab",
            SessionMenuActionId::InsertIntoChat => "sidebar.insertIntoChat",
            SessionMenuActionId::CopyId => "session.copyId",
            SessionMenuActionId::Pin => "sidebar.pin",
            SessionMenuActionId::Unpin => "sidebar.unpin",
            SessionMenuActionId::Rename => "sidebar.rename",
            SessionMenuActionId::Fork => "sidebar.fork",
            SessionMenuActionId::MarkRead => "sidebar.markRead",
            SessionMenuActionId::MarkUnread => "sidebar.markUnread",
            SessionMenuActionId::Archive => "sidebar.archive",
            SessionMenuActionId::Unarchive => "sidebar.unarchive",
            SessionMenuActionId::Delete => "sidebar.delete",
        }
    }

    /// `SESSION_ACTION_ICONS[id]`.
    pub fn icon(self) -> &'static str {
        match self {
            SessionMenuActionId::OpenNewTab => "open-new-tab",
            SessionMenuActionId::InsertIntoChat => "message",
            SessionMenuActionId::CopyId => "copy",
            SessionMenuActionId::Pin => "pin",
            SessionMenuActionId::Unpin => "pin-off",
            SessionMenuActionId::Rename => "pencil",
            SessionMenuActionId::Fork => "fork",
            SessionMenuActionId::MarkRead => "dot-outline",
            SessionMenuActionId::MarkUnread => "dot",
            SessionMenuActionId::Archive => "archive",
            SessionMenuActionId::Unarchive => "restore",
            SessionMenuActionId::Delete => "trash",
        }
    }
}

/// A raw session menu entry (the `sidebar-actions` shape this module labels).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawSessionMenuEntry {
    Action {
        id: SessionMenuActionId,
        shortcut: &'static str,
        disabled_reason: Option<&'static str>,
    },
    Separator,
}

/// `sessionMenuEntries`' rules (lib/sidebar-actions.ts), repeated here so the
/// labelling is testable without that module.
pub fn raw_session_menu_entries(
    context: SessionRowContext,
    status: SidebarFamilyStatus,
) -> Vec<RawSessionMenuEntry> {
    if status.transient {
        return Vec::new();
    }
    let open_new_tab = RawSessionMenuEntry::Action {
        id: SessionMenuActionId::OpenNewTab,
        shortcut: "T",
        disabled_reason: None,
    };
    if context == SessionRowContext::Archive {
        return vec![
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::Unarchive,
                shortcut: "A",
                disabled_reason: None,
            },
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::Pin,
                shortcut: "P",
                disabled_reason: None,
            },
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::Rename,
                shortcut: "R",
                disabled_reason: None,
            },
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::Fork,
                shortcut: "F",
                disabled_reason: None,
            },
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::InsertIntoChat,
                shortcut: "I",
                disabled_reason: None,
            },
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::CopyId,
                shortcut: "C",
                disabled_reason: None,
            },
            open_new_tab,
            RawSessionMenuEntry::Separator,
            RawSessionMenuEntry::Action {
                id: SessionMenuActionId::Delete,
                shortcut: "D",
                disabled_reason: None,
            },
        ];
    }
    let pin_id = if context == SessionRowContext::Pinned {
        SessionMenuActionId::Unpin
    } else {
        SessionMenuActionId::Pin
    };
    vec![
        RawSessionMenuEntry::Action {
            id: pin_id,
            shortcut: "P",
            disabled_reason: None,
        },
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::Rename,
            shortcut: "R",
            disabled_reason: None,
        },
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::Fork,
            shortcut: "F",
            disabled_reason: None,
        },
        RawSessionMenuEntry::Action {
            id: if status.unread {
                SessionMenuActionId::MarkRead
            } else {
                SessionMenuActionId::MarkUnread
            },
            shortcut: "U",
            disabled_reason: None,
        },
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::Archive,
            shortcut: "A",
            disabled_reason: status.running.then_some("running"),
        },
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::InsertIntoChat,
            shortcut: "I",
            disabled_reason: None,
        },
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::CopyId,
            shortcut: "C",
            disabled_reason: None,
        },
        open_new_tab,
        RawSessionMenuEntry::Separator,
        RawSessionMenuEntry::Action {
            id: SessionMenuActionId::Delete,
            shortcut: "D",
            disabled_reason: None,
        },
    ]
}

/// The translator: `t(key)` or `t(key, { count })`.
pub type Translate<'a> = &'a dyn Fn(&str, Option<usize>) -> String;

/// `sessionMenuItems(row, t, run)`: the row's menu, labelled.
pub fn session_menu_items(
    context: SessionRowContext,
    status: SidebarFamilyStatus,
    t: Translate,
) -> Vec<SidebarMenuEntry> {
    raw_session_menu_entries(context, status)
        .into_iter()
        .enumerate()
        .map(|(index, entry)| match entry {
            RawSessionMenuEntry::Separator => SidebarMenuEntry::separator(&format!("separator-{index}")),
            RawSessionMenuEntry::Action {
                id,
                shortcut,
                disabled_reason,
            } => {
                let label = t(id.label_key(), None);
                SidebarMenuEntry {
                    entry_type: "item",
                    id: id.as_str().to_string(),
                    label: if id == SessionMenuActionId::Delete {
                        format!("{label}…")
                    } else {
                        label
                    },
                    icon: Some(id.icon()),
                    shortcut: Some(shortcut),
                    danger: id == SessionMenuActionId::Delete,
                    disabled: disabled_reason.is_some(),
                    disabled_reason: if disabled_reason == Some("running") {
                        Some(t("sidebar.cannotArchiveRunning", None))
                    } else {
                        None
                    },
                    checked: None,
                    level: None,
                }
            }
        })
        .collect()
}

/// The fields the group menu reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupMenuInput {
    pub project: SidebarProject,
    /// Every project as the tree has them now, top to bottom.
    pub projects: Vec<SidebarProject>,
    /// The group expansion the tree shows.
    pub group_expansion: Vec<(String, bool)>,
    /// Its families "Archive sessions older than 7 days" would archive.
    pub older_count: usize,
    /// Its families "Archive all sessions" would archive.
    pub all_count: usize,
    /// Its families in the archive.
    pub archived_count: usize,
    /// Its families "Delete all sessions…" would delete.
    pub deletable_count: usize,
    /// The OS file manager item's label; null where the server cannot open one
    /// for this browser.
    pub file_manager_label: Option<String>,
}

pub fn menu_item(
    id: &str,
    label: String,
    icon: &'static str,
    shortcut: Option<&'static str>,
    danger: bool,
    disabled: bool,
) -> SidebarMenuEntry {
    SidebarMenuEntry {
        entry_type: "item",
        id: id.to_string(),
        label,
        icon: Some(icon),
        shortcut,
        danger,
        disabled,
        disabled_reason: None,
        checked: None,
        level: None,
    }
}

/// A choice item (`checked: true/false`): the leading slot is a check or an
/// empty slot, and only choices are narrowed by the menu filter.
pub fn choice_item(
    id: &str,
    label: String,
    checked: bool,
    disabled: bool,
) -> SidebarMenuEntry {
    SidebarMenuEntry {
        entry_type: "item",
        id: id.to_string(),
        label,
        icon: None,
        shortcut: None,
        danger: false,
        disabled,
        disabled_reason: None,
        checked: Some(checked),
        level: None,
    }
}

/// An outline entry (`is-leveled`): in a rooted menu the label indents by
/// `level` steps of 12px in place of the icon slot.
pub fn level_item(
    id: &str,
    label: String,
    level: u8,
) -> SidebarMenuEntry {
    SidebarMenuEntry {
        entry_type: "item",
        id: id.to_string(),
        label,
        icon: None,
        shortcut: None,
        danger: false,
        disabled: false,
        disabled_reason: None,
        checked: None,
        level: Some(level),
    }
}

/// `sidebarMenuHasFilter` over entries: at least `min_choices` choices (8 by
/// default) unlock the filter field.
pub fn entries_have_filter(entries: &[SidebarMenuEntry], min_choices: Option<usize>) -> bool {
    let min_choices = min_choices.unwrap_or(8);
    entries
        .iter()
        .filter(|e| e.entry_type != "separator" && e.checked.is_some())
        .count()
        >= min_choices
}

/// `filterSidebarMenuItems` over entries: keep the choices whose label
/// contains `query` (case-insensitive), and every non-choice entry (actions
/// and separators). Text goes through the same lowercase compare as the web.
pub fn filter_menu_entries(entries: &[SidebarMenuEntry], query: &str) -> Vec<SidebarMenuEntry> {
    let wanted = query.trim().to_lowercase();
    if wanted.is_empty() {
        return entries.to_vec();
    }
    entries
        .iter()
        .filter(|entry| match entry.checked {
            Some(_) => entry.label.to_lowercase().contains(&wanted),
            None => true,
        })
        .cloned()
        .collect()
}

/// Whether a filter query leaves no choice at all (the web shows the
/// `sidebar-menu-empty` line then, instead of an empty list).
pub fn filter_has_no_choices(entries: &[SidebarMenuEntry], query: &str) -> bool {
    !query.trim().is_empty()
        && !entries
            .iter()
            .any(|e| e.checked.is_some() && e.label.to_lowercase().contains(&query.trim().to_lowercase()))
}

/// `groupMenuItems(input, actions, t)`: a project group's ⋯ menu.
pub fn group_menu_items(
    input: &GroupMenuInput,
    up: Option<ProjectMove>,
    down: Option<ProjectMove>,
    is_expanded: impl Fn(&SidebarProject, &[(String, bool)]) -> bool,
    t: Translate,
) -> Vec<SidebarMenuEntry> {
    let project = &input.project;
    let mut items: Vec<SidebarMenuEntry> = Vec::new();
    items.push(menu_item(
        "pin-project",
        t(
            if project.pinned {
                "sidebar.unpinProject"
            } else {
                "sidebar.pinProject"
            },
            None,
        ),
        if project.pinned { "pin-off" } else { "pin" },
        None,
        false,
        false,
    ));
    // The project's name entries.
    items.push(menu_item(
        "rename-project",
        t("sidebar.renameProject", None),
        "pencil",
        None,
        false,
        false,
    ));
    if project.custom_name.is_some() {
        items.push(menu_item(
            "reset-project-name",
            t("sidebar.resetProjectName", None),
            "restore",
            None,
            false,
            false,
        ));
    }
    items.push(menu_item(
        "open-in-files",
        t("sidebar.openInFilesTab", None),
        "folder",
        None,
        false,
        false,
    ));
    items.push(menu_item(
        "open-new-tab",
        t("sidebar.openInNewTab", None),
        "open-new-tab",
        Some("T"),
        false,
        false,
    ));
    if let Some(label) = &input.file_manager_label {
        items.push(menu_item(
            "open-in-file-manager",
            label.clone(),
            "folder-open",
            None,
            false,
            false,
        ));
    }
    items.push(SidebarMenuEntry::separator("separator-layout"));
    items.push(menu_item(
        "move-up",
        t("sidebar.moveProjectUp", None),
        "chevron-up",
        None,
        false,
        up.is_none(),
    ));
    items.push(menu_item(
        "move-down",
        t("sidebar.moveProjectDown", None),
        "chevron-down",
        None,
        false,
        down.is_none(),
    ));
    // This project open, every other one closed.
    let collapse_others_disabled = input.projects.iter().all(|other| {
        is_expanded(other, &input.group_expansion) == (other.key == project.key)
    });
    items.push(menu_item(
        "collapse-others",
        t("sidebar.collapseOtherGroups", None),
        "chevron",
        None,
        false,
        collapse_others_disabled,
    ));
    let expand_all_disabled = input
        .projects
        .iter()
        .all(|other| is_expanded(other, &input.group_expansion));
    items.push(menu_item(
        "expand-all",
        t("sidebar.expandAllGroups", None),
        "chevron-down",
        None,
        false,
        expand_all_disabled,
    ));
    items.push(SidebarMenuEntry::separator("separator-sessions"));
    items.push(menu_item(
        "archive-older",
        t("sidebar.archiveOlderThanWeek", Some(input.older_count)),
        "archive",
        None,
        false,
        input.older_count == 0,
    ));
    // The project's last sessions: archiving them all is what takes its group
    // out of the list.
    items.push(menu_item(
        "archive-all",
        t("sidebar.archiveAllSessions", Some(input.all_count)),
        "archive",
        None,
        false,
        input.all_count == 0,
    ));
    items.push(menu_item(
        "view-archived",
        t("sidebar.viewArchived", Some(input.archived_count)),
        "archive",
        None,
        false,
        input.archived_count == 0,
    ));
    items.push(menu_item(
        "delete-all",
        t("sidebar.deleteProjectSessions", Some(input.deletable_count)),
        "trash",
        None,
        true,
        input.deletable_count == 0,
    ));
    items
}

/// `archiveGroupMenuItems(count, actions, t)`: an archive project header's ⋯.
pub fn archive_group_menu_items(count: usize, t: Translate) -> Vec<SidebarMenuEntry> {
    vec![
        menu_item(
            "restore-all",
            t("sidebar.restoreAllArchived", Some(count)),
            "restore",
            None,
            false,
            count == 0,
        ),
        SidebarMenuEntry::separator("separator-delete"),
        menu_item(
            "delete-all",
            t("sidebar.deleteAllArchived", Some(count)),
            "trash",
            None,
            true,
            count == 0,
        ),
    ]
}

/// The fields the archive bar's menu reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveMenuInput {
    pub group_count: usize,
    pub folded_count: usize,
    pub all_count: usize,
    pub old_count: usize,
}

/// `archiveMenuItems(input, actions, t)`: the archive bar's ⋯.
pub fn archive_menu_items(input: &ArchiveMenuInput, t: Translate) -> Vec<SidebarMenuEntry> {
    vec![
        menu_item(
            "collapse-all",
            t("sidebar.collapseAllGroups", None),
            "chevron",
            None,
            false,
            input.folded_count == input.group_count,
        ),
        menu_item(
            "expand-all",
            t("sidebar.expandAllGroups", None),
            "chevron-down",
            None,
            false,
            input.folded_count == 0,
        ),
        SidebarMenuEntry::separator("separator-sessions"),
        menu_item(
            "restore-all",
            t("sidebar.restoreAllArchived", Some(input.all_count)),
            "restore",
            None,
            false,
            input.all_count == 0,
        ),
        menu_item(
            "delete-old",
            t("sidebar.deleteOldArchived", Some(input.old_count)),
            "trash",
            None,
            true,
            input.old_count == 0,
        ),
        menu_item(
            "delete-all",
            t("sidebar.deleteAllArchived", Some(input.all_count)),
            "trash",
            None,
            true,
            input.all_count == 0,
        ),
    ]
}

/// `buildFileMenuItems` (lib/file_explorer.rs) as SidebarMenuEntry rows: the
/// files tab's row menu rendered by the same floating surface as the sidebar
/// menus. Icons follow FileExplorer.tsx's Mention/Copy/Download/FolderOpen/
/// Pencil/FolderPlus/Trash.
pub fn file_menu_items(
    is_dir: bool,
    t: Translate,
    has_mention: bool,
    file_manager_label: Option<&str>,
) -> Vec<SidebarMenuEntry> {
    let mut entries: Vec<SidebarMenuEntry> = Vec::new();
    if has_mention {
        entries.push(menu_item(
            "mention",
            t("files.insertPath", None),
            "mention",
            None,
            false,
            false,
        ));
    }
    entries.push(menu_item(
        "copy-path",
        t("files.copyPath", None),
        "copy",
        Some("C"),
        false,
        false,
    ));
    if !is_dir {
        entries.push(menu_item(
            "download",
            t("files.downloadItem", None),
            "download",
            None,
            false,
            false,
        ));
    }
    if let Some(label) = file_manager_label {
        entries.push(menu_item(
            "reveal",
            label.to_string(),
            "folder-open",
            None,
            false,
            false,
        ));
    }
    entries.push(SidebarMenuEntry::separator("separator-edit"));
    entries.push(menu_item(
        "rename",
        t("files.rename", None),
        "pencil",
        Some("R"),
        false,
        false,
    ));
    if is_dir {
        entries.push(menu_item(
            "new-folder",
            t("files.newFolder", None),
            "folder-plus",
            Some("N"),
            false,
            false,
        ));
    }
    entries.push(SidebarMenuEntry::separator("separator-delete"));
    entries.push(menu_item(
        "delete",
        format!("{}…", t("files.delete", None)),
        "trash",
        Some("D"),
        true,
        false,
    ));
    entries
}

/// `uploadMenuItems(pick, t)`: the files' Upload key.
pub fn upload_menu_items(t: Translate) -> Vec<SidebarMenuEntry> {
    vec![
        menu_item(
            "upload-files",
            t("sidebar.uploadFiles", None),
            "file",
            None,
            false,
            false,
        ),
        menu_item(
            "upload-folder",
            t("sidebar.uploadFolder", None),
            "folder",
            None,
            false,
            false,
        ),
    ]
}

/// What a menu's delete question says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteQuestion {
    pub heading: String,
    /// The heading's tooltip: the project's path.
    pub heading_title: Option<String>,
    pub notes: Vec<String>,
    pub count: usize,
}

/// `projectDeleteQuestion(project, deletable, t)`.
pub fn project_delete_question(
    project: &SidebarProject,
    ids: &[String],
    running: usize,
    t: Translate,
) -> DeleteQuestion {
    let mut notes = vec![t("sidebar.deleteProjectSessionsMessage", None)];
    if running > 0 {
        notes.push(t("sidebar.deleteProjectSessionsRunning", Some(running)));
    }
    DeleteQuestion {
        heading: t("sidebar.deleteProjectSessionsHeading", Some(0)),
        heading_title: Some(project.root.clone()),
        notes,
        count: ids.len(),
    }
}

/// The scope an archive delete question is asked for: one project, or the
/// bar's two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveDeleteTarget {
    Bar(ArchiveDeleteScope),
    Project(String),
}

/// `archiveDeleteQuestion(scope, project, count, t)`: the archive's deletes.
pub fn archive_delete_question(
    scope: &ArchiveDeleteTarget,
    project: Option<&SidebarProject>,
    count: usize,
    t: Translate,
) -> DeleteQuestion {
    let heading = match project {
        Some(_) => t("sidebar.deleteArchivedInProjectHeading", Some(0)),
        None => {
            let is_old = matches!(scope, ArchiveDeleteTarget::Bar(ArchiveDeleteScope::Old));
            t(
                if is_old {
                    "sidebar.deleteOldArchivedHeading"
                } else {
                    "sidebar.deleteAllArchivedHeading"
                },
                None,
            )
        }
    };
    DeleteQuestion {
        heading,
        heading_title: project.map(|project| project.root.clone()),
        notes: vec![t("sidebar.deleteArchivedMessage", None)],
        count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A translator that returns `key` or `key#count`.
    fn t(key: &str, count: Option<usize>) -> String {
        match count {
            Some(count) => format!("{key}#{count}"),
            None => key.to_string(),
        }
    }

    #[test]
    fn choices_unlock_the_filter_and_narrow_their_entries() {
        // Fewer than 8 choices: no filter.
        let mut items: Vec<SidebarMenuEntry> = (0..7)
            .map(|i| choice_item(&format!("c{i}"), format!("项目 {i}"), i == 3, false))
            .collect();
        assert!(!entries_have_filter(&items, None), "7 choices: no filter field");
        // An action does not count as a choice.
        let mut with_action = items.clone();
        with_action.push(menu_item("act", "动作".into(), "pin", None, false, false));
        assert!(!entries_have_filter(&with_action, None));
        // The 8th choice unlocks it.
        items.push(choice_item("c7", "项目 7".into(), false, false));
        assert!(entries_have_filter(&items, None));
        assert!(!filter_has_no_choices(&items, "项目 7"));
        assert!(filter_has_no_choices(&items, "不存在"));
        // The filter narrows choices by label and keeps non-choices.
        let mut list = items.clone();
        list.push(SidebarMenuEntry::separator("sep"));
        list.push(menu_item("act", "动作".into(), "pin", None, false, false));
        let narrowed = filter_menu_entries(&list, "项目 3");
        let ids: Vec<&str> = narrowed.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["c3", "sep", "act"], "matches keep separators and actions");
        assert_eq!(narrowed.iter().find(|e| e.id == "c3").unwrap().checked, Some(true));
        // An empty query keeps everything.
        assert_eq!(filter_menu_entries(&list, "  ").len(), list.len());
        // A level item indents without an icon/check slot.
        let outline = level_item("h2", "小节".into(), 2);
        assert_eq!(outline.level, Some(2));
        assert_eq!(outline.checked, None);
        assert!(outline.icon.is_none());
    }

    #[test]
    fn file_menu_rows_follow_the_web_builder() {
        let file = file_menu_items(false, &t, true, None);
        assert_eq!(ids(&file), vec![
            "mention", "copy-path", "download", "separator-edit", "rename",
            "separator-delete", "delete",
        ]);
        assert!(file.last().unwrap().danger, "delete is danger");
        assert_eq!(file.last().unwrap().shortcut, Some("D"));
        assert_eq!(file.iter().find(|e| e.id == "copy-path").unwrap().shortcut, Some("C"));
        let dir = file_menu_items(true, &t, false, Some("Finder"));
        assert_eq!(ids(&dir), vec![
            "copy-path", "reveal", "separator-edit", "rename", "new-folder",
            "separator-delete", "delete",
        ]);
        assert_eq!(file.iter().find(|e| e.id == "mention").unwrap().icon, Some("mention"));
        assert_eq!(dir.iter().find(|e| e.id == "delete").unwrap().icon, Some("trash"));
    }

    fn project(key: &str, pinned: bool, custom_name: Option<&str>) -> SidebarProject {
        SidebarProject {
            key: key.to_string(),
            root: format!("/repo/{key}"),
            name: key.to_string(),
            pinned,
            custom_name: custom_name.map(str::to_string),
        }
    }

    fn ids(entries: &[SidebarMenuEntry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.id.as_str()).collect()
    }

    #[test]
    fn the_icons_and_label_tables_match_source() {
        assert_eq!(SIDEBAR_MENU_ICONS.len(), 17);
        assert_eq!(SIDEBAR_MENU_ICONS[0], "open-new-tab");
        assert_eq!(SIDEBAR_MENU_ICONS[16], "chevron-down");
        // Every action has its label key and icon.
        let actions = [
            SessionMenuActionId::OpenNewTab,
            SessionMenuActionId::InsertIntoChat,
            SessionMenuActionId::Pin,
            SessionMenuActionId::Unpin,
            SessionMenuActionId::Rename,
            SessionMenuActionId::Fork,
            SessionMenuActionId::MarkRead,
            SessionMenuActionId::MarkUnread,
            SessionMenuActionId::Archive,
            SessionMenuActionId::Unarchive,
            SessionMenuActionId::Delete,
        ];
        assert_eq!(actions.len(), 11);
        assert_eq!(actions[0].label_key(), "sidebar.openInNewTab");
        assert_eq!(actions[0].icon(), "open-new-tab");
        assert_eq!(actions[10].label_key(), "sidebar.delete");
        assert_eq!(actions[10].icon(), "trash");
        assert_eq!(ArchiveDeleteScope::All.as_str(), "all");
        assert_eq!(ArchiveDeleteScope::Old.as_str(), "old");
    }

    #[test]
    fn a_transient_session_has_no_items() {
        let items = session_menu_items(
            SessionRowContext::All,
            SidebarFamilyStatus {
                transient: true,
                ..Default::default()
            },
            &|key, count| t(key, count),
        );
        assert!(items.is_empty());
    }

    #[test]
    fn the_session_menu_items_are_labelled_and_the_delete_asks_first() {
        let items = session_menu_items(
            SessionRowContext::All,
            SidebarFamilyStatus {
                transient: false,
                unread: false,
                running: true,
            },
            &|key, count| t(key, count),
        );
        let list = ids(&items);
        assert_eq!(list[0], "pin");
        assert_eq!(list[1], "rename");
        assert_eq!(list[3], "mark-unread");
        // The archive item is disabled and says why.
        let archive = &items[4];
        assert_eq!(archive.id, "archive");
        assert!(archive.disabled);
        assert_eq!(
            archive.disabled_reason.as_deref(),
            Some("sidebar.cannotArchiveRunning")
        );
        // The separator id carries its index.
        let separator = items.iter().find(|item| item.entry_type == "separator").unwrap();
        assert_eq!(separator.id, "separator-8");
        // Delete asks first: its label gets the ellipsis, it is danger.
        let delete = items.last().unwrap();
        assert_eq!(delete.id, "delete");
        assert_eq!(delete.label, "sidebar.delete…");
        assert!(delete.danger);
        assert!(!delete.disabled);
        // The others are not danger.
        assert!(items[..items.len() - 1].iter().all(|item| !item.danger));
        // The shortcut of open-new-tab is T.
        let open = items.iter().find(|item| item.id == "open-new-tab").unwrap();
        assert_eq!(open.shortcut, Some("T"));
        assert_eq!(open.icon, Some("open-new-tab"));
    }

    fn group_input() -> GroupMenuInput {
        let projects = vec![
            project("a", false, None),
            project("b", true, Some("Bee")),
            project("c", false, None),
        ];
        GroupMenuInput {
            project: projects[1].clone(),
            projects,
            // Only project b expanded.
            group_expansion: vec![
                ("a".to_string(), false),
                ("b".to_string(), true),
                ("c".to_string(), false),
            ],
            older_count: 2,
            all_count: 3,
            archived_count: 4,
            deletable_count: 5,
            file_manager_label: Some("Open in Finder".into()),
        }
    }

    fn is_expanded(project: &SidebarProject, expansion: &[(String, bool)]) -> bool {
        // Unlisted projects are open by default (the tree's rule for the
        // current one); listed ones follow their flag.
        expansion
            .iter()
            .find(|(key, _)| *key == project.key)
            .map(|(_, expanded)| *expanded)
            .unwrap_or(true)
    }

    #[test]
    fn the_group_menu_items_match_source() {
        let input = group_input();
        let items = group_menu_items(
            &input,
            None,
            Some(ProjectMove {
                anchor_key: "c".into(),
                position: ProjectMovePosition::After,
            }),
            is_expanded,
            &|key, count| t(key, count),
        );
        let list = ids(&items);
        assert_eq!(
            list,
            vec![
                "pin-project",
                "rename-project",
                "reset-project-name",
                "open-in-files",
                "open-new-tab",
                "open-in-file-manager",
                "separator-layout",
                "move-up",
                "move-down",
                "collapse-others",
                "expand-all",
                "separator-sessions",
                "archive-older",
                "archive-all",
                "view-archived",
                "delete-all",
            ]
        );
        // Pinned project: unpin-project label and pin-off icon.
        assert_eq!(items[0].label, "sidebar.unpinProject");
        assert_eq!(items[0].icon, Some("pin-off"));
        // The move items: up is disabled at the top edge, down is not.
        let move_up = items.iter().find(|i| i.id == "move-up").unwrap();
        let move_down = items.iter().find(|i| i.id == "move-down").unwrap();
        assert!(move_up.disabled);
        assert!(!move_down.disabled);
        // Only b open: collapse-others is already true (disabled), expand-all
        // is not all expanded (enabled).
        let collapse = items.iter().find(|i| i.id == "collapse-others").unwrap();
        let expand = items.iter().find(|i| i.id == "expand-all").unwrap();
        assert!(collapse.disabled);
        assert!(!expand.disabled);
        // The counts are passed to the translator.
        assert_eq!(
            items.iter().find(|i| i.id == "archive-older").unwrap().label,
            "sidebar.archiveOlderThanWeek#2"
        );
        assert_eq!(
            items.iter().find(|i| i.id == "archive-all").unwrap().label,
            "sidebar.archiveAllSessions#3"
        );
        assert_eq!(
            items.iter().find(|i| i.id == "view-archived").unwrap().label,
            "sidebar.viewArchived#4"
        );
        let delete = items.last().unwrap();
        assert_eq!(delete.label, "sidebar.deleteProjectSessions#5");
        assert!(delete.danger);
        assert!(!delete.disabled);
    }

    #[test]
    fn the_group_menu_without_a_file_manager_or_custom_name() {
        let mut input = group_input();
        input.project = input.projects[0].clone();
        input.file_manager_label = None;
        input.older_count = 0;
        input.deletable_count = 0;
        // All projects expanded: collapse-others enabled (it would close the
        // others), expand-all disabled.
        input.group_expansion = vec![
            ("a".to_string(), true),
            ("b".to_string(), true),
            ("c".to_string(), true),
        ];
        let items = group_menu_items(&input, None, None, is_expanded, &|key, count| t(key, count));
        let list = ids(&items);
        assert!(!list.contains(&"open-in-file-manager"));
        assert!(!list.contains(&"reset-project-name"));
        // Both moves disabled (no anchors at all).
        assert!(items.iter().find(|i| i.id == "move-up").unwrap().disabled);
        assert!(items.iter().find(|i| i.id == "move-down").unwrap().disabled);
        // Collapse-others enabled, expand-all disabled.
        assert!(!items.iter().find(|i| i.id == "collapse-others").unwrap().disabled);
        assert!(items.iter().find(|i| i.id == "expand-all").unwrap().disabled);
        // Zero counts disable the archive and delete items.
        assert!(items.iter().find(|i| i.id == "archive-older").unwrap().disabled);
        assert!(items.iter().find(|i| i.id == "delete-all").unwrap().disabled);
        // An unpinned project shows pin-project.
        assert_eq!(items[0].label, "sidebar.pinProject");
        assert_eq!(items[0].icon, Some("pin"));
    }

    #[test]
    fn the_archive_group_menu_matches_source() {
        let items = archive_group_menu_items(3, &|key, count| t(key, count));
        assert_eq!(ids(&items), vec!["restore-all", "separator-delete", "delete-all"]);
        assert_eq!(items[0].label, "sidebar.restoreAllArchived#3");
        assert_eq!(items[1].entry_type, "separator");
        let delete = &items[2];
        assert_eq!(delete.label, "sidebar.deleteAllArchived#3");
        assert!(delete.danger);
        assert!(!delete.disabled);
        // Zero count disables both.
        let items = archive_group_menu_items(0, &|key, count| t(key, count));
        assert!(items[0].disabled);
        assert!(items[2].disabled);
    }

    #[test]
    fn the_archive_bar_menu_matches_source() {
        let input = ArchiveMenuInput {
            group_count: 3,
            folded_count: 1,
            all_count: 10,
            old_count: 0,
        };
        let items = archive_menu_items(&input, &|key, count| t(key, count));
        assert_eq!(
            ids(&items),
            vec![
                "collapse-all",
                "expand-all",
                "separator-sessions",
                "restore-all",
                "delete-old",
                "delete-all"
            ]
        );
        // Not all folded: collapse enabled. Some folded: expand enabled.
        assert!(!items[0].disabled);
        assert!(!items[1].disabled);
        // delete-old disabled at zero; delete-all enabled.
        assert!(items[4].disabled);
        assert!(!items[5].disabled);
        assert_eq!(items[5].label, "sidebar.deleteAllArchived#10");
        // All folded: collapse disabled, expand enabled.
        let input = ArchiveMenuInput {
            folded_count: 3,
            ..input
        };
        let items = archive_menu_items(&input, &|key, count| t(key, count));
        assert!(items[0].disabled);
        assert!(!items[1].disabled);
        // None folded: collapse enabled, expand disabled.
        let input = ArchiveMenuInput {
            folded_count: 0,
            ..input
        };
        let items = archive_menu_items(&input, &|key, count| t(key, count));
        assert!(!items[0].disabled);
        assert!(items[1].disabled);
    }

    #[test]
    fn the_upload_menu_matches_source() {
        let items = upload_menu_items(&|key, count| t(key, count));
        assert_eq!(ids(&items), vec!["upload-files", "upload-folder"]);
        assert_eq!(items[0].icon, Some("file"));
        assert_eq!(items[1].icon, Some("folder"));
        assert_eq!(items[0].label, "sidebar.uploadFiles");
        assert_eq!(items[1].label, "sidebar.uploadFolder");
    }

    #[test]
    fn the_delete_questions_match_source() {
        let project = project("repo", false, None);
        let ids_vec: Vec<String> = vec!["s1".into(), "s2".into()];
        let question = project_delete_question(&project, &ids_vec, 0, &|key, count| t(key, count));
        assert_eq!(question.heading, "sidebar.deleteProjectSessionsHeading#0");
        assert_eq!(question.heading_title.as_deref(), Some("/repo/repo"));
        assert_eq!(question.notes, vec!["sidebar.deleteProjectSessionsMessage"]);
        assert_eq!(question.count, 2);
        // Running families add a note.
        let question = project_delete_question(&project, &ids_vec, 2, &|key, count| t(key, count));
        assert_eq!(
            question.notes,
            vec![
                "sidebar.deleteProjectSessionsMessage",
                "sidebar.deleteProjectSessionsRunning#2"
            ]
        );

        // The archive deletes: a project header's question.
        let question = archive_delete_question(
            &ArchiveDeleteTarget::Project("repo".into()),
            Some(&project),
            4,
            &|key, count| t(key, count),
        );
        assert_eq!(
            question.heading,
            "sidebar.deleteArchivedInProjectHeading#0"
        );
        assert_eq!(question.heading_title.as_deref(), Some("/repo/repo"));
        assert_eq!(question.notes, vec!["sidebar.deleteArchivedMessage"]);
        assert_eq!(question.count, 4);
        // The bar's two questions.
        let question = archive_delete_question(
            &ArchiveDeleteTarget::Bar(ArchiveDeleteScope::Old),
            None,
            1,
            &|key, count| t(key, count),
        );
        assert_eq!(question.heading, "sidebar.deleteOldArchivedHeading");
        assert_eq!(question.heading_title, None);
        let question = archive_delete_question(
            &ArchiveDeleteTarget::Bar(ArchiveDeleteScope::All),
            None,
            9,
            &|key, count| t(key, count),
        );
        assert_eq!(question.heading, "sidebar.deleteAllArchivedHeading");
        assert_eq!(question.count, 9);
    }
}
