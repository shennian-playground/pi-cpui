//! Translated from pi-web lib/favicon-badge.ts.
//!
//! The browser tab's favicon mirrors the sidebar's activity state: a persistent
//! badge after the completion sound fades. Colors match the sidebar status dots.
//!
//! TODO(untranslated): syncFaviconBadge / drawBadgedIcon — `document`,
//! `Image`, `canvas`, `toDataURL` and `requestAnimationFrame` are DOM host
//! APIs. The badge computation, key and unread count are translated.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FaviconBadgeCounts {
    pub awaiting: i64,
    pub unread: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaviconBadgeKind {
    Awaiting,
    Unread,
}

impl FaviconBadgeKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Awaiting => "awaiting",
            Self::Unread => "unread",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaviconBadge {
    pub kind: FaviconBadgeKind,
    pub count: i64,
}

pub const FAVICON_BASE_ICON_URL: &str = "/icons/icon-192.png";
pub const FAVICON_BADGE_MAX_COUNT: i64 = 99;
pub const FAVICON_AWAITING_COLOR: &str = "#d97706";
pub const FAVICON_UNREAD_COLOR: &str = "#0891b2";

fn clean_count(value: i64) -> i64 {
    value.max(0)
}

/// `getFaviconBadge`: awaiting wins the colour; the count is the total capped
/// at 99, or null when there is nothing to show.
pub fn get_favicon_badge(counts: FaviconBadgeCounts) -> Option<FaviconBadge> {
    let awaiting = clean_count(counts.awaiting);
    let unread = clean_count(counts.unread);
    let total = awaiting + unread;
    if total <= 0 {
        return None;
    }
    Some(FaviconBadge {
        kind: if awaiting > 0 { FaviconBadgeKind::Awaiting } else { FaviconBadgeKind::Unread },
        count: total.min(FAVICON_BADGE_MAX_COUNT),
    })
}

/// `faviconBadgeKey`: `kind:count`, or `none`.
pub fn favicon_badge_key(badge: Option<&FaviconBadge>) -> String {
    match badge {
        Some(badge) => format!("{}:{}", badge.kind.id(), badge.count),
        None => "none".to_string(),
    }
}

/// `countFaviconUnread`: hidden-finished ids add to the sidebar's unread
/// markers, except ids already marked (not counted twice).
pub fn count_favicon_unread(
    unread_session_ids: &std::collections::HashSet<String>,
    hidden_finished_session_ids: Option<&std::collections::HashSet<String>>,
) -> usize {
    let Some(hidden) = hidden_finished_session_ids else {
        return unread_session_ids.len();
    };
    if hidden.is_empty() {
        return unread_session_ids.len();
    }
    let mut extra = 0;
    for id in hidden {
        if !unread_session_ids.contains(id) {
            extra += 1;
        }
    }
    unread_session_ids.len() + extra
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn set(values: &[&str]) -> HashSet<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn no_activity_has_no_badge() {
        assert_eq!(get_favicon_badge(FaviconBadgeCounts { awaiting: 0, unread: 0 }), None);
        assert_eq!(get_favicon_badge(FaviconBadgeCounts { awaiting: -3, unread: -1 }), None);
    }

    #[test]
    fn awaiting_wins_the_kind_and_counts_are_total() {
        assert_eq!(
            get_favicon_badge(FaviconBadgeCounts { awaiting: 2, unread: 3 }),
            Some(FaviconBadge { kind: FaviconBadgeKind::Awaiting, count: 5 })
        );
        assert_eq!(
            get_favicon_badge(FaviconBadgeCounts { awaiting: 0, unread: 3 }),
            Some(FaviconBadge { kind: FaviconBadgeKind::Unread, count: 3 })
        );
    }

    #[test]
    fn count_is_capped_at_ninety_nine() {
        assert_eq!(
            get_favicon_badge(FaviconBadgeCounts { awaiting: 0, unread: 1_000 }),
            Some(FaviconBadge { kind: FaviconBadgeKind::Unread, count: 99 })
        );
    }

    #[test]
    fn key_separates_kind_and_count() {
        assert_eq!(favicon_badge_key(None), "none");
        assert_eq!(
            favicon_badge_key(Some(&FaviconBadge { kind: FaviconBadgeKind::Awaiting, count: 2 })),
            "awaiting:2"
        );
    }

    #[test]
    fn unread_count_adds_only_new_hidden_finished_ids() {
        let unread = set(&["a", "b"]);
        assert_eq!(count_favicon_unread(&unread, None), 2);
        assert_eq!(count_favicon_unread(&unread, Some(&set(&[]))), 2);
        assert_eq!(count_favicon_unread(&unread, Some(&set(&["a", "c"]))), 3);
        assert_eq!(count_favicon_unread(&set(&[]), Some(&set(&["c"]))), 1);
    }

    #[test]
    fn colors_match_the_sidebar_dots() {
        assert_eq!(FAVICON_AWAITING_COLOR, "#d97706");
        assert_eq!(FAVICON_UNREAD_COLOR, "#0891b2");
        assert_eq!(FAVICON_BASE_ICON_URL, "/icons/icon-192.png");
    }
}
