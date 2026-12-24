//! Translated from pi-web lib/sidebar-menus.ts, function by function.
//!
//! The session sidebar's popup menus as items: labels, icons by name, counts, disabled
//! states and the order they come in, with each item's action passed in. Pure, so the
//! rules (Move up/down within a band, the fold items' disabled states, a delete
//! question's notes) are testable without React; `SessionSidebar` puts the icons in
//! (`SidebarMenuIcon` names one) and hands the items to `SidebarMenu`. What a session row
//! offers is `session_menu_entries()` (`sidebar_actions.rs`); this labels it.
//!
//! The source's `onSelect` callbacks are `MenuAction` values here: the host runs them,
//! and `keep_open()` stays the host's too.

use crate::lib::session_tree::{
    adjacent_project_move, is_group_expanded, ProjectMoveDirection, SessionRowContext,
    SidebarFamilyStatus, SidebarProject,
};
use crate::lib::session_ui_state_shared::ProjectMovePosition;
use crate::lib::sidebar_actions::{
    project_name_menu_entries, session_menu_entries, ProjectNameActionId, SessionMenuActionId,
};

/// An item's icon, by name: the sidebar draws it (components/SidebarIcons.tsx).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMenuIcon {
    OpenNewTab,
    Message,
    Pin,
    PinOff,
    Pencil,
    Fork,
    DotOutline,
    Dot,
    Archive,
    Restore,
    Trash,
    Folder,
    FolderOpen,
    File,
    Chevron,
    ChevronUp,
    ChevronDown,
}

impl SidebarMenuIcon {
    pub fn as_str(self) -> &'static str {
        match self {
            SidebarMenuIcon::OpenNewTab => "open-new-tab",
            SidebarMenuIcon::Message => "message",
            SidebarMenuIcon::Pin => "pin",
            SidebarMenuIcon::PinOff => "pin-off",
            SidebarMenuIcon::Pencil => "pencil",
            SidebarMenuIcon::Fork => "fork",
            SidebarMenuIcon::DotOutline => "dot-outline",
            SidebarMenuIcon::Dot => "dot",
            SidebarMenuIcon::Archive => "archive",
            SidebarMenuIcon::Restore => "restore",
            SidebarMenuIcon::Trash => "trash",
            SidebarMenuIcon::Folder => "folder",
            SidebarMenuIcon::FolderOpen => "folder-open",
            SidebarMenuIcon::File => "file",
            SidebarMenuIcon::Chevron => "chevron",
            SidebarMenuIcon::ChevronUp => "chevron-up",
            SidebarMenuIcon::ChevronDown => "chevron-down",
        }
    }
}

/// `Translate`: `t(key, params)` in the user's language.
pub trait Translate {
    fn translate(&self, key: &str, params: &[(&str, String)]) -> String;
}

/// The label of a key without parameters.
fn label(t: &dyn Translate, key: &str) -> String {
    t.translate(key, &[])
}

/// The label of a key with `{ count }`.
fn label_count(t: &dyn Translate, key: &str, count: usize) -> String {
    t.translate(key, &[("count", count.to_string())])
}

/// `SESSION_ACTION_LABEL_KEYS`.
fn session_action_label_key(id: SessionMenuActionId) -> &'static str {
    match id {
        SessionMenuActionId::OpenNewTab => "sidebar.openInNewTab",
        SessionMenuActionId::InsertIntoChat => "sidebar.insertIntoChat",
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

/// `SESSION_ACTION_ICONS`.
fn session_action_icon(id: SessionMenuActionId) -> SidebarMenuIcon {
    match id {
        SessionMenuActionId::OpenNewTab => SidebarMenuIcon::OpenNewTab,
        SessionMenuActionId::InsertIntoChat => SidebarMenuIcon::Message,
        SessionMenuActionId::Pin => SidebarMenuIcon::Pin,
        SessionMenuActionId::Unpin => SidebarMenuIcon::PinOff,
        SessionMenuActionId::Rename => SidebarMenuIcon::Pencil,
        SessionMenuActionId::Fork => SidebarMenuIcon::Fork,
        SessionMenuActionId::MarkRead => SidebarMenuIcon::DotOutline,
        SessionMenuActionId::MarkUnread => SidebarMenuIcon::Dot,
        SessionMenuActionId::Archive => SidebarMenuIcon::Archive,
        SessionMenuActionId::Unarchive => SidebarMenuIcon::Restore,
        SessionMenuActionId::Delete => SidebarMenuIcon::Trash,
    }
}

/// What selecting an item does (the source's `onSelect`).
#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    /// A session row's action; Delete asks first unless Shift was held.
    RunSession(SessionMenuActionId),
    PinProject(bool),
    RenameProject,
    ResetProjectName,
    OpenInFiles,
    OpenInNewTab,
    OpenInFileManager,
    Move {
        anchor_key: String,
        position: ProjectMovePosition,
    },
    /// This project open, every other one closed.
    CollapseOthers,
    /// Every group open.
    ExpandAll,
    ArchiveOlder,
    ArchiveAll,
    ViewArchived,
    /// Turns the menu into the delete question (the menu stays open).
    AskDeleteProject,
    RestoreAll,
    SetAllExpanded(bool),
    AskDeleteArchived(ArchiveDeleteScope),
    PickUpload(UploadKind),
    /// A disabled item: nothing to run.
    None,
}

/// `SidebarMenuEntry`.
#[derive(Clone, Debug, PartialEq)]
pub enum SidebarMenuEntry {
    Item(SidebarMenuItem),
    Separator { id: String },
}

/// A menu item as `SidebarMenuItem` takes it, its icon named.
#[derive(Clone, Debug, PartialEq)]
pub struct SidebarMenuItem {
    pub id: String,
    pub label: String,
    pub icon: SidebarMenuIcon,
    pub shortcut: Option<String>,
    pub danger: bool,
    pub disabled: bool,
    pub disabled_reason: Option<String>,
    pub action: MenuAction,
}

impl SidebarMenuEntry {
    fn item(
        id: &str,
        label: String,
        icon: SidebarMenuIcon,
        action: MenuAction,
    ) -> SidebarMenuEntry {
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: id.to_string(),
            label,
            icon,
            shortcut: None,
            danger: false,
            disabled: false,
            disabled_reason: None,
            action,
        })
    }
}

/// `sessionMenuItems()`: a session row's menu (`session_menu_entries()`), labelled.
/// Delete asks first (its "…"), unless Shift was held: the host is told through
/// `MenuAction::RunSession`.
pub fn session_menu_items(
    context: SessionRowContext,
    status: SidebarFamilyStatus,
    t: &dyn Translate,
) -> Vec<SidebarMenuEntry> {
    session_menu_entries(context, status)
        .into_iter()
        .enumerate()
        .map(|(index, entry)| match entry {
            crate::lib::sidebar_actions::SessionMenuEntry::Separator => SidebarMenuEntry::Separator {
                id: format!("separator-{}", index),
            },
            crate::lib::sidebar_actions::SessionMenuEntry::Action {
                id,
                shortcut,
                disabled_running,
            } => {
                let text = label(t, session_action_label_key(id));
                let danger = id == SessionMenuActionId::Delete;
                SidebarMenuEntry::Item(SidebarMenuItem {
                    id: id.as_str().to_string(),
                    // Delete asks first: the label says so.
                    label: if danger {
                        format!("{}…", text)
                    } else {
                        text
                    },
                    icon: session_action_icon(id),
                    shortcut: Some(shortcut.to_string()),
                    danger,
                    disabled: disabled_running,
                    disabled_reason: if disabled_running {
                        Some(label(t, "sidebar.cannotArchiveRunning"))
                    } else {
                        None
                    },
                    action: MenuAction::RunSession(id),
                })
            }
        })
        .collect()
}

/// `GroupMenuInput`.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupMenuInput {
    pub project: SidebarProject,
    /// Every project as the tree has them now, top to bottom: the moves and the fold
    /// items read them.
    pub projects: Vec<SidebarProject>,
    /// The group expansion the tree shows (the saved choices over the groups kept open).
    pub group_expansion: Vec<(String, bool)>,
    /// Its families "Archive sessions older than 7 days" would archive.
    pub older_count: usize,
    /// Its families "Archive all sessions" would archive: every live one of the project,
    /// pinned, running, unread and selected ones aside.
    pub all_count: usize,
    /// Its families in the archive.
    pub archived_count: usize,
    /// Its families "Delete all sessions…" would delete.
    pub deletable_count: usize,
    /// The OS file manager item's label; `None` where the server cannot open one for
    /// this browser.
    pub file_manager_label: Option<String>,
}

/// `groupMenuItems()`: a project group's ⋯ menu, in three groups by what they act on: the
/// project itself, its place in the list (Move up/down within its band, disabled at the
/// band's edge; the fold items disabled when the groups already are so), its sessions
/// (Delete all last, in red).
pub fn group_menu_items(input: &GroupMenuInput, t: &dyn Translate) -> Vec<SidebarMenuEntry> {
    let project = &input.project;
    let up = adjacent_project_move(&input.projects, &project.key, ProjectMoveDirection::Up);
    let down = adjacent_project_move(&input.projects, &project.key, ProjectMoveDirection::Down);
    let mut entries: Vec<SidebarMenuEntry> = Vec::new();
    entries.push(SidebarMenuEntry::item(
        "pin-project",
        label(
            t,
            if project.pinned {
                "sidebar.unpinProject"
            } else {
                "sidebar.pinProject"
            },
        ),
        if project.pinned {
            SidebarMenuIcon::PinOff
        } else {
            SidebarMenuIcon::Pin
        },
        MenuAction::PinProject(!project.pinned),
    ));
    for id in project_name_menu_entries(project.custom_name.as_deref()) {
        match id {
            ProjectNameActionId::RenameProject => entries.push(SidebarMenuEntry::item(
                "rename-project",
                label(t, "sidebar.renameProject"),
                SidebarMenuIcon::Pencil,
                MenuAction::RenameProject,
            )),
            ProjectNameActionId::ResetProjectName => entries.push(SidebarMenuEntry::item(
                "reset-project-name",
                label(t, "sidebar.resetProjectName"),
                SidebarMenuIcon::Restore,
                MenuAction::ResetProjectName,
            )),
        }
    }
    entries.push(SidebarMenuEntry::item(
        "open-in-files",
        label(t, "sidebar.openInFilesTab"),
        SidebarMenuIcon::Folder,
        MenuAction::OpenInFiles,
    ));
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "open-new-tab".to_string(),
        label: label(t, "sidebar.openInNewTab"),
        icon: SidebarMenuIcon::OpenNewTab,
        shortcut: Some("T".to_string()),
        danger: false,
        disabled: false,
        disabled_reason: None,
        action: MenuAction::OpenInNewTab,
    }));
    if let Some(label_text) = input.file_manager_label.clone() {
        entries.push(SidebarMenuEntry::item(
            "open-in-file-manager",
            label_text,
            SidebarMenuIcon::FolderOpen,
            MenuAction::OpenInFileManager,
        ));
    }
    entries.push(SidebarMenuEntry::Separator {
        id: "separator-layout".to_string(),
    });
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "move-up".to_string(),
        label: label(t, "sidebar.moveProjectUp"),
        icon: SidebarMenuIcon::ChevronUp,
        shortcut: None,
        danger: false,
        disabled: up.is_none(),
        disabled_reason: None,
        action: match up {
            Some(up) => MenuAction::Move {
                anchor_key: up.anchor_key,
                position: up.position,
            },
            None => MenuAction::None,
        },
    }));
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "move-down".to_string(),
        label: label(t, "sidebar.moveProjectDown"),
        icon: SidebarMenuIcon::ChevronDown,
        shortcut: None,
        danger: false,
        disabled: down.is_none(),
        disabled_reason: None,
        action: match down {
            Some(down) => MenuAction::Move {
                anchor_key: down.anchor_key,
                position: down.position,
            },
            None => MenuAction::None,
        },
    }));
    // This project open, every other one closed.
    let collapse_others_done = input.projects.iter().all(|other| {
        is_group_expanded(other, &input.group_expansion) == (other.key == project.key)
    });
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "collapse-others".to_string(),
        label: label(t, "sidebar.collapseOtherGroups"),
        icon: SidebarMenuIcon::Chevron,
        shortcut: None,
        danger: false,
        disabled: collapse_others_done,
        disabled_reason: None,
        action: MenuAction::CollapseOthers,
    }));
    let all_expanded = input
        .projects
        .iter()
        .all(|other| is_group_expanded(other, &input.group_expansion));
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "expand-all".to_string(),
        label: label(t, "sidebar.expandAllGroups"),
        icon: SidebarMenuIcon::ChevronDown,
        shortcut: None,
        danger: false,
        disabled: all_expanded,
        disabled_reason: None,
        action: MenuAction::ExpandAll,
    }));
    entries.push(SidebarMenuEntry::Separator {
        id: "separator-sessions".to_string(),
    });
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "archive-older".to_string(),
        label: label_count(t, "sidebar.archiveOlderThanWeek", input.older_count),
        icon: SidebarMenuIcon::Archive,
        shortcut: None,
        danger: false,
        disabled: input.older_count == 0,
        disabled_reason: None,
        action: MenuAction::ArchiveOlder,
    }));
    // The project's last sessions: archiving them all is what takes its group out of the
    // list (an unpinned group without live sessions is not shown).
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "archive-all".to_string(),
        label: label_count(t, "sidebar.archiveAllSessions", input.all_count),
        icon: SidebarMenuIcon::Archive,
        shortcut: None,
        danger: false,
        disabled: input.all_count == 0,
        disabled_reason: None,
        action: MenuAction::ArchiveAll,
    }));
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "view-archived".to_string(),
        label: label_count(t, "sidebar.viewArchived", input.archived_count),
        icon: SidebarMenuIcon::Archive,
        shortcut: None,
        danger: false,
        disabled: input.archived_count == 0,
        disabled_reason: None,
        action: MenuAction::ViewArchived,
    }));
    entries.push(SidebarMenuEntry::Item(SidebarMenuItem {
        id: "delete-all".to_string(),
        label: label_count(t, "sidebar.deleteProjectSessions", input.deletable_count),
        icon: SidebarMenuIcon::Trash,
        shortcut: None,
        danger: true,
        disabled: input.deletable_count == 0,
        disabled_reason: None,
        action: MenuAction::AskDeleteProject,
    }));
    entries
}

/// `archiveGroupMenuItems()`: an archive project header's ⋯ — Restore all, Delete all…
/// (`count` archived families).
pub fn archive_group_menu_items(count: usize, t: &dyn Translate) -> Vec<SidebarMenuEntry> {
    vec![
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "restore-all".to_string(),
            label: label_count(t, "sidebar.restoreAllArchived", count),
            icon: SidebarMenuIcon::Restore,
            shortcut: None,
            danger: false,
            disabled: count == 0,
            disabled_reason: None,
            action: MenuAction::RestoreAll,
        }),
        SidebarMenuEntry::Separator {
            id: "separator-delete".to_string(),
        },
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "delete-all".to_string(),
            label: label_count(t, "sidebar.deleteAllArchived", count),
            icon: SidebarMenuIcon::Trash,
            shortcut: None,
            danger: true,
            disabled: count == 0,
            disabled_reason: None,
            action: MenuAction::AskDeleteArchived(ArchiveDeleteScope::All),
        }),
    ]
}

/// The archive bar's deletes: every archived session, or those archived over 30 days ago.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// `ArchiveMenuInput`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArchiveMenuInput {
    /// The archive's projects, and how many of them are folded.
    pub group_count: usize,
    pub folded_count: usize,
    /// Archived families, and those archived over 30 days ago.
    pub all_count: usize,
    pub old_count: usize,
}

/// `archiveMenuItems()`: the archive bar's ⋯ — fold or unfold every project, Restore all,
/// the two deletes.
pub fn archive_menu_items(input: ArchiveMenuInput, t: &dyn Translate) -> Vec<SidebarMenuEntry> {
    vec![
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "collapse-all".to_string(),
            label: label(t, "sidebar.collapseAllGroups"),
            icon: SidebarMenuIcon::Chevron,
            shortcut: None,
            danger: false,
            disabled: input.folded_count == input.group_count,
            disabled_reason: None,
            action: MenuAction::SetAllExpanded(false),
        }),
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "expand-all".to_string(),
            label: label(t, "sidebar.expandAllGroups"),
            icon: SidebarMenuIcon::ChevronDown,
            shortcut: None,
            danger: false,
            disabled: input.folded_count == 0,
            disabled_reason: None,
            action: MenuAction::SetAllExpanded(true),
        }),
        SidebarMenuEntry::Separator {
            id: "separator-sessions".to_string(),
        },
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "restore-all".to_string(),
            label: label_count(t, "sidebar.restoreAllArchived", input.all_count),
            icon: SidebarMenuIcon::Restore,
            shortcut: None,
            danger: false,
            disabled: input.all_count == 0,
            disabled_reason: None,
            action: MenuAction::RestoreAll,
        }),
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "delete-old".to_string(),
            label: label_count(t, "sidebar.deleteOldArchived", input.old_count),
            icon: SidebarMenuIcon::Trash,
            shortcut: None,
            danger: true,
            disabled: input.old_count == 0,
            disabled_reason: None,
            action: MenuAction::AskDeleteArchived(ArchiveDeleteScope::Old),
        }),
        SidebarMenuEntry::Item(SidebarMenuItem {
            id: "delete-all".to_string(),
            label: label_count(t, "sidebar.deleteAllArchived", input.all_count),
            icon: SidebarMenuIcon::Trash,
            shortcut: None,
            danger: true,
            disabled: input.all_count == 0,
            disabled_reason: None,
            action: MenuAction::AskDeleteArchived(ArchiveDeleteScope::All),
        }),
    ]
}

/// What the Upload key's items pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadKind {
    Files,
    Folder,
}

/// `uploadMenuItems()`: the files' Upload key — files, or a folder with its subfolders.
pub fn upload_menu_items(t: &dyn Translate) -> Vec<SidebarMenuEntry> {
    vec![
        SidebarMenuEntry::item(
            "upload-files",
            label(t, "sidebar.uploadFiles"),
            SidebarMenuIcon::File,
            MenuAction::PickUpload(UploadKind::Files),
        ),
        SidebarMenuEntry::item(
            "upload-folder",
            label(t, "sidebar.uploadFolder"),
            SidebarMenuIcon::Folder,
            MenuAction::PickUpload(UploadKind::Folder),
        ),
    ]
}

/// What a menu's delete question says; `count` is what Delete would delete now.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteQuestion {
    pub heading: String,
    /// The heading's tooltip: the project's path.
    pub heading_title: Option<String>,
    pub notes: Vec<String>,
    pub count: usize,
}

/// `projectDeleteQuestion()`: a project's "Delete all sessions…" — what goes, and how many
/// families are kept because they run or wait for input (`deletable`, familiesToDelete()).
pub fn project_delete_question(
    name: &str,
    root: &str,
    deletable_ids: usize,
    running: usize,
    t: &dyn Translate,
) -> DeleteQuestion {
    let mut notes = vec![label(t, "sidebar.deleteProjectSessionsMessage")];
    if running > 0 {
        notes.push(label_count(t, "sidebar.deleteProjectSessionsRunning", running));
    }
    DeleteQuestion {
        heading: t.translate(
            "sidebar.deleteProjectSessionsHeading",
            &[("name", name.to_string())],
        ),
        heading_title: Some(root.to_string()),
        notes,
        count: deletable_ids,
    }
}

/// Which archived families a delete question is about: a project header's Delete all…
/// (`Project`), or the bar's two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveDeleteTarget {
    Scope(ArchiveDeleteScope),
    Project { project_key: String },
}

/// `archiveDeleteQuestion()`: the archive's deletes — a project header's Delete all…
/// (`project`), or the bar's two (`scope`); `count` archived families. An archived family
/// never runs, so nothing is kept back.
pub fn archive_delete_question(
    target: &ArchiveDeleteTarget,
    project: Option<(&str, &str)>,
    count: usize,
    t: &dyn Translate,
) -> DeleteQuestion {
    let heading = match project {
        Some((name, _)) => t.translate(
            "sidebar.deleteArchivedInProjectHeading",
            &[("name", name.to_string())],
        ),
        None => {
            let old = matches!(target, ArchiveDeleteTarget::Scope(ArchiveDeleteScope::Old));
            label(
                t,
                if old {
                    "sidebar.deleteOldArchivedHeading"
                } else {
                    "sidebar.deleteAllArchivedHeading"
                },
            )
        }
    };
    DeleteQuestion {
        heading,
        heading_title: project.map(|(_, root)| root.to_string()),
        notes: vec![label(t, "sidebar.deleteArchivedMessage")],
        count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `t` that returns the key and its parameters, so the tests read the labels.
    struct EchoTranslate;

    impl Translate for EchoTranslate {
        fn translate(&self, key: &str, params: &[(&str, String)]) -> String {
            if params.is_empty() {
                return key.to_string();
            }
            let rendered: Vec<String> = params
                .iter()
                .map(|(name, value)| format!("{}={}", name, value))
                .collect();
            format!("{} {}", key, rendered.join(","))
        }
    }

    fn item(entry: &SidebarMenuEntry) -> &SidebarMenuItem {
        match entry {
            SidebarMenuEntry::Item(item) => item,
            SidebarMenuEntry::Separator { .. } => panic!("expected an item"),
        }
    }

    fn ids(entries: &[SidebarMenuEntry]) -> Vec<String> {
        entries
            .iter()
            .map(|entry| match entry {
                SidebarMenuEntry::Item(item) => item.id.clone(),
                SidebarMenuEntry::Separator { id } => format!("#{}", id),
            })
            .collect()
    }

    fn project(key: &str, pinned: bool, current: bool, custom_name: Option<&str>) -> SidebarProject {
        SidebarProject {
            key: key.to_string(),
            root: format!("/src/{}", key.trim_start_matches('/')),
            name: key.trim_start_matches('/').to_string(),
            custom_name: custom_name.map(|name| name.to_string()),
            pinned,
            current,
        }
    }

    #[test]
    fn a_session_menu_is_the_action_list_labelled() {
        let entries = session_menu_items(
            SessionRowContext::Group,
            SidebarFamilyStatus::default(),
            &EchoTranslate,
        );
        assert_eq!(
            ids(&entries),
            vec![
                "pin",
                "rename",
                "fork",
                "mark-unread",
                "archive",
                "insert-into-chat",
                "open-new-tab",
                "#separator-7",
                "delete",
            ]
        );
        let pin = item(&entries[0]);
        assert_eq!(pin.label, "sidebar.pin");
        assert_eq!(pin.icon, SidebarMenuIcon::Pin);
        assert_eq!(pin.shortcut.as_deref(), Some("P"));
        assert_eq!(pin.action, MenuAction::RunSession(SessionMenuActionId::Pin));
        // Delete asks first, is red, and sits last.
        let delete = item(&entries[8]);
        assert_eq!(delete.label, "sidebar.delete…");
        assert!(delete.danger);
        assert_eq!(delete.icon, SidebarMenuIcon::Trash);
        // A transient session gets no items at all.
        let transient = session_menu_items(
            SessionRowContext::Group,
            SidebarFamilyStatus {
                transient: true,
                ..SidebarFamilyStatus::default()
            },
            &EchoTranslate,
        );
        assert!(transient.is_empty());
    }

    #[test]
    fn a_running_family_says_why_archive_waits() {
        let entries = session_menu_items(
            SessionRowContext::Group,
            SidebarFamilyStatus {
                running: true,
                ..SidebarFamilyStatus::default()
            },
            &EchoTranslate,
        );
        let archive = item(&entries[4]);
        assert!(archive.disabled);
        assert_eq!(
            archive.disabled_reason.as_deref(),
            Some("sidebar.cannotArchiveRunning")
        );
        assert_eq!(item(&entries[0]).disabled_reason, None);
    }

    #[test]
    fn the_archive_view_restores_with_pin() {
        let entries = session_menu_items(
            SessionRowContext::Archive,
            SidebarFamilyStatus::default(),
            &EchoTranslate,
        );
        assert_eq!(
            ids(&entries),
            vec![
                "unarchive",
                "pin",
                "rename",
                "fork",
                "insert-into-chat",
                "open-new-tab",
                "#separator-6",
                "delete",
            ]
        );
        assert_eq!(item(&entries[0]).icon, SidebarMenuIcon::Restore);
    }

    fn group_input(project: SidebarProject, projects: Vec<SidebarProject>) -> GroupMenuInput {
        GroupMenuInput {
            project,
            projects,
            group_expansion: Vec::new(),
            older_count: 2,
            all_count: 3,
            archived_count: 1,
            deletable_count: 4,
            file_manager_label: Some("Reveal in Finder".to_string()),
        }
    }

    #[test]
    fn a_group_menu_offers_the_project_its_place_and_its_sessions() {
        let projects = vec![
            project("/pin", true, false, None),
            project("/a", false, true, None),
            project("/b", false, false, Some("Work")),
        ];
        let entries = group_menu_items(&group_input(projects[2].clone(), projects.clone()), &EchoTranslate);
        assert_eq!(
            ids(&entries),
            vec![
                "pin-project",
                "rename-project",
                "reset-project-name",
                "open-in-files",
                "open-new-tab",
                "open-in-file-manager",
                "#separator-layout",
                "move-up",
                "move-down",
                "collapse-others",
                "expand-all",
                "#separator-sessions",
                "archive-older",
                "archive-all",
                "view-archived",
                "delete-all",
            ]
        );
        // "/b" is the last of its band: Move down is disabled.
        assert!(item(&entries[8]).disabled);
        assert!(!item(&entries[7]).disabled);
        // The counts are labels.
        assert_eq!(item(&entries[12]).label, "sidebar.archiveOlderThanWeek count=2");
        assert_eq!(item(&entries[15]).label, "sidebar.deleteProjectSessions count=4");
        assert!(item(&entries[15]).danger);
        assert_eq!(item(&entries[15]).action, MenuAction::AskDeleteProject);
        // "/b" is not expanded while "/pin" and "/a" are: collapsing the others would
        // change something, so both fold items are offered.
        assert!(!item(&entries[9]).disabled);
        assert!(!item(&entries[10]).disabled);
        // Unpin for a pinned project.
        let pinned = group_menu_items(&group_input(projects[0].clone(), projects.clone()), &EchoTranslate);
        assert_eq!(item(&pinned[0]).label, "sidebar.unpinProject");
        assert_eq!(item(&pinned[0]).icon, SidebarMenuIcon::PinOff);
        assert_eq!(item(&pinned[0]).action, MenuAction::PinProject(false));
        assert_eq!(
            item(&pinned[0]).id,
            "pin-project"
        );
    }

    #[test]
    fn a_group_menu_without_a_file_manager_item_has_no_such_row() {
        let mut input = group_input(project("/a", false, true, None), vec![project("/a", false, true, None)]);
        input.file_manager_label = None;
        input.older_count = 0;
        let entries = group_menu_items(&input, &EchoTranslate);
        assert!(!ids(&entries).contains(&"open-in-file-manager".to_string()));
        // No sessions older than a week: nothing to archive.
        let older = entries
            .iter()
            .find(|entry| matches!(entry, SidebarMenuEntry::Item(item) if item.id == "archive-older"))
            .unwrap();
        assert!(item(older).disabled);
    }

    #[test]
    fn the_fold_items_are_disabled_once_the_groups_are_so() {
        let projects = vec![project("/a", false, true, None), project("/b", false, false, None)];
        let input = group_input(projects[0].clone(), projects.clone());
        // "/a" current: only it is open, which is what Collapse others would do.
        let entries = group_menu_items(&input, &EchoTranslate);
        let collapse = entries
            .iter()
            .find(|entry| matches!(entry, SidebarMenuEntry::Item(item) if item.id == "collapse-others"))
            .unwrap();
        assert!(item(collapse).disabled);
        assert_eq!(item(collapse).action, MenuAction::CollapseOthers);
        // Both open: Collapse others is offered and Expand all is done.
        let mut open = input.clone();
        open.group_expansion = vec![("/b".to_string(), true)];
        let entries = group_menu_items(&open, &EchoTranslate);
        let find = |id: &str| {
            entries
                .iter()
                .find(|entry| matches!(entry, SidebarMenuEntry::Item(item) if item.id == id))
                .unwrap()
        };
        assert!(!item(find("collapse-others")).disabled);
        assert!(item(find("expand-all")).disabled);
        assert_eq!(item(find("expand-all")).action, MenuAction::ExpandAll);
    }

    #[test]
    fn an_archive_group_header_restores_or_deletes() {
        let entries = archive_group_menu_items(3, &EchoTranslate);
        assert_eq!(
            ids(&entries),
            vec!["restore-all", "#separator-delete", "delete-all"]
        );
        assert_eq!(item(&entries[0]).label, "sidebar.restoreAllArchived count=3");
        assert!(!item(&entries[0]).disabled);
        assert_eq!(
            item(&entries[2]).action,
            MenuAction::AskDeleteArchived(ArchiveDeleteScope::All)
        );
        // An empty project cannot be restored or deleted.
        let empty = archive_group_menu_items(0, &EchoTranslate);
        assert!(item(&empty[0]).disabled);
        assert!(item(&empty[2]).disabled);
    }

    #[test]
    fn the_archive_bars_menu_folds_restores_and_deletes() {
        let entries = archive_menu_items(
            ArchiveMenuInput {
                group_count: 3,
                folded_count: 0,
                all_count: 5,
                old_count: 2,
            },
            &EchoTranslate,
        );
        assert_eq!(
            ids(&entries),
            vec![
                "collapse-all",
                "expand-all",
                "#separator-sessions",
                "restore-all",
                "delete-old",
                "delete-all"
            ]
        );
        // Nothing is folded yet: Expand all is disabled, Collapse all is not.
        assert!(!item(&entries[0]).disabled);
        assert!(item(&entries[1]).disabled);
        assert_eq!(item(&entries[0]).action, MenuAction::SetAllExpanded(false));
        assert_eq!(item(&entries[4]).label, "sidebar.deleteOldArchived count=2");
        assert_eq!(
            item(&entries[4]).action,
            MenuAction::AskDeleteArchived(ArchiveDeleteScope::Old)
        );
        assert!(item(&entries[4]).danger);
        // Everything folded: Collapse all is done.
        let folded = archive_menu_items(
            ArchiveMenuInput {
                group_count: 3,
                folded_count: 3,
                all_count: 0,
                old_count: 0,
            },
            &EchoTranslate,
        );
        assert!(item(&folded[0]).disabled);
        assert!(!item(&folded[1]).disabled);
        assert!(item(&folded[3]).disabled);
    }

    #[test]
    fn the_upload_key_picks_files_or_a_folder() {
        let entries = upload_menu_items(&EchoTranslate);
        assert_eq!(ids(&entries), vec!["upload-files", "upload-folder"]);
        assert_eq!(item(&entries[0]).action, MenuAction::PickUpload(UploadKind::Files));
        assert_eq!(item(&entries[1]).action, MenuAction::PickUpload(UploadKind::Folder));
        assert_eq!(item(&entries[0]).icon, SidebarMenuIcon::File);
        assert_eq!(item(&entries[1]).icon, SidebarMenuIcon::Folder);
    }

    #[test]
    fn a_project_delete_question_counts_and_notes_the_running_families() {
        let question = project_delete_question("Work", "/src/work", 3, 2, &EchoTranslate);
        assert_eq!(
            question.heading,
            "sidebar.deleteProjectSessionsHeading name=Work"
        );
        assert_eq!(question.heading_title.as_deref(), Some("/src/work"));
        assert_eq!(question.count, 3);
        assert_eq!(
            question.notes,
            vec![
                "sidebar.deleteProjectSessionsMessage".to_string(),
                "sidebar.deleteProjectSessionsRunning count=2".to_string()
            ]
        );
        // Nothing runs: no note.
        let calm = project_delete_question("Work", "/src/work", 3, 0, &EchoTranslate);
        assert_eq!(
            calm.notes,
            vec!["sidebar.deleteProjectSessionsMessage".to_string()]
        );
    }

    #[test]
    fn an_archive_delete_question_names_the_project_or_the_scope() {
        let project = archive_delete_question(
            &ArchiveDeleteTarget::Project {
                project_key: "/src/work".to_string(),
            },
            Some(("Work", "/src/work")),
            2,
            &EchoTranslate,
        );
        assert_eq!(
            project.heading,
            "sidebar.deleteArchivedInProjectHeading name=Work"
        );
        assert_eq!(project.heading_title.as_deref(), Some("/src/work"));
        assert_eq!(project.count, 2);
        assert_eq!(
            project.notes,
            vec!["sidebar.deleteArchivedMessage".to_string()]
        );
        // The bar's two: old and all.
        let old = archive_delete_question(
            &ArchiveDeleteTarget::Scope(ArchiveDeleteScope::Old),
            None,
            1,
            &EchoTranslate,
        );
        assert_eq!(old.heading, "sidebar.deleteOldArchivedHeading");
        assert_eq!(old.heading_title, None);
        let all = archive_delete_question(
            &ArchiveDeleteTarget::Scope(ArchiveDeleteScope::All),
            None,
            4,
            &EchoTranslate,
        );
        assert_eq!(all.heading, "sidebar.deleteAllArchivedHeading");
        assert_eq!(all.count, 4);
    }
}
