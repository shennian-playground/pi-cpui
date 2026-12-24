//! Translated from pi-web lib/session-tree.ts (row sizes and limits).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SidebarLayout {
    Desktop,
    Mobile,
}

/// The sidebar's two row sizes, app/globals.css's --row-height and
/// --row-height-compact ("mobile" is the touch layout).
pub fn row_sizes(layout: SidebarLayout) -> (i32, i32) {
    match layout {
        SidebarLayout::Desktop => (28, 24),
        SidebarLayout::Mobile => (44, 36),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SidebarRowKind {
    PinnedHeader,
    Session,
    PinnedMore,
    Group,
    GroupMore,
    GroupEmpty,
    RecentHeader,
    Spacer,
    FooterOpen,
    FooterArchived,
    ArchiveGroup,
}

/// Per-kind row heights: one rhythm. "Show more" rows are compact,
/// spacers are 8, everything else is regular.
pub fn row_height(layout: SidebarLayout, kind: SidebarRowKind) -> i32 {
    let (regular, compact) = row_sizes(layout);
    match kind {
        SidebarRowKind::PinnedMore | SidebarRowKind::GroupMore => compact,
        SidebarRowKind::Spacer => 8,
        _ => regular,
    }
}

pub const GROUP_VISIBLE_LIMIT: usize = 6;
pub const PINNED_VISIBLE_LIMIT: usize = 8;
/// How many more families each "show more" click reveals.
pub const SHOW_MORE_STEP: usize = 20;
/// `moreShown` entry for the pinned section's "show more".
pub const PINNED_MORE_KEY: &str = "pinned";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_heights_match_source() {
        assert_eq!(row_height(SidebarLayout::Desktop, SidebarRowKind::Session), 28);
        assert_eq!(row_height(SidebarLayout::Desktop, SidebarRowKind::GroupMore), 24);
        assert_eq!(row_height(SidebarLayout::Mobile, SidebarRowKind::Session), 44);
        assert_eq!(row_height(SidebarLayout::Mobile, SidebarRowKind::PinnedMore), 36);
        assert_eq!(row_height(SidebarLayout::Mobile, SidebarRowKind::Spacer), 8);
    }

    #[test]
    fn limits_match_source() {
        assert_eq!(GROUP_VISIBLE_LIMIT, 6);
        assert_eq!(PINNED_VISIBLE_LIMIT, 8);
        assert_eq!(SHOW_MORE_STEP, 20);
    }
}

/// `RecentSection`: the recent list's date sections, oldest last.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecentSection {
    Today,
    Yesterday,
    Week,
    Earlier,
}

impl RecentSection {
    pub fn as_str(self) -> &'static str {
        match self {
            RecentSection::Today => "today",
            RecentSection::Yesterday => "yesterday",
            RecentSection::Week => "week",
            RecentSection::Earlier => "earlier",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "today" => Some(RecentSection::Today),
            "yesterday" => Some(RecentSection::Yesterday),
            "week" => Some(RecentSection::Week),
            "earlier" => Some(RecentSection::Earlier),
            _ => None,
        }
    }
}

/// `RECENT_SECTIONS`.
pub const RECENT_SECTIONS: [RecentSection; 4] = [
    RecentSection::Today,
    RecentSection::Yesterday,
    RecentSection::Week,
    RecentSection::Earlier,
];

/// `SidebarListMode`: the session list's two shapes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

/// `SidebarProject`: a project as the sidebar shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarProject {
    pub key: String,
    pub root: String,
    pub name: String,
    pub custom_name: Option<String>,
    pub pinned: bool,
    pub current: bool,
}

/// `SidebarFamilyStatus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SidebarFamilyStatus {
    pub running: bool,
    pub awaiting: bool,
    pub unread: bool,
    pub selected: bool,
    pub transient: bool,
}

/// Where a session row is: the pinned section, its project's group, the recent list, the
/// archive view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionRowContext {
    Pinned,
    Group,
    Recent,
    Archive,
}

/// `isGroupExpanded()`: an explicit choice wins; otherwise a group is open while its
/// project is current or pinned.
pub fn is_group_expanded(project: &SidebarProject, group_expansion: &[(String, bool)]) -> bool {
    if let Some((_, choice)) = group_expansion.iter().find(|(key, _)| *key == project.key) {
        return *choice;
    }
    project.current || project.pinned
}

/// A group menu's Move up / Move down: which key to move next to, and on which side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectMove {
    pub anchor_key: String,
    pub position: crate::lib::session_ui_state_shared::ProjectMovePosition,
}

/// `adjacentProjectMove()`: Move up / Move down in a group's menu — the move that swaps
/// `key` with its neighbour in its band (`projects` in group order). `None` at the band's
/// edge.
pub fn adjacent_project_move(
    projects: &[SidebarProject],
    key: &str,
    direction: ProjectMoveDirection,
) -> Option<ProjectMove> {
    use crate::lib::session_ui_state_shared::ProjectMovePosition;
    let project = projects.iter().find(|item| item.key == key)?;
    let band: Vec<&SidebarProject> = projects
        .iter()
        .filter(|item| item.pinned == project.pinned)
        .collect();
    let index = band.iter().position(|item| item.key == key)?;
    let neighbour = match direction {
        ProjectMoveDirection::Up => index.checked_sub(1).and_then(|index| band.get(index)),
        ProjectMoveDirection::Down => band.get(index + 1),
    }?;
    Some(ProjectMove {
        anchor_key: neighbour.key.clone(),
        position: match direction {
            ProjectMoveDirection::Up => ProjectMovePosition::Before,
            ProjectMoveDirection::Down => ProjectMovePosition::After,
        },
    })
}

/// The direction of a group menu's move item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectMoveDirection {
    Up,
    Down,
}

#[cfg(test)]
mod tree_project_tests {
    use super::*;

    fn project(key: &str, pinned: bool, current: bool) -> SidebarProject {
        SidebarProject {
            key: key.to_string(),
            root: key.to_string(),
            name: key.to_string(),
            custom_name: None,
            pinned,
            current,
        }
    }

    #[test]
    fn a_group_is_open_by_default_when_current_or_pinned() {
        let saved: Vec<(String, bool)> = Vec::new();
        assert!(is_group_expanded(&project("/cur", false, true), &saved));
        assert!(is_group_expanded(&project("/pin", true, false), &saved));
        assert!(!is_group_expanded(&project("/other", false, false), &saved));
        // An explicit choice wins, both ways.
        let choices = vec![("/cur".to_string(), false), ("/other".to_string(), true)];
        assert!(!is_group_expanded(&project("/cur", false, true), &choices));
        assert!(is_group_expanded(&project("/other", false, false), &choices));
    }

    #[test]
    fn a_move_swaps_within_the_band_only() {
        let projects = vec![
            project("/pin1", true, false),
            project("/pin2", true, false),
            project("/a", false, true),
            project("/b", false, false),
        ];
        // Up from the second pinned project goes before the first.
        let up = adjacent_project_move(&projects, "/pin2", ProjectMoveDirection::Up).unwrap();
        assert_eq!(up.anchor_key, "/pin1");
        assert_eq!(
            up.position,
            crate::lib::session_ui_state_shared::ProjectMovePosition::Before
        );
        // Down from the first unpinned goes after the second.
        let down = adjacent_project_move(&projects, "/a", ProjectMoveDirection::Down).unwrap();
        assert_eq!(down.anchor_key, "/b");
        assert_eq!(
            down.position,
            crate::lib::session_ui_state_shared::ProjectMovePosition::After
        );
        // The band's edges have no move, and a key never crosses bands.
        assert!(adjacent_project_move(&projects, "/pin1", ProjectMoveDirection::Up).is_none());
        assert!(adjacent_project_move(&projects, "/b", ProjectMoveDirection::Down).is_none());
        assert!(adjacent_project_move(&projects, "/pin2", ProjectMoveDirection::Down).is_none());
        assert!(adjacent_project_move(&projects, "/nope", ProjectMoveDirection::Up).is_none());
        assert!(adjacent_project_move(&[], "/a", ProjectMoveDirection::Up).is_none());
    }

    #[test]
    fn the_recent_sections_have_their_source_names() {
        assert_eq!(RECENT_SECTIONS.len(), 4);
        assert_eq!(RecentSection::Today.as_str(), "today");
        assert_eq!(RecentSection::from_str("earlier"), Some(RecentSection::Earlier));
        assert_eq!(RecentSection::from_str("later"), None);
        assert_eq!(SidebarListMode::Recent.as_str(), "recent");
    }
}
