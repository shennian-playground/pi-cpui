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

impl Default for SidebarListMode {
    fn default() -> Self {
        SidebarListMode::Projects
    }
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

// ---------------------------------------------------------------------------
// The tree model
// ---------------------------------------------------------------------------

use crate::lib::session_family::{list_session_families, SessionFamily, SessionInfo};
use crate::lib::session_timing::parse_timestamp;
use crate::lib::session_ui_state_shared::{
    stored_project_name, SessionUiFamilyState, SessionUiState, ProjectMovePosition,
};
use crate::lib::workspace_memory::workspace_key_of;

/// `{ key: string; root: string }`: the project the current session is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrentProject {
    pub key: String,
    pub root: String,
}

/// `RecentListInput`: what the recent list needs besides the catalog and the flags.
/// `today` is the start of the viewer's local day, so the sections follow the viewer's
/// calendar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentListInput {
    pub today: f64,
    /// Sections folded to their header.
    pub collapsed: Vec<RecentSection>,
}

/// `SessionTreeInput`.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionTreeInput {
    /// The full catalog (allSessions), subagents included.
    pub sessions: Vec<SessionInfo>,
    pub ui_state: SessionUiState,
    pub running_ids: Vec<String>,
    /// Members parked on an extension's blocking dialog, a subset of `running_ids`.
    pub awaiting_ids: Option<Vec<String>>,
    pub unread_ids: Vec<String>,
    pub selected_session_id: Option<String>,
    /// `projectFor(selectedCwd)`; shown as a group even without sessions.
    pub current_project: Option<CurrentProject>,
    /// Explicit user choices (from prefs) over the groups kept open for the page
    /// (`effective_group_expansion`); see `is_group_expanded`.
    pub group_expansion: Vec<(String, bool)>,
    /// Families revealed beyond the base limit by "show more", per projectKey or
    /// `PINNED_MORE_KEY`.
    pub more_shown: Vec<(String, usize)>,
    pub pinned_collapsed: bool,
    /// `Projects` when omitted.
    pub list_mode: SidebarListMode,
    pub recent: Option<RecentListInput>,
}

impl Default for SessionTreeInput {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            ui_state: crate::lib::session_ui_state_shared::empty_session_ui_state(),
            running_ids: Vec::new(),
            awaiting_ids: None,
            unread_ids: Vec::new(),
            selected_session_id: None,
            current_project: None,
            group_expansion: Vec::new(),
            more_shown: Vec::new(),
            pinned_collapsed: false,
            list_mode: SidebarListMode::Projects,
            recent: None,
        }
    }
}

/// `SidebarRow`: one row of the flat tree. The `key` is what React keys the row by, and
/// what `locate_session_row` answers.
#[derive(Clone, Debug, PartialEq)]
pub enum SidebarRow {
    PinnedHeader {
        key: &'static str,
        count: usize,
        collapsed: bool,
        running: usize,
        awaiting: usize,
        unread: usize,
    },
    Session {
        key: String,
        family: SessionFamily,
        context: SessionRowContext,
        project: SidebarProject,
        status: SidebarFamilyStatus,
    },
    PinnedMore {
        key: &'static str,
        hidden: usize,
        can_show_less: bool,
        next_shown: usize,
    },
    Group {
        key: String,
        project: SidebarProject,
        expanded: bool,
        running: usize,
        awaiting: usize,
        unread: usize,
    },
    GroupMore {
        key: String,
        project_key: String,
        hidden: usize,
        can_show_less: bool,
        next_shown: usize,
    },
    GroupEmpty {
        key: String,
        project: SidebarProject,
    },
    RecentHeader {
        key: String,
        section: RecentSection,
        count: usize,
        collapsed: bool,
        running: usize,
        awaiting: usize,
        unread: usize,
    },
    Spacer {
        key: String,
    },
    FooterOpen {
        key: &'static str,
    },
    FooterArchived {
        key: &'static str,
        count: usize,
    },
    ArchiveGroup {
        key: String,
        project: SidebarProject,
        count: usize,
        expanded: bool,
    },
}

impl SidebarRow {
    /// The row's kind, which its height follows.
    pub fn kind(&self) -> SidebarRowKind {
        match self {
            SidebarRow::PinnedHeader { .. } => SidebarRowKind::PinnedHeader,
            SidebarRow::Session { .. } => SidebarRowKind::Session,
            SidebarRow::PinnedMore { .. } => SidebarRowKind::PinnedMore,
            SidebarRow::Group { .. } => SidebarRowKind::Group,
            SidebarRow::GroupMore { .. } => SidebarRowKind::GroupMore,
            SidebarRow::GroupEmpty { .. } => SidebarRowKind::GroupEmpty,
            SidebarRow::RecentHeader { .. } => SidebarRowKind::RecentHeader,
            SidebarRow::Spacer { .. } => SidebarRowKind::Spacer,
            SidebarRow::FooterOpen { .. } => SidebarRowKind::FooterOpen,
            SidebarRow::FooterArchived { .. } => SidebarRowKind::FooterArchived,
            SidebarRow::ArchiveGroup { .. } => SidebarRowKind::ArchiveGroup,
        }
    }

    pub fn key(&self) -> &str {
        match self {
            SidebarRow::PinnedHeader { key, .. } => key,
            SidebarRow::Session { key, .. } => key,
            SidebarRow::PinnedMore { key, .. } => key,
            SidebarRow::Group { key, .. } => key,
            SidebarRow::GroupMore { key, .. } => key,
            SidebarRow::GroupEmpty { key, .. } => key,
            SidebarRow::RecentHeader { key, .. } => key,
            SidebarRow::Spacer { key } => key,
            SidebarRow::FooterOpen { key } => key,
            SidebarRow::FooterArchived { key, .. } => key,
            SidebarRow::ArchiveGroup { key, .. } => key,
        }
    }

    /// The session row's context, for the rows that are one.
    pub fn session_context(&self) -> Option<SessionRowContext> {
        match self {
            SidebarRow::Session { context, .. } => Some(*context),
            _ => None,
        }
    }

    /// The group header's project, for the rows that belong to a group.
    pub fn project(&self) -> Option<&SidebarProject> {
        match self {
            SidebarRow::Group { project, .. } | SidebarRow::GroupEmpty { project, .. } => Some(project),
            _ => None,
        }
    }
}

/// `UnorderedKeysByBand`: shown projects without a place in `project_order`, per band, top
/// to bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnorderedKeysByBand {
    pub pinned: Vec<String>,
    pub other: Vec<String>,
}

/// `SessionTreeModel`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionTreeModel {
    pub rows: Vec<SidebarRow>,
    /// Projects in group order.
    pub projects: Vec<SidebarProject>,
    /// Archived families across all projects.
    pub archived_count: usize,
    pub unordered_keys_by_band: UnorderedKeysByBand,
    /// Of the unordered ones, the ones the sidebar saves on its own, top to bottom.
    pub project_keys_to_record: Vec<String>,
}

fn ids_has(ids: &[String], id: &str) -> bool {
    ids.iter().any(|other| other == id)
}


/// `Object.hasOwn(state.sessions, rootId)`: a session id such as "constructor" must not
/// resolve to a prototype member (here: an id never matches another id).
fn family_entry<'a>(state: &'a SessionUiState, root_id: &str) -> Option<&'a SessionUiFamilyState> {
    state
        .sessions
        .iter()
        .find(|(id, _)| id == root_id)
        .map(|(_, entry)| entry)
}

/// `finiteNumber()`: a stored timestamp that is a usable number.
fn finite_number(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

/// Time value for ordering: newest first, unparsable dates last.
fn time_of(value: &str) -> f64 {
    parse_timestamp(value).unwrap_or(f64::NEG_INFINITY)
}

/// Descending comparison that is safe for ±Infinity (a - b would give NaN).
fn compare_desc(a: f64, b: f64) -> i8 {
    if a == b {
        0
    } else if a > b {
        -1
    } else {
        1
    }
}

/// `familyIds()`: the root's id, then every member's.
pub fn family_ids(family: &SessionFamily) -> Vec<String> {
    let mut ids = vec![family.root.id.clone()];
    ids.extend(family.subagents.iter().map(|session| session.id.clone()));
    ids
}

fn any_member_in(family: &SessionFamily, ids: &[String]) -> bool {
    if ids.is_empty() {
        return false;
    }
    ids_has(ids, &family.root.id)
        || family
            .subagents
            .iter()
            .any(|session| ids_has(ids, &session.id))
}

fn is_member(family: &SessionFamily, session_id: Option<&str>) -> bool {
    let Some(session_id) = session_id.filter(|id| !id.is_empty()) else {
        return false;
    };
    family.root.id == session_id
        || family
            .subagents
            .iter()
            .any(|session| session.id == session_id)
}

/// The body of `isFamilyArchived()`: `archived_at` set AND no family member running AND
/// (`details_pending` OR `archived_at >= modified`). A summary row carries only stat
/// metadata, so its time is not trusted to un-archive; an unparsable `modified` likewise
/// keeps the family archived.
pub fn archived_flag(
    archived_at: Option<f64>,
    running: bool,
    details_pending: bool,
    modified: Option<f64>,
) -> bool {
    let Some(archived_at) = finite_number(archived_at) else {
        return false;
    };
    if running {
        return false;
    }
    if details_pending {
        return true;
    }
    match modified {
        None => true,
        Some(modified) => archived_at >= modified,
    }
}

/// `isFamilyArchived()`: an archived family returns on its own when the root session gets
/// a newer message or while any member is running.
pub fn is_family_archived(
    family: &SessionFamily,
    state: &SessionUiState,
    running_ids: &[String],
) -> bool {
    let archived_at = family_entry(state, &family.root.id).and_then(|entry| entry.archived_at);
    archived_flag(
        archived_at,
        any_member_in(family, running_ids),
        family.root.details_pending,
        parse_timestamp(&family.root.modified),
    )
}

/// `isFamilyPinned()`: `pinnedAt` set AND not archived.
pub fn is_family_pinned(
    family: &SessionFamily,
    state: &SessionUiState,
    running_ids: &[String],
) -> bool {
    finite_number(family_entry(state, &family.root.id).and_then(|entry| entry.pinned_at)).is_some()
        && !is_family_archived(family, state, running_ids)
}

/// `keepOutgoingGroupOpen()`: the groups kept open for the page once `outgoing`, the project
/// that was current, no longer is. A group open only by the "current" default would fold up
/// at once: picking a session in another group would move every row below it, the clicked
/// one included, from under the pointer. It stays open for the page's life instead, never as
/// a saved choice.
pub fn keep_outgoing_group_open(
    kept_open: &[String],
    group_expansion: &[(String, bool)],
    outgoing: Option<&SidebarProject>,
) -> Vec<String> {
    let Some(outgoing) = outgoing else {
        return kept_open.to_vec();
    };
    if outgoing.current || outgoing.pinned {
        return kept_open.to_vec();
    }
    if ids_has(kept_open, &outgoing.key)
        || group_expansion.iter().any(|(key, _)| *key == outgoing.key)
    {
        return kept_open.to_vec();
    }
    let mut next = kept_open.to_vec();
    next.push(outgoing.key.clone());
    next
}

/// `effectiveGroupExpansion()`: the saved choices over the groups kept open for the page.
/// The kept-open groups come first, then the saved choices (a saved choice for the same key
/// wins, as `Object.fromEntries` has it).
pub fn effective_group_expansion(
    group_expansion: &[(String, bool)],
    kept_open: &[String],
) -> Vec<(String, bool)> {
    if kept_open.is_empty() {
        return group_expansion.to_vec();
    }
    let mut result: Vec<(String, bool)> = Vec::new();
    for key in kept_open {
        if group_expansion.iter().any(|(saved, _)| saved == key) {
            continue;
        }
        result.push((key.clone(), true));
    }
    result.extend(group_expansion.iter().cloned());
    result
}

/// `forgetKeptOpenGroups()`: `kept_open` without the groups an explicit choice now covers
/// (`keys`; `None` for a choice made for every group at once).
pub fn forget_kept_open_groups(kept_open: &[String], keys: Option<&[String]>) -> Vec<String> {
    if kept_open.is_empty() {
        return Vec::new();
    }
    let Some(keys) = keys else {
        return Vec::new();
    };
    if !keys.iter().any(|key| ids_has(kept_open, key)) {
        return kept_open.to_vec();
    }
    kept_open
        .iter()
        .filter(|key| !ids_has(keys, key))
        .cloned()
        .collect()
}

fn family_status(family: &SessionFamily, input: &SessionTreeInput) -> SidebarFamilyStatus {
    SidebarFamilyStatus {
        running: any_member_in(family, &input.running_ids),
        awaiting: input
            .awaiting_ids
            .as_ref()
            .is_some_and(|ids| any_member_in(family, ids)),
        unread: any_member_in(family, &input.unread_ids),
        selected: is_member(family, input.selected_session_id.as_deref()),
        transient: family.root.transient,
    }
}

/// `{ running, awaiting, unread }` of a run of families: a family awaiting input counts as
/// awaiting, not running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivityCounts {
    pub running: usize,
    pub awaiting: usize,
    pub unread: usize,
}

fn activity_counts(families: &[SessionFamily], input: &SessionTreeInput) -> ActivityCounts {
    let mut counts = ActivityCounts::default();
    for family in families {
        if input
            .awaiting_ids
            .as_ref()
            .is_some_and(|ids| any_member_in(family, ids))
        {
            counts.awaiting += 1;
        } else if any_member_in(family, &input.running_ids) {
            counts.running += 1;
        }
        if any_member_in(family, &input.unread_ids) {
            counts.unread += 1;
        }
    }
    counts
}

fn family_project_key(family: &SessionFamily) -> String {
    workspace_key_of(
        &family.root.cwd,
        family.root.project_root.as_deref(),
        family.root.project_key.as_deref(),
    )
}

fn family_project_root(family: &SessionFamily) -> String {
    family
        .root
        .project_root
        .clone()
        .unwrap_or_else(|| family.root.cwd.clone())
}

/// `createProjectResolver()`: a `SidebarProject` for every key that is referenced. The root
/// path comes from the newest family of that key (families arrive newest first), then from
/// the current project, then from the pinned-project entry.
#[derive(Clone, Debug)]
pub struct ProjectResolver<'a> {
    ui_state: &'a SessionUiState,
    current_project: Option<&'a CurrentProject>,
    roots: Vec<(String, String)>,
    projects: Vec<(String, SidebarProject)>,
}

impl<'a> ProjectResolver<'a> {
    pub fn new(
        ui_state: &'a SessionUiState,
        current_project: Option<&'a CurrentProject>,
    ) -> Self {
        Self {
            ui_state,
            current_project,
            roots: Vec::new(),
            projects: Vec::new(),
        }
    }

    /// Remembers a family's project root unless the key was seen already.
    pub fn note_family(&mut self, family: &SessionFamily) {
        let key = family_project_key(family);
        if self.roots.iter().any(|(seen, _)| *seen == key) {
            return;
        }
        self.roots.push((key, family_project_root(family)));
    }

    pub fn get(&mut self, key: &str) -> SidebarProject {
        if let Some((_, project)) = self.projects.iter().find(|(seen, _)| seen == key) {
            return project.clone();
        }
        let pinned_entry = self
            .ui_state
            .projects
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, entry)| entry);
        let current = self
            .current_project
            .is_some_and(|project| project.key == key);
        let root = self
            .roots
            .iter()
            .find(|(seen, _)| seen == key)
            .map(|(_, root)| root.clone())
            .or_else(|| {
                if current {
                    self.current_project.map(|project| project.root.clone())
                } else {
                    None
                }
            })
            .or_else(|| pinned_entry.map(|entry| entry.root.clone()))
            .unwrap_or_else(|| key.to_string());
        let custom_name = stored_project_name(self.ui_state, key);
        let project = SidebarProject {
            key: key.to_string(),
            name: custom_name
                .clone()
                .unwrap_or_else(|| crate::lib::new_session_context::project_name_of(&root)),
            root,
            custom_name,
            pinned: pinned_entry.is_some(),
            current,
        };
        self.projects.push((key.to_string(), project.clone()));
        project
    }
}

fn session_row(
    family: &SessionFamily,
    context: SessionRowContext,
    project: SidebarProject,
    input: &SessionTreeInput,
) -> SidebarRow {
    SidebarRow::Session {
        key: format!("session:{}:{}", context_as_str(context), family.root.id),
        family: family.clone(),
        context,
        project,
        status: family_status(family, input),
    }
}

fn context_as_str(context: SessionRowContext) -> &'static str {
    match context {
        SessionRowContext::Pinned => "pinned",
        SessionRowContext::Group => "group",
        SessionRowContext::Recent => "recent",
        SessionRowContext::Archive => "archive",
    }
}

/// `visibleFamilies()`'s answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisibleFamilies {
    pub visible: Vec<SessionFamily>,
    /// The rows only the window shows (what "show less" would fold).
    pub revealed: usize,
    /// The window a "show more" click opens, past the base limit.
    pub next_shown: usize,
}

/// `visibleFamilies()`: the first `limit` families, the `shown` positions "show more"
/// opened past them, and any later family that is running, unread or selected (sorted order
/// kept). Positions, not a budget: a family that turns selected, unread or running inside
/// the window keeps its place and frees nothing, so picking the last revealed row never
/// brings in an older one below it. `next_shown` is decided at the click: `SHOW_MORE_STEP`
/// more hidden families past this one (those that show anyway do not use up the click), or
/// all that are left.
pub fn visible_families(
    families: &[SessionFamily],
    limit: usize,
    shown: usize,
    input: &SessionTreeInput,
) -> VisibleFamilies {
    let flagged: Vec<bool> = families
        .iter()
        .enumerate()
        .map(|(index, family)| {
            if index < limit {
                return false;
            }
            let status = family_status(family, input);
            status.running || status.unread || status.selected
        })
        .collect();
    let end = limit.saturating_add(shown);
    let mut revealed = 0;
    let mut visible: Vec<SessionFamily> = Vec::new();
    for (index, family) in families.iter().enumerate() {
        if index < limit || flagged[index] {
            visible.push(family.clone());
            continue;
        }
        if index < end {
            revealed += 1;
            visible.push(family.clone());
        }
    }
    let mut next = limit.max(end.min(families.len()));
    let mut hidden = 0;
    while next < families.len() && hidden < SHOW_MORE_STEP {
        if !flagged[next] {
            hidden += 1;
        }
        next += 1;
    }
    VisibleFamilies {
        visible,
        revealed,
        next_shown: next.saturating_sub(limit),
    }
}

/// `shownMoreFor()`: positions "show more" has opened past the base limit for `key` (0 when
/// none or malformed).
pub fn shown_more_for(more_shown: &[(String, usize)], key: &str) -> usize {
    match more_shown.iter().find(|(name, _)| name == key) {
        Some((_, value)) => *value,
        None => 0,
    }
}

/// `showMoreFamilies()`: one "show more" click for `key` — the window its more row offers.
pub fn show_more_families(
    more_shown: &[(String, usize)],
    key: &str,
    next_shown: usize,
) -> Vec<(String, usize)> {
    let value = shown_more_for(more_shown, key).max(next_shown);
    let mut next = more_shown.to_vec();
    match next.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = value,
        None => next.push((key.to_string(), value)),
    }
    next
}

/// `forgetShownMoreOfFolded()`: `more_shown` without the windows of the groups an explicit
/// choice folds (`keys`, the groups it covers; `None`: every group in `choices`). A group
/// opened again shows its first rows only, not the window it had.
pub fn forget_shown_more_of_folded(
    more_shown: &[(String, usize)],
    choices: &[(String, bool)],
    keys: Option<&[String]>,
) -> Vec<(String, usize)> {
    let folded: Vec<&str> = match keys {
        Some(keys) => keys
            .iter()
            .filter(|key| {
                choices.iter().any(|(name, choice)| name == *key && !*choice)
                    && more_shown.iter().any(|(name, _)| name == *key)
            })
            .map(|key| key.as_str())
            .collect(),
        None => choices
            .iter()
            .filter(|(key, choice)| !*choice && more_shown.iter().any(|(name, _)| name == key))
            .map(|(key, _)| key.as_str())
            .collect(),
    };
    if folded.is_empty() {
        return more_shown.to_vec();
    }
    more_shown
        .iter()
        .filter(|(key, _)| !folded.contains(&key.as_str()))
        .cloned()
        .collect()
}

/// "Show less": back to the base limit for `key`.
pub fn show_less_families(more_shown: &[(String, usize)], key: &str) -> Vec<(String, usize)> {
    more_shown
        .iter()
        .filter(|(name, _)| name != key)
        .cloned()
        .collect()
}

/// `startOfLocalDay()`: local midnight of the day `time` falls on. `offset_minutes` is the
/// viewer's zone offset (minutes east of UTC) — the one thing a browser reads for free.
// TODO(untranslated): Date's own zone — the caller passes the offset it knows; a day on
// which the offset changes (DST) is still counted as 24 hours below.
pub fn start_of_local_day(time: f64, offset_minutes: i64) -> f64 {
    let offset = offset_minutes as f64 * 60_000.0;
    let shifted = time + offset;
    (shifted / 86_400_000.0).floor() * 86_400_000.0 - offset
}

/// Local midnight `days` calendar days before `day_start` (a DST day is not 24 hours).
fn local_days_before(day_start: f64, days: i64) -> f64 {
    day_start - days as f64 * 86_400_000.0
}

/// `recentSectionOf()`: a family's date section in the recent list. A running family is
/// today's; an idle one goes by its activity (`latestModified`, the time its row shows)
/// against the viewer's local days: today, yesterday, the 7 days before today, or earlier.
/// An unparsable time is earlier.
pub fn recent_section_of(
    family: &SessionFamily,
    running_ids: &[String],
    today: f64,
) -> RecentSection {
    if any_member_in(family, running_ids) {
        return RecentSection::Today;
    }
    let time = time_of(&family.latest_modified);
    if time >= today {
        return RecentSection::Today;
    }
    if time >= local_days_before(today, 1) {
        return RecentSection::Yesterday;
    }
    if time >= local_days_before(today, 7) {
        return RecentSection::Week;
    }
    RecentSection::Earlier
}

/// `moreRowState()`: how many families are still hidden, and whether "show less" would fold
/// anything back (only rows "show more" revealed). `None` when neither applies.
fn more_row_state(total: usize, visible: usize, revealed: usize) -> Option<(usize, bool)> {
    let hidden = total.saturating_sub(visible);
    let can_show_less = revealed > 0;
    if hidden > 0 || can_show_less {
        Some((hidden, can_show_less))
    } else {
        None
    }
}

fn add_project_key(project_keys: &mut Vec<String>, key: &str) {
    if project_keys.iter().any(|existing| existing == key) {
        return;
    }
    project_keys.push(key.to_string());
}

fn rank_of(rank: &[(String, usize)], key: &str) -> Option<usize> {
    rank.iter()
        .find(|(name, _)| name == key)
        .map(|(_, index)| *index)
}

fn recordable(project: &SidebarProject, saved_keys: &[String]) -> bool {
    project.pinned || ids_has(saved_keys, &project.key)
}

fn cmp_desc(a: f64, b: f64) -> std::cmp::Ordering {
    match compare_desc(a, b) {
        -1 => std::cmp::Ordering::Less,
        1 => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    }
}

/// One band of projects, in the order the tree shows it: projects without a place in
/// `project_order` come first, in the fallback order, the ones that are not saved on their
/// own (transient only, the empty current project) before the others — saving those then
/// changes nothing on screen. Then the projects with a place, by that place.
fn order_band<F>(
    band: Vec<(usize, SidebarProject)>,
    rank: &[(String, usize)],
    saved_keys: &[String],
    fallback: F,
) -> Vec<SidebarProject>
where
    F: Fn(&(usize, SidebarProject), &(usize, SidebarProject)) -> std::cmp::Ordering,
{
    let mut unordered: Vec<(usize, SidebarProject)> = band
        .iter()
        .filter(|(_, project)| rank_of(rank, &project.key).is_none())
        .cloned()
        .collect();
    unordered.sort_by(|a, b| {
        recordable(&a.1, saved_keys)
            .cmp(&recordable(&b.1, saved_keys))
            .then_with(|| fallback(a, b))
    });
    let mut ordered: Vec<(usize, SidebarProject)> = band
        .into_iter()
        .filter(|(_, project)| rank_of(rank, &project.key).is_some())
        .collect();
    ordered.sort_by_key(|(_, project)| rank_of(rank, &project.key).unwrap_or(0));
    unordered
        .into_iter()
        .chain(ordered)
        .map(|(_, project)| project)
        .collect()
}

/// `buildSessionTree()`: the sidebar's flat rows and what its toggles read.
pub fn build_session_tree(input: &SessionTreeInput) -> SessionTreeModel {
    let families = list_session_families(&input.sessions);
    let mut resolver = ProjectResolver::new(&input.ui_state, input.current_project.as_ref());

    let mut archived_count = 0usize;
    let mut pinned_families: Vec<SessionFamily> = Vec::new();
    // Live families outside the pinned section, newest first: the recent list's.
    let mut other_families: Vec<SessionFamily> = Vec::new();
    // Insertion order follows family activity (newest first).
    let mut project_families: Vec<(String, Vec<SessionFamily>)> = Vec::new();
    let mut project_activity: Vec<(String, f64)> = Vec::new();
    // Projects with a live family that has a file (pinned families included).
    let mut saved_keys: Vec<String> = Vec::new();

    for family in &families {
        if is_family_archived(family, &input.ui_state, &input.running_ids) {
            archived_count += 1;
            continue;
        }
        resolver.note_family(family);
        let key = family_project_key(family);
        let activity = time_of(&family.latest_modified);
        match project_activity.iter_mut().find(|(seen, _)| *seen == key) {
            Some((_, best)) => {
                if activity > *best {
                    *best = activity;
                }
            }
            None => project_activity.push((key.clone(), activity)),
        }
        if !family.root.transient && !ids_has(&saved_keys, &key) {
            saved_keys.push(key.clone());
        }
        if is_family_pinned(family, &input.ui_state, &input.running_ids) {
            pinned_families.push(family.clone());
            continue;
        }
        other_families.push(family.clone());
        match project_families.iter_mut().find(|(seen, _)| *seen == key) {
            Some((_, list)) => list.push(family.clone()),
            None => project_families.push((key, vec![family.clone()])),
        }
    }

    // A spacer keeps the first section's header off the toolbar's line (#1338).
    let mut rows: Vec<SidebarRow> = vec![SidebarRow::Spacer {
        key: "top-spacer".to_string(),
    }];

    // Pinned section: newest pin first; ties keep family activity order.
    if !pinned_families.is_empty() {
        let pinned_at = |family: &SessionFamily| {
            finite_number(
                family_entry(&input.ui_state, &family.root.id).and_then(|entry| entry.pinned_at),
            )
            .unwrap_or(0.0)
        };
        let mut indexed: Vec<(usize, SessionFamily)> = pinned_families
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, family)| (index, family))
            .collect();
        indexed.sort_by(|a, b| {
            cmp_desc(pinned_at(&a.1), pinned_at(&b.1)).then_with(|| a.0.cmp(&b.0))
        });
        let sorted: Vec<SessionFamily> = indexed.into_iter().map(|(_, family)| family).collect();
        let counts = activity_counts(&sorted, input);
        rows.push(SidebarRow::PinnedHeader {
            key: "pinned-header",
            count: sorted.len(),
            collapsed: input.pinned_collapsed,
            running: counts.running,
            awaiting: counts.awaiting,
            unread: counts.unread,
        });
        if !input.pinned_collapsed {
            let visible = visible_families(
                &sorted,
                PINNED_VISIBLE_LIMIT,
                shown_more_for(&input.more_shown, PINNED_MORE_KEY),
                input,
            );
            for family in &visible.visible {
                let project = resolver.get(&family_project_key(family));
                rows.push(session_row(family, SessionRowContext::Pinned, project, input));
            }
            if let Some((hidden, can_show_less)) =
                more_row_state(sorted.len(), visible.visible.len(), visible.revealed)
            {
                rows.push(SidebarRow::PinnedMore {
                    key: "pinned-more",
                    hidden,
                    can_show_less,
                    next_shown: visible.next_shown,
                });
            }
        }
        rows.push(SidebarRow::Spacer {
            key: "pinned-spacer".to_string(),
        });
    }

    // Projects: live non-pinned families, the current project, pinned projects.
    let mut project_keys: Vec<String> = project_families
        .iter()
        .map(|(key, _)| key.clone())
        .collect();
    if let Some(current) = &input.current_project {
        add_project_key(&mut project_keys, &current.key);
    }
    for (key, _) in &input.ui_state.projects {
        add_project_key(&mut project_keys, key);
    }

    let projects: Vec<SidebarProject> = project_keys
        .iter()
        .map(|key| resolver.get(key))
        .collect();
    // A stored key such as "constructor" must not find a prototype member: an ordered
    // list, first place wins.
    let mut rank: Vec<(String, usize)> = Vec::new();
    for (index, key) in input
        .ui_state
        .project_order
        .as_ref()
        .map(|order| order.as_slice())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        if rank.iter().any(|(seen, _)| seen == key) {
            continue;
        }
        rank.push((key.clone(), index));
    }
    let activity_of = |project: &SidebarProject| {
        project_activity
            .iter()
            .find(|(key, _)| *key == project.key)
            .map(|(_, activity)| *activity)
            .unwrap_or(if project.current {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            })
    };
    let project_pinned_at = |project: &SidebarProject| {
        finite_number(
            input
                .ui_state
                .projects
                .iter()
                .find(|(key, _)| *key == project.key)
                .map(|(_, entry)| entry.pinned_at),
        )
        .unwrap_or(0.0)
    };
    let indexed: Vec<(usize, SidebarProject)> = projects
        .iter()
        .cloned()
        .enumerate()
        .map(|(index, project)| (index, project))
        .collect();
    let pinned_projects = order_band(
        indexed
            .iter()
            .filter(|(_, project)| project.pinned)
            .cloned()
            .collect(),
        &rank,
        &saved_keys,
        |a, b| {
            cmp_desc(project_pinned_at(&a.1), project_pinned_at(&b.1))
                .then_with(|| a.0.cmp(&b.0))
        },
    );
    let other_projects = order_band(
        indexed
            .iter()
            .filter(|(_, project)| !project.pinned)
            .cloned()
            .collect(),
        &rank,
        &saved_keys,
        |a, b| cmp_desc(activity_of(&a.1), activity_of(&b.1)).then_with(|| a.0.cmp(&b.0)),
    );
    let mut ordered_projects: Vec<SidebarProject> = pinned_projects.clone();
    ordered_projects.extend(other_projects.clone());
    let unordered_keys = |band: &[SidebarProject]| -> Vec<String> {
        band.iter()
            .filter(|project| rank_of(&rank, &project.key).is_none())
            .map(|project| project.key.clone())
            .collect()
    };
    let unordered_keys_by_band = UnorderedKeysByBand {
        pinned: unordered_keys(&pinned_projects),
        other: unordered_keys(&other_projects),
    };
    let project_keys_to_record: Vec<String> = ordered_projects
        .iter()
        .filter(|project| rank_of(&rank, &project.key).is_none() && recordable(project, &saved_keys))
        .map(|project| project.key.clone())
        .collect();

    if input.list_mode == SidebarListMode::Recent {
        if let Some(recent) = &input.recent {
            let shown = push_recent_rows(&mut rows, &other_families, input, recent, &mut resolver);
            if shown {
                rows.push(SidebarRow::Spacer {
                    key: "footer-spacer".to_string(),
                });
            }
            rows.push(SidebarRow::FooterOpen {
                key: "footer-open",
            });
            if archived_count > 0 {
                rows.push(SidebarRow::FooterArchived {
                    key: "footer-archived",
                    count: archived_count,
                });
            }
            return SessionTreeModel {
                rows,
                projects: ordered_projects,
                archived_count,
                unordered_keys_by_band,
                project_keys_to_record,
            };
        }
    }

    for (index, project) in ordered_projects.iter().enumerate() {
        // A gap between two groups, open or folded (#1338): headers right on the rows
        // above them read as one list.
        if index > 0 {
            rows.push(SidebarRow::Spacer {
                key: format!("group-spacer:{}", project.key),
            });
        }
        let group_families: Vec<SessionFamily> = project_families
            .iter()
            .find(|(key, _)| *key == project.key)
            .map(|(_, list)| list.clone())
            .unwrap_or_default();
        let expanded = is_group_expanded(project, &input.group_expansion);
        let counts = activity_counts(&group_families, input);
        rows.push(SidebarRow::Group {
            key: format!("group:{}", project.key),
            project: project.clone(),
            expanded,
            running: counts.running,
            awaiting: counts.awaiting,
            unread: counts.unread,
        });
        if expanded {
            if group_families.is_empty() {
                rows.push(SidebarRow::GroupEmpty {
                    key: format!("empty:{}", project.key),
                    project: project.clone(),
                });
            } else {
                let visible = visible_families(
                    &group_families,
                    GROUP_VISIBLE_LIMIT,
                    shown_more_for(&input.more_shown, &project.key),
                    input,
                );
                for family in &visible.visible {
                    rows.push(session_row(family, SessionRowContext::Group, project.clone(), input));
                }
                if let Some((hidden, can_show_less)) =
                    more_row_state(group_families.len(), visible.visible.len(), visible.revealed)
                {
                    rows.push(SidebarRow::GroupMore {
                        key: format!("more:{}", project.key),
                        project_key: project.key.clone(),
                        hidden,
                        can_show_less,
                        next_shown: visible.next_shown,
                    });
                }
            }
        }
    }

    // One spacer parts the groups from the footer, as one parts the pinned section from
    // them.
    if !ordered_projects.is_empty() {
        rows.push(SidebarRow::Spacer {
            key: "footer-spacer".to_string(),
        });
    }
    rows.push(SidebarRow::FooterOpen {
        key: "footer-open",
    });
    if archived_count > 0 {
        rows.push(SidebarRow::FooterArchived {
            key: "footer-archived",
            count: archived_count,
        });
    }

    SessionTreeModel {
        rows,
        projects: ordered_projects,
        archived_count,
        unordered_keys_by_band,
        project_keys_to_record,
    }
}

/// `pushRecentRows()`: the recent list's rows — `families` (live, not pinned, newest
/// first), the running ones on top, under one header per date section that has any, a
/// spacer between two sections. A folded section keeps its header, with the counts its
/// dots show. Every family shows: the rows are virtualized, and a date section has no
/// "show more". Returns whether any section was added.
fn push_recent_rows(
    rows: &mut Vec<SidebarRow>,
    families: &[SessionFamily],
    input: &SessionTreeInput,
    recent: &RecentListInput,
    resolver: &mut ProjectResolver<'_>,
) -> bool {
    let mut sorted: Vec<(usize, SessionFamily, bool, f64, f64)> = families
        .iter()
        .cloned()
        .enumerate()
        .map(|(index, family)| {
            let running = any_member_in(&family, &input.running_ids);
            let activity = time_of(&family.latest_modified);
            let created = time_of(&family.root.created);
            (index, family, running, activity, created)
        })
        .collect();
    // Running families go by creation time (newest first), never by activity: their new
    // messages never move them, and two runs never trade places under the pointer. The
    // others go by activity, then creation time.
    sorted.sort_by(|a, b| {
        let running_order = b.2.cmp(&a.2);
        running_order
            .then_with(|| {
                if a.2 {
                    std::cmp::Ordering::Equal
                } else {
                    cmp_desc(a.3, b.3)
                }
            })
            .then_with(|| cmp_desc(a.4, b.4))
            .then_with(|| a.0.cmp(&b.0))
    });
    let mut shown = false;
    for section in RECENT_SECTIONS {
        let section_families: Vec<SessionFamily> = sorted
            .iter()
            .filter(|(_, family, _, _, _)| {
                recent_section_of(family, &input.running_ids, recent.today) == section
            })
            .map(|(_, family, _, _, _)| family.clone())
            .collect();
        if section_families.is_empty() {
            continue;
        }
        if shown {
            rows.push(SidebarRow::Spacer {
                key: format!("recent-spacer:{}", section.as_str()),
            });
        }
        shown = true;
        let collapsed = recent.collapsed.contains(&section);
        let counts = activity_counts(&section_families, input);
        rows.push(SidebarRow::RecentHeader {
            key: format!("recent:{}", section.as_str()),
            section,
            count: section_families.len(),
            collapsed,
            running: counts.running,
            awaiting: counts.awaiting,
            unread: counts.unread,
        });
        if collapsed {
            continue;
        }
        for family in &section_families {
            let project = resolver.get(&family_project_key(family));
            rows.push(session_row(family, SessionRowContext::Recent, project, input));
        }
    }
    shown
}

/// `nextProjectKeysToRecord()`: the next `project_keys_to_record` the sidebar saves on its
/// own, at most `limit`, taken from the bottom up. Saved keys go in front of the list and
/// render right below the unsaved ones, so each batch lands where it already shows. A key
/// sent before but still unsaved ends the batch: a key saved above it would drop below it.
pub fn next_project_keys_to_record(to_record: &[String], sent: &[String], limit: usize) -> Vec<String> {
    let mut first = to_record.len();
    while first > 0
        && to_record.len() - first < limit
        && !ids_has(sent, &to_record[first - 1])
    {
        first -= 1;
    }
    to_record[first..].to_vec()
}

/// `buildArchiveRows()`: the archive view — archived families of every project, grouped by
/// project. Groups by their newest `archivedAt` (desc), families by `archivedAt` (desc). A
/// group is open unless its project key is in `collapsed`; folded, only its header shows.
pub fn build_archive_rows(input: &SessionTreeInput, collapsed: &[String]) -> Vec<SidebarRow> {
    let mut resolver = ProjectResolver::new(&input.ui_state, input.current_project.as_ref());
    let mut groups: Vec<(String, f64, Vec<(SessionFamily, f64)>)> = Vec::new();

    for family in &list_session_families(&input.sessions) {
        if !is_family_archived(family, &input.ui_state, &input.running_ids) {
            continue;
        }
        resolver.note_family(family);
        let archived_at = finite_number(
            family_entry(&input.ui_state, &family.root.id).and_then(|entry| entry.archived_at),
        )
        .unwrap_or(0.0);
        let key = family_project_key(family);
        match groups.iter_mut().find(|(seen, _, _)| *seen == key) {
            Some((_, newest, families)) => {
                families.push((family.clone(), archived_at));
                if archived_at > *newest {
                    *newest = archived_at;
                }
            }
            None => groups.push((key, archived_at, vec![(family.clone(), archived_at)])),
        }
    }

    let mut ordered: Vec<(usize, String, f64, Vec<(SessionFamily, f64)>)> = groups
        .into_iter()
        .enumerate()
        .map(|(index, (key, newest, families))| (index, key, newest, families))
        .collect();
    ordered.sort_by(|a, b| cmp_desc(a.2, b.2).then_with(|| a.0.cmp(&b.0)));

    let mut rows: Vec<SidebarRow> = Vec::new();
    for (_, key, _, families) in ordered {
        let project = resolver.get(&key);
        let expanded = !ids_has(collapsed, &key);
        rows.push(SidebarRow::ArchiveGroup {
            key: format!("archive:{}", key),
            project: project.clone(),
            count: families.len(),
            expanded,
        });
        if !expanded {
            continue;
        }
        let mut indexed: Vec<(usize, SessionFamily, f64)> = families
            .into_iter()
            .enumerate()
            .map(|(index, (family, archived_at))| (index, family, archived_at))
            .collect();
        indexed.sort_by(|a, b| cmp_desc(a.2, b.2).then_with(|| a.0.cmp(&b.0)));
        for (_, family, _) in indexed {
            rows.push(session_row(&family, SessionRowContext::Archive, project.clone(), input));
        }
    }
    rows
}

/// `olderThanMs` of `familiesToArchive()`: an age limit, or `"all"`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArchiveAge {
    OlderThan(f64),
    All,
}

/// `familiesToArchive()`: root ids of live, non-pinned, non-running, non-unread,
/// non-selected families of `project_key` whose `latestModified` is older than
/// `now - older_than`. Transient families have no file and are never archived. `All` sets no
/// age limit: every family that passes the rest is taken (the group menu's "Archive all
/// sessions").
pub fn families_to_archive(
    input: &SessionTreeInput,
    project_key: &str,
    older_than: ArchiveAge,
    now: f64,
) -> Vec<String> {
    let cutoff = match older_than {
        ArchiveAge::All => f64::INFINITY,
        ArchiveAge::OlderThan(older) => now - older,
    };
    let mut ids: Vec<String> = Vec::new();
    for family in &list_session_families(&input.sessions) {
        if family_project_key(family) != project_key {
            continue;
        }
        if is_family_archived(family, &input.ui_state, &input.running_ids) {
            continue;
        }
        if is_family_pinned(family, &input.ui_state, &input.running_ids) {
            continue;
        }
        let status = family_status(family, input);
        if status.running || status.unread || status.selected || status.transient {
            continue;
        }
        match parse_timestamp(&family.latest_modified) {
            None => continue,
            Some(modified) if modified >= cutoff => continue,
            Some(_) => ids.push(family.root.id.clone()),
        }
    }
    ids
}

/// `archivedFamilyIds()`'s filter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArchiveFilter {
    pub project_key: Option<String>,
    pub archived_before: Option<f64>,
}

/// `archivedFamilyIds()`: root ids of the archived families the archive view's bulk actions
/// take (Restore all, Delete…) — every archived family, or those of `project_key`, or those
/// archived before `archived_before`. An archived family never runs and always has a file.
pub fn archived_family_ids(input: &SessionTreeInput, filter: &ArchiveFilter) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for family in &list_session_families(&input.sessions) {
        if let Some(project_key) = &filter.project_key {
            if &family_project_key(family) != project_key {
                continue;
            }
        }
        if !is_family_archived(family, &input.ui_state, &input.running_ids) {
            continue;
        }
        if let Some(archived_before) = filter.archived_before {
            let archived_at = finite_number(
                family_entry(&input.ui_state, &family.root.id).and_then(|entry| entry.archived_at),
            );
            match archived_at {
                None => continue,
                Some(archived_at) if archived_at >= archived_before => continue,
                Some(_) => {}
            }
        }
        ids.push(family.root.id.clone());
    }
    ids
}

/// `familiesToDelete()`'s answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamiliesToDelete {
    pub ids: Vec<String>,
    /// The families kept because they run or wait for input.
    pub running: usize,
}

/// `familiesToDelete()`: a project group's "Delete all sessions" — root ids of every family
/// of `project_key` that has a file, pinned and archived ones included, and how many
/// families it keeps because they run or wait for input. Transient families have no file to
/// delete.
pub fn families_to_delete(input: &SessionTreeInput, project_key: &str) -> FamiliesToDelete {
    let mut result = FamiliesToDelete::default();
    for family in &list_session_families(&input.sessions) {
        if family_project_key(family) != project_key || family.root.transient {
            continue;
        }
        if any_member_in(family, &input.running_ids)
            || input
                .awaiting_ids
                .as_ref()
                .is_some_and(|ids| any_member_in(family, ids))
        {
            result.running += 1;
            continue;
        }
        result.ids.push(family.root.id.clone());
    }
    result
}

/// `getRowOffsets()`: prefix sums of row heights — length `rows.len() + 1`, `offsets[0] = 0`.
pub fn get_row_offsets(rows: &[SidebarRow], layout: SidebarLayout) -> Vec<i32> {
    let mut offsets: Vec<i32> = Vec::with_capacity(rows.len() + 1);
    offsets.push(0);
    for row in rows {
        let last = *offsets.last().unwrap_or(&0);
        offsets.push(last + row_height(layout, row.kind()));
    }
    offsets
}

/// One project group as it is laid out: from its header row to the bottom of its last row
/// (its sessions, "show more", the empty note). `gap_above` and `gap_below` are the spacer
/// rows that part it from what is next to it: the pinned section above the first, another
/// group, the footer below the last. Two neighbours share the spacer between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupBlock {
    pub key: String,
    pub pinned: bool,
    pub top: i32,
    pub bottom: i32,
    pub gap_above: i32,
    pub gap_below: i32,
}

/// A row that belongs to the group above it.
fn is_group_member_row(row: &SidebarRow) -> bool {
    matches!(
        row,
        SidebarRow::GroupMore { .. } | SidebarRow::GroupEmpty { .. }
    ) || matches!(row, SidebarRow::Session { context: SessionRowContext::Group, .. })
}

/// `groupBlocks()`: the group blocks of `rows`, top to bottom.
pub fn group_blocks(rows: &[SidebarRow], offsets: &[i32]) -> Vec<GroupBlock> {
    let mut blocks: Vec<GroupBlock> = Vec::new();
    let mut index = 0usize;
    while index < rows.len() {
        let SidebarRow::Group { project, .. } = &rows[index] else {
            index += 1;
            continue;
        };
        let mut above = index;
        while above > 0 && matches!(rows[above - 1], SidebarRow::Spacer { .. }) {
            above -= 1;
        }
        let mut end = index + 1;
        while end < rows.len() && is_group_member_row(&rows[end]) {
            end += 1;
        }
        let mut below = end;
        while below < rows.len() && matches!(rows[below], SidebarRow::Spacer { .. }) {
            below += 1;
        }
        let at = |position: usize| *offsets.get(position).unwrap_or(&0);
        blocks.push(GroupBlock {
            key: project.key.clone(),
            pinned: project.pinned,
            top: at(index),
            bottom: at(end),
            gap_above: at(index) - at(above),
            gap_below: at(below) - at(end),
        });
        index = end;
    }
    blocks
}

/// `GroupDrop`: where a dragged group would go — next to `anchor_key`, with its drop line at
/// `line_y` (content coordinates).
#[derive(Clone, Debug, PartialEq)]
pub struct GroupDrop {
    pub anchor_key: String,
    pub position: ProjectMovePosition,
    pub line_y: f64,
}

/// The line's 6px dot is centred on it: this low, at the top of the list, it is still whole.
pub const DROP_LINE_MIN_Y: f64 = 3.0;

/// `groupDropAt()`: the drop target for a group dragged to content position `y`. Only the
/// dragged group's band counts (a drag never crosses from pinned projects to the others), so
/// a pointer above the band (the pinned section) means its top and one below it (the footer)
/// its bottom. The dragged block goes before the first other block whose middle is below
/// `y`. `None` when that is where it already is, or the band has no other group. Works from
/// the rows and offsets alone: collapsed groups, "show more" and rows not mounted count as
/// laid out.
pub fn group_drop_at(blocks: &[GroupBlock], dragged_key: &str, y: f64) -> Option<GroupDrop> {
    let dragged = blocks.iter().find(|block| block.key == dragged_key)?;
    let band: Vec<&GroupBlock> = blocks
        .iter()
        .filter(|block| block.pinned == dragged.pinned)
        .collect();
    let from = band.iter().position(|block| block.key == dragged_key)?;
    let others: Vec<&GroupBlock> = band
        .iter()
        .filter(|block| block.key != dragged_key)
        .copied()
        .collect();
    if others.is_empty() {
        return None;
    }
    let to = others
        .iter()
        .filter(|block| (block.top + block.bottom) as f64 / 2.0 < y)
        .count();
    if to == from {
        return None;
    }
    let last = others[others.len() - 1];
    let line_y = if to < others.len() {
        let next = others[to];
        DROP_LINE_MIN_Y.max(next.top as f64 - next.gap_above as f64 / 2.0)
    } else {
        DROP_LINE_MIN_Y.max(last.bottom as f64 + last.gap_below as f64 / 2.0)
    };
    if to > 0 {
        Some(GroupDrop {
            anchor_key: others[to - 1].key.clone(),
            position: ProjectMovePosition::After,
            line_y,
        })
    } else {
        Some(GroupDrop {
            anchor_key: others[0].key.clone(),
            position: ProjectMovePosition::Before,
            line_y,
        })
    }
}

/// `autoScrollDelta()`: auto-scroll while a group is dragged near an edge of the list —
/// up to `max_step` px a frame, faster the deeper into the `edge` band (at most half the
/// box), at full speed past it; negative scrolls up, 0 outside both bands.
pub fn auto_scroll_delta(client_y: f64, top: f64, bottom: f64, edge: f64, max_step: f64) -> f64 {
    let band = edge.min((bottom - top) / 2.0);
    if !(band > 0.0) || !client_y.is_finite() {
        return 0.0;
    }
    let speed = |depth: f64| (max_step * 1.0f64.min(depth / band)).ceil();
    if client_y < top + band {
        return -speed(top + band - client_y);
    }
    if client_y > bottom - band {
        return speed(client_y - (bottom - band));
    }
    0.0
}

/// `GhostPlacement`: where the drag ghost goes; one coordinate space for all (the hook uses
/// the page's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GhostPlacement {
    pub pointer_y: f64,
    /// The drop line, or `None` without a drop target.
    pub line_y: Option<f64>,
    pub ghost_height: f64,
    /// Space kept between the ghost and the pointer.
    pub pointer_gap: f64,
    /// Space kept between the ghost and the drop line.
    pub line_gap: f64,
    /// The list's visible top.
    pub min_top: f64,
    /// The lowest top that keeps the ghost in the list: its visible bottom less
    /// `ghost_height`.
    pub max_top: f64,
}

/// `ghostTopFor()`: the drag ghost's top while a group is dragged. It follows the pointer,
/// its bottom `pointer_gap` above it, and moves only as far as keeping clear of the pointer
/// and the drop line (`line_gap`) and inside the list takes: to the nearest top that does.
/// Only a list too short to hold the ghost clear of both puts it over the pointer, and one
/// shorter than the ghost keeps its top.
pub fn ghost_top_for(placement: GhostPlacement) -> f64 {
    let GhostPlacement {
        pointer_y,
        line_y,
        ghost_height,
        pointer_gap,
        line_gap,
        min_top,
        max_top,
    } = placement;
    let bottom = min_top.max(max_top);
    let wanted = pointer_y - pointer_gap - ghost_height;
    let line = match line_y {
        Some(line_y) if line_y >= min_top && line_y <= bottom + ghost_height => Some(line_y),
        _ => None,
    };
    let in_list = |top: f64| top >= min_top && top <= bottom;
    // Tops at which the ghost comes closer than its gap to the pointer or the line.
    let near_pointer = |top: f64| top > wanted && top < pointer_y + pointer_gap;
    let near_line = |top: f64| match line {
        Some(line) => top > line - line_gap - ghost_height && top < line + line_gap,
        None => false,
    };
    // The nearest top that fits is the one the pointer wants or one at the edge of what it
    // keeps clear of; on a tie the first listed, above before below.
    let candidates: Vec<f64> = match line {
        None => vec![wanted, min_top, pointer_y + pointer_gap, bottom],
        Some(line) => vec![
            wanted,
            line - line_gap - ghost_height,
            min_top,
            pointer_y + pointer_gap,
            line + line_gap,
            bottom,
        ],
    };
    let nearest = |fits: &dyn Fn(f64) -> bool| -> Option<f64> {
        let mut best: Option<f64> = None;
        for top in &candidates {
            if fits(*top) && best.is_none_or(|best| (top - wanted).abs() < (best - wanted).abs()) {
                best = Some(*top);
            }
        }
        best
    };
    nearest(&|top| in_list(top) && !near_pointer(top) && !near_line(top))
        .or_else(|| nearest(&|top| in_list(top) && !near_line(top)))
        .unwrap_or_else(|| bottom.min(min_top.max(wanted)))
}

const UNMEASURED_VIEWPORT_HEIGHT: f64 = 600.0;

/// `getVisibleRowIndices()`: rows intersecting
/// `[scroll_top - overscan, scroll_top + viewport_height + overscan]` (an unmeasured
/// viewport of 0 counts as 600px), plus every valid index in `keep_mounted`. Sorted and
/// unique.
pub fn get_visible_row_indices(
    offsets: &[f64],
    scroll_top: f64,
    viewport_height: f64,
    overscan_px: f64,
    keep_mounted: &[usize],
) -> Vec<usize> {
    let count = offsets.len().saturating_sub(1);
    let top = if scroll_top.is_finite() {
        scroll_top.max(0.0)
    } else {
        0.0
    };
    let height = if viewport_height.is_finite() && viewport_height > 0.0 {
        viewport_height
    } else {
        UNMEASURED_VIEWPORT_HEIGHT
    };
    let overscan = if overscan_px.is_finite() && overscan_px > 0.0 {
        overscan_px
    } else {
        0.0
    };
    let window_start = top - overscan;
    let window_end = top + height + overscan;

    // First row whose bottom edge is below window_start.
    let (mut low, mut high) = (0usize, count);
    while low < high {
        let mid = (low + high) / 2;
        if offsets[mid + 1] > window_start {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    let first = low;

    // First row whose top edge is at or past window_end; the range ends before it.
    low = first;
    high = count;
    while low < high {
        let mid = (low + high) / 2;
        if offsets[mid] >= window_end {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    let end = low;

    let mut indices: Vec<usize> = (first..end).collect();
    let mut extra: Vec<usize> = keep_mounted
        .iter()
        .copied()
        .filter(|index| *index < count && (*index < first || *index >= end))
        .collect();
    if extra.is_empty() {
        return indices;
    }
    indices.append(&mut extra);
    indices.sort_unstable();
    indices.dedup();
    indices
}

/// `revealScrollTop()`'s `block` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealBlock {
    /// The row goes to the top unless it is there already.
    Start,
    /// A row partly in view moves only as far as it takes to show it whole.
    Nearest,
}

/// `revealScrollTop()`: the `scroll_top` that brings row `index` into a viewport of
/// `viewport_height` now scrolled to `scroll_top`: centred when it is partly or wholly out of
/// view, `None` when it is already in view (or there is no such row). A click on a row cut
/// by an edge never moves it from under the pointer by half the list.
pub fn reveal_scroll_top(
    offsets: &[f64],
    index: usize,
    scroll_top: f64,
    viewport_height: f64,
    block: Option<RevealBlock>,
) -> Option<f64> {
    if index >= offsets.len().saturating_sub(1) {
        return None;
    }
    let top = offsets[index];
    let bottom = offsets[index + 1];
    if block == Some(RevealBlock::Start) {
        return if top == scroll_top { None } else { Some(top) };
    }
    if top >= scroll_top && bottom <= scroll_top + viewport_height {
        return None;
    }
    if block == Some(RevealBlock::Nearest) && bottom > scroll_top && top < scroll_top + viewport_height
    {
        return Some(if top < scroll_top || bottom - top > viewport_height {
            top
        } else {
            bottom - viewport_height
        });
    }
    Some(0.0f64.max(top - 0.0f64.max((viewport_height - (bottom - top)) / 2.0)))
}

/// `SessionRowLocation`: where the main tree shows a session's row.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionRowLocation {
    pub row_key: String,
    pub project_key: String,
    /// The pinned section is folded over the row.
    pub unfold_pinned: bool,
    /// The row's group is folded by an explicit choice.
    pub unfold_group: bool,
    /// The recent list's date section folded over the row, else `None`.
    pub unfold_recent: Option<RecentSection>,
}

/// `locateSessionRow()`: where the main tree shows a session's row — its family's row in the
/// pinned section or in its project's group, keyed as `build_session_tree()` keys it (a
/// subagent or a side chat is its root's row), and what hides it now: the pinned section
/// folded, or the group folded on purpose. In the recent list it is the row under its date
/// section, which may be folded. `None` when the main tree has no row for it: not in the list
/// (a fresh session not saved yet) or archived.
pub fn locate_session_row(input: &SessionTreeInput, session_id: &str) -> Option<SessionRowLocation> {
    let family = crate::lib::session_family::get_session_family(&input.sessions, Some(session_id))?;
    if is_family_archived(&family, &input.ui_state, &input.running_ids) {
        return None;
    }
    let project_key = family_project_key(&family);
    if is_family_pinned(&family, &input.ui_state, &input.running_ids) {
        return Some(SessionRowLocation {
            row_key: format!("session:pinned:{}", family.root.id),
            project_key,
            unfold_pinned: input.pinned_collapsed,
            unfold_group: false,
            unfold_recent: None,
        });
    }
    if input.list_mode == SidebarListMode::Recent {
        if let Some(recent) = &input.recent {
            let section = recent_section_of(&family, &input.running_ids, recent.today);
            return Some(SessionRowLocation {
                row_key: format!("session:recent:{}", family.root.id),
                project_key,
                unfold_pinned: false,
                unfold_group: false,
                unfold_recent: if recent.collapsed.contains(&section) {
                    Some(section)
                } else {
                    None
                },
            });
        }
    }
    let unfold_group = input
        .group_expansion
        .iter()
        .any(|(key, choice)| *key == project_key && !*choice);
    Some(SessionRowLocation {
        row_key: format!("session:group:{}", family.root.id),
        project_key,
        unfold_pinned: false,
        unfold_group,
        unfold_recent: None,
    })
}

/// A reveal request is dropped once its row has missed this many rows updates, or this long
/// after it was made.
pub const REVEAL_MAX_MISSES: usize = 3;
pub const REVEAL_EXPIRY_MS: f64 = 3000.0;

/// How many rows updates have missed one reveal request's row so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevealMisses {
    pub id: u64,
    pub misses: usize,
}

/// A reveal request: its id and when it was made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevealRequest {
    pub id: u64,
    pub at: f64,
}

/// What one look at the rows says about a reveal request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealAction {
    Reveal,
    Wait,
    Drop,
}

/// `revealStep()`: one look at the rows for a reveal request — `Reveal` when its row is
/// there, `Wait` for the next rows update, `Drop` when it is older than `REVEAL_EXPIRY_MS`
/// (found or not: a row that turns up later, for another reason, is not scrolled to) or its
/// row has now missed `REVEAL_MAX_MISSES` updates.
pub fn reveal_step(
    misses: Option<RevealMisses>,
    request: RevealRequest,
    found: bool,
    now: f64,
) -> (RevealMisses, RevealAction) {
    let current = match misses {
        Some(misses) if misses.id == request.id => misses,
        _ => RevealMisses {
            id: request.id,
            misses: 0,
        },
    };
    // Written so an unreadable time counts as too old.
    if !(now - request.at <= REVEAL_EXPIRY_MS) {
        return (current, RevealAction::Drop);
    }
    if found {
        return (current, RevealAction::Reveal);
    }
    let next = RevealMisses {
        id: request.id,
        misses: current.misses + 1,
    };
    let action = if next.misses >= REVEAL_MAX_MISSES {
        RevealAction::Drop
    } else {
        RevealAction::Wait
    };
    (next, action)
}

// TODO(untranslated): React/DOM — the tree component itself (components/SessionTree.tsx),
// the virtualizer's mounting and the drag hook's pointer events. Everything the component
// decides from data is above.

#[cfg(test)]
mod tree_model_tests {
    use super::*;
    use crate::lib::session_ui_state_shared::{empty_session_ui_state, SessionUiFamilyState};

    fn session(id: &str, cwd: &str, modified: &str) -> SessionInfo {
        SessionInfo {
            path: format!("/s/{}.jsonl", id),
            id: id.to_string(),
            cwd: cwd.to_string(),
            created: modified.to_string(),
            modified: modified.to_string(),
            first_message: format!("first {}", id),
            ..Default::default()
        }
    }

    fn archive(state: &mut SessionUiState, id: &str, archived_at: f64) {
        state.sessions.push((
            id.to_string(),
            SessionUiFamilyState {
                pinned_at: None,
                archived_at: Some(archived_at),
            },
        ));
    }

    fn pin(state: &mut SessionUiState, id: &str, pinned_at: f64) {
        state.sessions.push((
            id.to_string(),
            SessionUiFamilyState {
                pinned_at: Some(pinned_at),
                archived_at: None,
            },
        ));
    }

    fn row_keys(model: &SessionTreeModel) -> Vec<String> {
        model.rows.iter().map(|row| row.key().to_string()).collect()
    }

    fn family(id: &str, cwd: &str, modified: &str) -> SessionFamily {
        list_session_families(&[session(id, cwd, modified)])
            .into_iter()
            .next()
            .unwrap()
    }

    const JAN_10: f64 = 1_768_003_200_000.0; // 2026-01-10T00:00:00.000Z
    const JAN_01: f64 = 1_767_225_600_000.0;
    const JAN_09: f64 = 1_767_916_800_000.0;

    #[test]
    fn an_archived_family_returns_when_its_root_got_newer_messages() {
        // Archived after the last message: stays archived.
        assert!(archived_flag(Some(JAN_10), false, false, Some(JAN_09)));
        assert!(archived_flag(Some(JAN_10), false, false, Some(JAN_10)));
        // A newer message brings it back.
        assert!(!archived_flag(Some(JAN_09), false, false, Some(JAN_10)));
        // A running member keeps it live.
        assert!(!archived_flag(Some(JAN_10), true, false, Some(JAN_09)));
        // A summary row's time is not trusted: archived stays archived.
        assert!(archived_flag(Some(JAN_09), false, true, Some(JAN_10)));
        // An unparsable modified likewise.
        assert!(archived_flag(Some(JAN_10), false, false, None));
        // Not archived at all.
        assert!(!archived_flag(None, false, false, Some(JAN_09)));
    }

    #[test]
    fn the_flag_reads_the_stored_entry_and_the_running_set() {
        let mut state = empty_session_ui_state();
        archive(&mut state, "a", JAN_10);
        let archived = family("a", "/repo", "2026-01-09T00:00:00.000Z");
        assert!(is_family_archived(&archived, &state, &[]));
        assert!(!is_family_pinned(&archived, &state, &[]));
        assert!(!is_family_archived(&archived, &state, &["a".to_string()]));
        // A pinned family is not archived, so it is pinned.
        let mut pinned_state = empty_session_ui_state();
        pin(&mut pinned_state, "a", JAN_10);
        assert!(is_family_pinned(&archived, &pinned_state, &[]));
        // Pinning an archived family does not bring it back.
        let mut both = empty_session_ui_state();
        both.sessions.push((
            "a".to_string(),
            SessionUiFamilyState {
                pinned_at: Some(JAN_10),
                archived_at: Some(JAN_10),
            },
        ));
        assert!(!is_family_pinned(&archived, &both, &[]));
    }

    #[test]
    fn the_tree_puts_pins_on_top_and_archives_away() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/repo", "2026-01-03T00:00:00.000Z"),
                session("b", "/repo", "2026-01-02T00:00:00.000Z"),
                session("c", "/other", "2026-01-01T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        pin(&mut input.ui_state, "b", JAN_10);
        archive(&mut input.ui_state, "c", JAN_10);
        input.current_project = Some(CurrentProject {
            key: "/repo".to_string(),
            root: "/repo".to_string(),
        });
        let model = build_session_tree(&input);
        assert_eq!(
            row_keys(&model),
            vec![
                "top-spacer",
                "pinned-header",
                "session:pinned:b",
                "pinned-spacer",
                "group:/repo",
                "session:group:a",
                "footer-spacer",
                "footer-open",
                "footer-archived"
            ]
        );
        assert_eq!(model.archived_count, 1);
        // The pinned header counts the pinned section, and /repo is the current project.
        match &model.rows[1] {
            SidebarRow::PinnedHeader { count, collapsed, .. } => {
                assert_eq!(*count, 1);
                assert!(!collapsed);
            }
            other => panic!("expected a pinned header, got {:?}", other),
        }
        assert!(model.projects.iter().any(|project| project.key == "/repo" && project.current));
        // A folded pinned section keeps its header only.
        input.pinned_collapsed = true;
        let folded = build_session_tree(&input);
        assert_eq!(
            row_keys(&folded),
            vec![
                "top-spacer",
                "pinned-header",
                "pinned-spacer",
                "group:/repo",
                "session:group:a",
                "footer-spacer",
                "footer-open",
                "footer-archived"
            ]
        );
    }

    #[test]
    fn a_folded_group_shows_its_header_only_and_an_empty_one_its_note() {
        let mut input = SessionTreeInput {
            sessions: vec![session("a", "/repo", "2026-01-03T00:00:00.000Z")],
            ..Default::default()
        };
        input.group_expansion = vec![("/repo".to_string(), false)];
        input.current_project = Some(CurrentProject {
            key: "/repo".to_string(),
            root: "/repo".to_string(),
        });
        let model = build_session_tree(&input);
        assert_eq!(
            row_keys(&model),
            vec!["top-spacer", "group:/repo", "footer-spacer", "footer-open"]
        );
        // The current project without a session gets an empty group, open.
        let empty = SessionTreeInput {
            current_project: Some(CurrentProject {
                key: "/fresh".to_string(),
                root: "/fresh".to_string(),
            }),
            ..Default::default()
        };
        let model = build_session_tree(&empty);
        assert_eq!(
            row_keys(&model),
            vec!["top-spacer", "group:/fresh", "empty:/fresh", "footer-spacer", "footer-open"]
        );
    }

    #[test]
    fn projects_keep_their_saved_place_and_unsaved_ones_come_first() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/repo", "2026-01-02T00:00:00.000Z"),
                session("b", "/other", "2026-01-01T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        input.current_project = Some(CurrentProject {
            key: "/repo".to_string(),
            root: "/repo".to_string(),
        });
        // No saved order: the current project (infinite activity) first.
        let model = build_session_tree(&input);
        assert_eq!(
            model.projects.iter().map(|p| p.key.clone()).collect::<Vec<_>>(),
            vec!["/repo".to_string(), "/other".to_string()]
        );
        assert_eq!(
            model.project_keys_to_record,
            vec!["/repo".to_string(), "/other".to_string()]
        );
        // A saved place wins: /other first, /repo second.
        input.ui_state.project_order = Some(vec!["/other".to_string(), "/repo".to_string()]);
        let model = build_session_tree(&input);
        assert_eq!(
            model.projects.iter().map(|p| p.key.clone()).collect::<Vec<_>>(),
            vec!["/other".to_string(), "/repo".to_string()]
        );
        // Only /repo has a place: /other is unsaved and comes first.
        input.ui_state.project_order = Some(vec!["/repo".to_string()]);
        let model = build_session_tree(&input);
        assert_eq!(
            model.projects.iter().map(|p| p.key.clone()).collect::<Vec<_>>(),
            vec!["/other".to_string(), "/repo".to_string()]
        );
        assert_eq!(model.unordered_keys_by_band.other, vec!["/other".to_string()]);
        assert_eq!(model.project_keys_to_record, vec!["/other".to_string()]);
    }

    #[test]
    fn pinned_projects_come_before_the_others_newest_pin_first() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/one", "2026-01-01T00:00:00.000Z"),
                session("b", "/two", "2026-01-02T00:00:00.000Z"),
                session("c", "/three", "2026-01-03T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        input.ui_state.projects = vec![
            (
                "/one".to_string(),
                crate::lib::session_ui_state_shared::SessionUiProjectState {
                    pinned_at: JAN_01,
                    root: "/one".to_string(),
                },
            ),
            (
                "/two".to_string(),
                crate::lib::session_ui_state_shared::SessionUiProjectState {
                    pinned_at: JAN_10,
                    root: "/two".to_string(),
                },
            ),
        ];
        let model = build_session_tree(&input);
        assert_eq!(
            model.projects.iter().map(|p| p.key.clone()).collect::<Vec<_>>(),
            vec!["/two".to_string(), "/one".to_string(), "/three".to_string()]
        );
        assert!(model.projects[0].pinned);
        // The project name falls back to the folder's name.
        assert_eq!(model.projects[0].name, "two");
    }

    #[test]
    fn a_long_group_shows_a_window_and_its_more_row() {
        let families: Vec<SessionFamily> = (0..25)
            .map(|index| {
                family(
                    &format!("s{}", index),
                    "/repo",
                    "2026-01-01T00:00:00.000Z",
                )
            })
            .collect();
        let mut input = SessionTreeInput::default();
        let window = visible_families(&families, GROUP_VISIBLE_LIMIT, 0, &input);
        assert_eq!(window.visible.len(), GROUP_VISIBLE_LIMIT);
        assert_eq!(window.revealed, 0);
        // All the hidden ones would be opened at once: 19 are left.
        assert_eq!(window.next_shown, 19);
        // Three more revealed.
        let window = visible_families(&families, GROUP_VISIBLE_LIMIT, 3, &input);
        assert_eq!(window.visible.len(), GROUP_VISIBLE_LIMIT + 3);
        assert_eq!(window.revealed, 3);
        assert_eq!(window.next_shown, 19);
        // An unread family past the window shows anyway and uses up no click.
        input.unread_ids = vec!["s20".to_string()];
        let window = visible_families(&families, GROUP_VISIBLE_LIMIT, 0, &input);
        assert_eq!(window.visible.len(), GROUP_VISIBLE_LIMIT + 1);
        assert!(window
            .visible
            .iter()
            .any(|family| family.root.id == "s20"));
        assert_eq!(window.next_shown, 19);
        assert_eq!(
            more_row_state(25, 7, 0),
            Some((18, false))
        );
        assert_eq!(more_row_state(6, 6, 0), None);
        assert_eq!(more_row_state(6, 9, 3), Some((0, true)));
    }

    #[test]
    fn the_more_windows_are_saved_and_forgotten() {
        let mut more: Vec<(String, usize)> = Vec::new();
        assert_eq!(shown_more_for(&more, "/repo"), 0);
        more = show_more_families(&more, "/repo", 20);
        assert_eq!(shown_more_for(&more, "/repo"), 20);
        // A smaller window never shrinks it.
        more = show_more_families(&more, "/repo", 5);
        assert_eq!(shown_more_for(&more, "/repo"), 20);
        let choices = vec![("/repo".to_string(), false), ("/other".to_string(), false)];
        // Folding /repo forgets its window; /other had none.
        let folded = forget_shown_more_of_folded(&more, &choices, Some(&["/repo".to_string()]));
        assert!(folded.is_empty());
        assert_eq!(shown_more_for(&more, "/repo"), 20);
        // Without keys, every folded group in `choices` counts.
        let folded = forget_shown_more_of_folded(&more, &choices, None);
        assert!(folded.is_empty());
        // A group that is open keeps its window.
        let open = vec![("/repo".to_string(), true)];
        assert_eq!(forget_shown_more_of_folded(&more, &open, None), more);
        assert!(show_less_families(&more, "/repo").is_empty());
        assert_eq!(show_less_families(&more, "/nope"), more);
    }

    #[test]
    fn the_recent_sections_follow_the_viewers_day() {
        let running: Vec<String> = vec!["run".to_string()];
        // A running family is today's whatever its time.
        let idle = family("idle", "/repo", "2025-12-01T00:00:00.000Z");
        let mut running_family = idle.clone();
        running_family.root.id = "run".to_string();
        assert_eq!(
            recent_section_of(&running_family, &running, JAN_10),
            RecentSection::Today
        );
        assert_eq!(recent_section_of(&idle, &[], JAN_10), RecentSection::Earlier);
        let today = family("t", "/repo", "2026-01-10T12:00:00.000Z");
        assert_eq!(recent_section_of(&today, &[], JAN_10), RecentSection::Today);
        let yesterday = family("y", "/repo", "2026-01-09T12:00:00.000Z");
        assert_eq!(
            recent_section_of(&yesterday, &[], JAN_10),
            RecentSection::Yesterday
        );
        let week = family("w", "/repo", "2026-01-05T12:00:00.000Z");
        assert_eq!(recent_section_of(&week, &[], JAN_10), RecentSection::Week);
        let earlier = family("e", "/repo", "2026-01-02T12:00:00.000Z");
        assert_eq!(
            recent_section_of(&earlier, &[], JAN_10),
            RecentSection::Earlier
        );
        // An unparsable time is earlier.
        let broken = family("x", "/repo", "not a date");
        assert_eq!(
            recent_section_of(&broken, &[], JAN_10),
            RecentSection::Earlier
        );
        assert_eq!(start_of_local_day(JAN_10 + 5.0, 0), JAN_10);
        // Two hours east of UTC: local midnight is two hours earlier in UTC.
        assert_eq!(start_of_local_day(JAN_10 + 5.0, 120), JAN_10 - 7_200_000.0);
    }

    #[test]
    fn the_recent_list_is_one_band_of_sections() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("today", "/repo", "2026-01-10T12:00:00.000Z"),
                session("older", "/other", "2026-01-02T12:00:00.000Z"),
            ],
            list_mode: SidebarListMode::Recent,
            ..Default::default()
        };
        input.current_project = Some(CurrentProject {
            key: "/repo".to_string(),
            root: "/repo".to_string(),
        });
        input.recent = Some(RecentListInput {
            today: JAN_10,
            collapsed: Vec::new(),
        });
        let model = build_session_tree(&input);
        assert_eq!(
            row_keys(&model),
            vec![
                "top-spacer",
                "recent:today",
                "session:recent:today",
                "recent-spacer:earlier",
                "recent:earlier",
                "session:recent:older",
                "footer-spacer",
                "footer-open"
            ]
        );
        // A folded section keeps its header and its counts.
        input.recent = Some(RecentListInput {
            today: JAN_10,
            collapsed: vec![RecentSection::Today],
        });
        let model = build_session_tree(&input);
        assert_eq!(
            row_keys(&model),
            vec![
                "top-spacer",
                "recent:today",
                "recent-spacer:earlier",
                "recent:earlier",
                "session:recent:older",
                "footer-spacer",
                "footer-open"
            ]
        );
        match &model.rows[1] {
            SidebarRow::RecentHeader { collapsed, count, .. } => {
                assert!(*collapsed);
                assert_eq!(*count, 1);
            }
            other => panic!("expected a recent header, got {:?}", other),
        }
    }

    #[test]
    fn the_archive_view_groups_by_project_newest_first() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/one", "2026-01-01T00:00:00.000Z"),
                session("b", "/one", "2026-01-02T00:00:00.000Z"),
                session("c", "/two", "2026-01-03T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        archive(&mut input.ui_state, "a", JAN_01);
        archive(&mut input.ui_state, "b", JAN_10);
        archive(&mut input.ui_state, "c", JAN_09);
        let rows = build_archive_rows(&input, &[]);
        assert_eq!(
            rows.iter().map(|row| row.key().to_string()).collect::<Vec<_>>(),
            vec![
                "archive:/one",
                "session:archive:b",
                "session:archive:a",
                "archive:/two",
                "session:archive:c"
            ]
        );
        match &rows[0] {
            SidebarRow::ArchiveGroup { count, expanded, .. } => {
                assert_eq!(*count, 2);
                assert!(expanded);
            }
            other => panic!("expected an archive group, got {:?}", other),
        }
        // Folded: the header only.
        let rows = build_archive_rows(&input, &["/one".to_string()]);
        assert_eq!(
            rows.iter().map(|row| row.key().to_string()).collect::<Vec<_>>(),
            vec!["archive:/one", "archive:/two", "session:archive:c"]
        );
    }

    #[test]
    fn the_bulk_actions_take_the_families_the_rules_allow() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("old", "/repo", "2026-01-01T00:00:00.000Z"),
                session("new", "/repo", "2026-01-10T00:00:00.000Z"),
                session("run", "/repo", "2026-01-01T00:00:00.000Z"),
                session("pin", "/repo", "2026-01-01T00:00:00.000Z"),
                session("elsewhere", "/other", "2026-01-01T00:00:00.000Z"),
            ],
            running_ids: vec!["run".to_string()],
            ..Default::default()
        };
        pin(&mut input.ui_state, "pin", JAN_01);
        let older = families_to_archive(
            &input,
            "/repo",
            ArchiveAge::OlderThan(7.0 * 86_400_000.0),
            JAN_10,
        );
        assert_eq!(older, vec!["old".to_string()]);
        // "Archive all sessions" takes every one that passes the rest (in the catalog's
        // order).
        let mut all = families_to_archive(&input, "/repo", ArchiveAge::All, JAN_10);
        all.sort();
        assert_eq!(all, vec!["new".to_string(), "old".to_string()]);
        // Nothing running or pinned is deleted, and transient families have no file.
        input.sessions.push(SessionInfo {
            transient: true,
            ..session("fresh", "/repo", "2026-01-10T00:00:00.000Z")
        });
        let mut delete = families_to_delete(&input, "/repo");
        delete.ids.sort();
        assert_eq!(
            delete.ids,
            vec!["new".to_string(), "old".to_string(), "pin".to_string()]
        );
        assert_eq!(delete.running, 1);
        // The archive's ids, all or by project or by age.
        // "new" was last written at JAN_10, so only an archive after that holds.
        archive(&mut input.ui_state, "old", JAN_10);
        archive(&mut input.ui_state, "new", JAN_10 + 3_600_000.0);
        let mut all = archived_family_ids(&input, &ArchiveFilter::default());
        all.sort();
        assert_eq!(all, vec!["new".to_string(), "old".to_string()]);
        assert_eq!(
            archived_family_ids(
                &input,
                &ArchiveFilter {
                    project_key: Some("/other".to_string()),
                    archived_before: None
                }
            ),
            Vec::<String>::new()
        );
        assert_eq!(
            archived_family_ids(
                &input,
                &ArchiveFilter {
                    project_key: None,
                    archived_before: Some(JAN_10 + 3_600_000.0)
                }
            ),
            vec!["old".to_string()]
        );
    }

    #[test]
    fn the_layout_helpers_read_the_rows() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/one", "2026-01-03T00:00:00.000Z"),
                session("b", "/two", "2026-01-02T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        input.current_project = Some(CurrentProject {
            key: "/one".to_string(),
            root: "/one".to_string(),
        });
        let model = build_session_tree(&input);
        let offsets = get_row_offsets(&model.rows, SidebarLayout::Desktop);
        assert_eq!(offsets.len(), model.rows.len() + 1);
        assert_eq!(offsets[0], 0);
        // The first spacer is 8 tall, the group header 28.
        assert_eq!(offsets[1], 8);
        assert_eq!(offsets[2], 36);
        let blocks = group_blocks(&model.rows, &offsets);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].key, "/one");
        // Above the first group is the top spacer; below it, the footer's spacer.
        assert_eq!(blocks[0].gap_above, 8);
        assert_eq!(blocks[0].gap_below, 8);
        assert_eq!(blocks[1].key, "/two");
        assert_eq!(blocks[1].gap_above, 8);
        assert_eq!(blocks[1].gap_below, 8);
    }

    #[test]
    fn a_drag_lands_before_the_first_block_it_passes() {
        let block = |key: &str, top: i32, bottom: i32, gap_above: i32, gap_below: i32| GroupBlock {
            key: key.to_string(),
            pinned: false,
            top,
            bottom,
            gap_above,
            gap_below,
        };
        let blocks = vec![
            block("/a", 0, 30, 0, 8),
            block("/b", 38, 68, 8, 8),
            block("/c", 76, 106, 8, 8),
        ];
        // /c dragged above /b's middle: after /a, its line on /b's upper gap.
        let drop = group_drop_at(&blocks, "/c", 40.0).unwrap();
        assert_eq!(drop.anchor_key, "/a");
        assert_eq!(drop.position, ProjectMovePosition::After);
        assert_eq!(drop.line_y, 38.0 - 4.0);
        // /a dragged below /b's middle: after /b, its line on /c's upper gap.
        let drop = group_drop_at(&blocks, "/a", 60.0).unwrap();
        assert_eq!(drop.anchor_key, "/b");
        assert_eq!(drop.position, ProjectMovePosition::After);
        assert_eq!(drop.line_y, 76.0 - 4.0);
        // Below every other block: after the last one, at the footer's gap.
        let drop = group_drop_at(&blocks, "/a", 500.0).unwrap();
        assert_eq!(drop.anchor_key, "/c");
        assert_eq!(drop.position, ProjectMovePosition::After);
        assert_eq!(drop.line_y, 106.0 + 4.0);
        // Where it already is: no drop.
        assert_eq!(group_drop_at(&blocks, "/a", 5.0), None);
        // A band with no other group.
        assert_eq!(group_drop_at(&blocks[..1], "/a", 50.0), None);
        assert_eq!(group_drop_at(&blocks, "/nope", 50.0), None);
        // A drag never crosses bands.
        let mut pinned = blocks.clone();
        pinned[0].pinned = true;
        assert_eq!(group_drop_at(&pinned, "/a", 50.0), None);
    }

    #[test]
    fn auto_scroll_speeds_up_towards_the_edge() {
        assert_eq!(auto_scroll_delta(100.0, 0.0, 400.0, 40.0, 16.0), 0.0);
        // Halfway into the top band: half speed.
        assert_eq!(auto_scroll_delta(20.0, 0.0, 400.0, 40.0, 16.0), -8.0);
        // At the very top: full speed up.
        assert_eq!(auto_scroll_delta(0.0, 0.0, 400.0, 40.0, 16.0), -16.0);
        // At the very bottom: full speed down.
        assert_eq!(auto_scroll_delta(400.0, 0.0, 400.0, 40.0, 16.0), 16.0);
        // A box shorter than twice the band uses half of it.
        assert_eq!(auto_scroll_delta(0.0, 0.0, 40.0, 40.0, 16.0), -16.0);
        // No band, or an unreadable pointer: nothing.
        assert_eq!(auto_scroll_delta(10.0, 0.0, 0.0, 40.0, 16.0), 0.0);
        assert_eq!(auto_scroll_delta(f64::NAN, 0.0, 400.0, 40.0, 16.0), 0.0);
    }

    #[test]
    fn the_ghost_follows_the_pointer_but_keeps_clear() {
        let placement = GhostPlacement {
            pointer_y: 200.0,
            line_y: Some(160.0),
            ghost_height: 30.0,
            pointer_gap: 4.0,
            line_gap: 6.0,
            min_top: 0.0,
            max_top: 370.0,
        };
        // The pointer's own top (166) is clear of the line (ends 154): it stays.
        assert_eq!(ghost_top_for(placement), 166.0);
        // A line the ghost would come too close to puts it above the line.
        let line = GhostPlacement {
            line_y: Some(190.0),
            ..placement
        };
        assert_eq!(ghost_top_for(line), 190.0 - 6.0 - 30.0);
        // No line: the pointer decides, clamped into the list.
        let none = GhostPlacement {
            line_y: None,
            ..placement
        };
        assert_eq!(ghost_top_for(none), 166.0);
        let high = GhostPlacement {
            pointer_y: 5.0,
            line_y: None,
            ..placement
        };
        // The wanted top is above the list: it goes just below the pointer.
        assert_eq!(ghost_top_for(high), 9.0);
        // A line far below does not move it.
        let far = GhostPlacement {
            line_y: Some(340.0),
            ..placement
        };
        assert_eq!(ghost_top_for(far), 166.0);
        // A line scrolled out of the visible box counts as none.
        let out = GhostPlacement {
            line_y: Some(-20.0),
            ..placement
        };
        assert_eq!(ghost_top_for(out), 166.0);
        // A list shorter than the ghost keeps its top.
        let short = GhostPlacement {
            max_top: -50.0,
            min_top: 0.0,
            line_y: None,
            ..placement
        };
        assert_eq!(ghost_top_for(short), 0.0);
    }

    #[test]
    fn the_virtualizer_renders_the_window_and_what_must_stay() {
        let offsets: Vec<f64> = (0..=10).map(|index| index as f64 * 10.0).collect();
        assert_eq!(
            get_visible_row_indices(&offsets, 0.0, 30.0, 0.0, &[]),
            vec![0, 1, 2]
        );
        // An overscan widens the window on both sides.
        assert_eq!(
            get_visible_row_indices(&offsets, 50.0, 20.0, 10.0, &[]),
            vec![4, 5, 6, 7]
        );
        // An unmeasured viewport counts as 600px.
        assert_eq!(
            get_visible_row_indices(&offsets, 0.0, 0.0, 0.0, &[]),
            (0..10).collect::<Vec<usize>>()
        );
        // Kept-mounted rows outside the window come along, sorted and unique.
        assert_eq!(
            get_visible_row_indices(&offsets, 0.0, 30.0, 0.0, &[9, 1, 0, 42]),
            vec![0, 1, 2, 9]
        );
        // A scroll position past the end renders nothing.
        assert_eq!(
            get_visible_row_indices(&offsets, 1_000.0, 30.0, 0.0, &[]),
            Vec::<usize>::new()
        );
        assert_eq!(
            get_visible_row_indices(&[], 0.0, 30.0, 0.0, &[]),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn a_reveal_scrolls_to_the_row_or_leaves_it() {
        let offsets: Vec<f64> = (0..=10).map(|index| index as f64 * 10.0).collect();
        // In view: nothing to do.
        assert_eq!(reveal_scroll_top(&offsets, 2, 0.0, 100.0, None), None);
        // Out of view: centred.
        assert_eq!(reveal_scroll_top(&offsets, 8, 0.0, 60.0, None), Some(55.0));
        // At the very top there is nothing above to centre into.
        assert_eq!(reveal_scroll_top(&offsets, 0, 0.0, 100.0, None), None);
        assert_eq!(reveal_scroll_top(&offsets, 0, 5.0, 100.0, None), Some(0.0));
        // "start": the row goes to the top.
        assert_eq!(
            reveal_scroll_top(&offsets, 5, 0.0, 100.0, Some(RevealBlock::Start)),
            Some(50.0)
        );
        assert_eq!(
            reveal_scroll_top(&offsets, 0, 0.0, 100.0, Some(RevealBlock::Start)),
            None
        );
        // "nearest": a row cut at the bottom moves just enough.
        assert_eq!(
            reveal_scroll_top(&offsets, 9, 0.0, 50.0, Some(RevealBlock::Nearest)),
            Some(70.0)
        );
        // A row cut at the top goes back to its top.
        assert_eq!(
            reveal_scroll_top(&offsets, 4, 45.0, 50.0, Some(RevealBlock::Nearest)),
            Some(40.0)
        );
        // No such row.
        assert_eq!(reveal_scroll_top(&offsets, 10, 0.0, 100.0, None), None);
    }

    #[test]
    fn a_session_row_is_located_where_the_tree_shows_it() {
        let mut input = SessionTreeInput {
            sessions: vec![
                session("a", "/repo", "2026-01-03T00:00:00.000Z"),
                session("b", "/repo", "2026-01-02T00:00:00.000Z"),
                session("archived", "/repo", "2026-01-01T00:00:00.000Z"),
            ],
            ..Default::default()
        };
        input.current_project = Some(CurrentProject {
            key: "/repo".to_string(),
            root: "/repo".to_string(),
        });
        archive(&mut input.ui_state, "archived", JAN_10);
        let location = locate_session_row(&input, "a").unwrap();
        assert_eq!(location.row_key, "session:group:a");
        assert_eq!(location.project_key, "/repo");
        assert!(!location.unfold_group);
        // A folded group on purpose says so.
        input.group_expansion = vec![("/repo".to_string(), false)];
        assert!(locate_session_row(&input, "a").unwrap().unfold_group);
        // A pinned family is in the pinned section.
        pin(&mut input.ui_state, "b", JAN_10);
        let location = locate_session_row(&input, "b").unwrap();
        assert_eq!(location.row_key, "session:pinned:b");
        assert!(!location.unfold_pinned);
        input.pinned_collapsed = true;
        assert!(locate_session_row(&input, "b").unwrap().unfold_pinned);
        // Archived and unknown sessions have no row.
        assert_eq!(locate_session_row(&input, "archived"), None);
        assert_eq!(locate_session_row(&input, "nope"), None);
        // In the recent list it is under its date section.
        input.list_mode = SidebarListMode::Recent;
        input.recent = Some(RecentListInput {
            today: JAN_10,
            collapsed: vec![RecentSection::Week],
        });
        let location = locate_session_row(&input, "a").unwrap();
        assert_eq!(location.row_key, "session:recent:a");
        assert_eq!(location.unfold_recent, Some(RecentSection::Week));
    }

    #[test]
    fn a_reveal_waits_gives_up_or_reveals() {
        let request = RevealRequest {
            id: 7,
            at: 1_000.0,
        };
        let (misses, action) = reveal_step(None, request, false, 1_100.0);
        assert_eq!(misses, RevealMisses { id: 7, misses: 1 });
        assert_eq!(action, RevealAction::Wait);
        let (misses, action) = reveal_step(Some(misses), request, false, 1_200.0);
        assert_eq!(misses.misses, 2);
        assert_eq!(action, RevealAction::Wait);
        let (misses, action) = reveal_step(Some(misses), request, false, 1_300.0);
        assert_eq!(misses.misses, 3);
        assert_eq!(action, RevealAction::Drop);
        // Found: revealed, whatever the misses so far.
        let (_, action) = reveal_step(Some(misses), request, true, 1_400.0);
        assert_eq!(action, RevealAction::Reveal);
        // Too old: dropped even when found.
        let (_, action) = reveal_step(None, request, true, 5_000.0);
        assert_eq!(action, RevealAction::Drop);
        // A new request starts counting again.
        let other = RevealRequest {
            id: 8,
            at: 4_000.0,
        };
        let (misses, action) = reveal_step(Some(misses), other, false, 4_100.0);
        assert_eq!(misses, RevealMisses { id: 8, misses: 1 });
        assert_eq!(action, RevealAction::Wait);
    }

    #[test]
    fn the_page_keeps_the_group_it_was_looking_at_open() {
        let project = |key: &str, pinned: bool, current: bool| SidebarProject {
            key: key.to_string(),
            root: key.to_string(),
            name: key.to_string(),
            custom_name: None,
            pinned,
            current,
        };
        // Nothing to keep for a pinned, a current or an unknown project.
        assert!(keep_outgoing_group_open(&[], &[], None).is_empty());
        assert!(keep_outgoing_group_open(&[], &[], Some(&project("/pin", true, false))).is_empty());
        assert!(keep_outgoing_group_open(&[], &[], Some(&project("/cur", false, true))).is_empty());
        // A plain group is kept open for the page.
        assert_eq!(
            keep_outgoing_group_open(&[], &[], Some(&project("/out", false, false))),
            vec!["/out".to_string()]
        );
        // Already kept open or an explicit choice: unchanged.
        assert_eq!(
            keep_outgoing_group_open(&["/out".to_string()], &[], Some(&project("/out", false, false))),
            vec!["/out".to_string()]
        );
        assert!(keep_outgoing_group_open(
            &[],
            &[("/out".to_string(), false)],
            Some(&project("/out", false, false))
        )
        .is_empty());
        // The effective expansion puts the kept-open groups first, an explicit choice wins.
        assert_eq!(
            effective_group_expansion(&[("/a".to_string(), false)], &["/kept".to_string()]),
            vec![("/kept".to_string(), true), ("/a".to_string(), false)]
        );
        assert_eq!(
            effective_group_expansion(&[("/kept".to_string(), false)], &["/kept".to_string()]),
            vec![("/kept".to_string(), false)]
        );
        // Forgetting: only the groups an explicit choice covers.
        assert_eq!(
            forget_kept_open_groups(&["/a".to_string(), "/b".to_string()], Some(&["/a".to_string()])),
            vec!["/b".to_string()]
        );
        assert!(forget_kept_open_groups(&["/a".to_string()], None).is_empty());
        assert_eq!(
            forget_kept_open_groups(&["/a".to_string()], Some(&["/b".to_string()])),
            vec!["/a".to_string()]
        );
    }

    #[test]
    fn the_next_keys_to_record_go_from_the_bottom_up() {
        let keys = vec![
            "/a".to_string(),
            "/b".to_string(),
            "/c".to_string(),
            "/d".to_string(),
        ];
        // Nothing sent yet: the last three.
        assert_eq!(
            next_project_keys_to_record(&keys, &[], 3),
            vec!["/b".to_string(), "/c".to_string(), "/d".to_string()]
        );
        // A key already sent ends the batch.
        assert_eq!(
            next_project_keys_to_record(&keys, &["/c".to_string()], 3),
            vec!["/d".to_string()]
        );
        assert_eq!(
            next_project_keys_to_record(&keys, &["/d".to_string()], 3),
            Vec::<String>::new()
        );
        assert_eq!(next_project_keys_to_record(&[], &[], 3), Vec::<String>::new());
    }
}

#[cfg(test)]
mod session_tree_depth_tests {
    use super::*;
    use crate::lib::session_family::SessionFamily;
    use crate::lib::new_session_context::project_name_of;
    use crate::lib::session_ui_state_shared::{
        empty_session_ui_state, SessionUiFamilyState, SessionUiState,
    };

    fn family(id: &str, modified: &str, details_pending: bool) -> SessionFamily {
        SessionFamily {
            root: SessionInfo {
                id: id.into(),
                modified: modified.into(),
                details_pending,
                ..Default::default()
            },
            subagents: Vec::new(),
            latest_modified: modified.into(),
        }
    }

    #[test]
    fn the_local_day_is_midnight_in_the_given_zone() {
        // 2024-01-02T03:04:05Z with +60 min is 04:04:05 local; midnight is
        // 2024-01-01T23:00:00Z.
        let time = 1_704_164_645_000.0;
        // +60: local Jan 2 04:04, midnight is Jan 1 23:00Z.
        assert_eq!(start_of_local_day(time, 60), 1_704_150_000_000.0);
        // -60: local Jan 2 02:04, midnight is Jan 2 01:00Z.
        assert_eq!(start_of_local_day(time, -60), 1_704_157_200_000.0);
        // Exactly at local midnight stays put.
        assert_eq!(start_of_local_day(1_704_150_000_000.0, 60), 1_704_150_000_000.0);
    }

    #[test]
    fn a_running_family_is_today_and_an_idle_one_follows_the_days() {
        // Midnight of 2024-01-02Z.
        let today = 1_704_153_600_000.0;
        let day = 86_400_000.0;
        let running = family("r", "2020-01-01T00:00:00.000Z", false);
        assert_eq!(
            recent_section_of(&running, &["r".to_string()], today),
            RecentSection::Today
        );
        assert_eq!(
            recent_section_of(&family("a", "2024-01-02T00:00:00.000Z", false), &[], today),
            RecentSection::Today
        );
        assert_eq!(
            recent_section_of(&family("b", "2024-01-01T00:00:00.000Z", false), &[], today),
            RecentSection::Yesterday
        );
        assert_eq!(
            recent_section_of(&family("c", "2023-12-31T00:00:00.000Z", false), &[], today),
            RecentSection::Week
        );
        assert_eq!(
            recent_section_of(&family("d", "2023-12-01T00:00:00.000Z", false), &[], today),
            RecentSection::Earlier
        );
        // `today` itself is today; one millisecond before is yesterday.
        let start = 1_704_153_600_000.0;
        assert_eq!(
            recent_section_of(&family("e", "2024-01-02T00:00:00.000Z", false), &[], start),
            RecentSection::Today
        );
        assert_eq!(
            recent_section_of(&family("f", "2024-01-01T23:59:59.999Z", false), &[], start),
            RecentSection::Yesterday
        );
        assert_eq!(day, 86_400_000.0);
    }

    #[test]
    fn archived_needs_a_time_and_no_running_member() {
        let mut state = empty_session_ui_state();
        state.sessions = vec![(
            "a".into(),
            SessionUiFamilyState {
                pinned_at: Some(1.0),
                archived_at: Some(2_000_000_000_000.0),
            },
        )];
        let idle = family("a", "2024-01-01T00:00:00.000Z", false);
        assert!(is_family_archived(&idle, &state, &[]));
        assert!(!is_family_archived(&idle, &state, &["a".to_string()]));
        // A pinned family that is archived is not in the pinned section.
        assert!(!is_family_pinned(&idle, &state, &[]));
        // Running lifts the archive, so the pin applies.
        assert!(is_family_pinned(&idle, &state, &["a".to_string()]));
        // A summary row's time is not trusted to un-archive.
        let summary = family("a", "2030-01-01T00:00:00.000Z", true);
        assert!(is_family_archived(&summary, &state, &[]));
        // An unparsable modified keeps it archived.
        let broken = family("a", "not a date", false);
        assert!(is_family_archived(&broken, &state, &[]));
        // No archivedAt at all.
        let unset = family("b", "2024-01-01T00:00:00.000Z", false);
        assert!(!is_family_archived(&unset, &state, &[]));
    }

    #[test]
    fn kept_open_groups_are_overlaid_before_explicit_choices() {
        let kept: Vec<String> = vec!["a".into(), "b".into()];
        let explicit = vec![("b".to_string(), false)];
        let effective = effective_group_expansion(&explicit, &kept);
        assert_eq!(
            effective,
            vec![("a".to_string(), true), ("b".to_string(), false)]
        );
        // A group an explicit choice covers is forgotten from `keptOpen`.
        assert_eq!(
            forget_kept_open_groups(&kept, Some(&["b".to_string()])),
            vec!["a".to_string()]
        );
        assert!(forget_kept_open_groups(&kept, None).is_empty());
        assert_eq!(
            forget_kept_open_groups(&kept, Some(&["z".to_string()])),
            kept
        );
        // No explicit choices: the kept set is returned unchanged (empty case too).
        assert_eq!(
            effective_group_expansion(&[], &kept),
            vec![("a".to_string(), true), ("b".to_string(), true)]
        );
        assert!(effective_group_expansion(&[], &[]).is_empty());
    }

    #[test]
    fn a_project_name_is_its_last_path_segment_with_both_separators() {
        assert_eq!(project_name_of("/repo"), "repo");
        assert_eq!(project_name_of("/repo/"), "repo");
        assert_eq!(project_name_of("C:\\work\\repo\\"), "repo");
        assert_eq!(project_name_of("/"), "/");
        assert_eq!(project_name_of("//"), "/");
        assert_eq!(project_name_of("C:\\"), "C:");
        assert_eq!(project_name_of("plain"), "plain");
    }
}
