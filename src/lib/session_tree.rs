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
