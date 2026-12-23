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
