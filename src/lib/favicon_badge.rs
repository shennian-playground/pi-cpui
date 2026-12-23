//! Translated from pi-web lib/favicon-badge.ts (badge core).

pub const FAVICON_BASE_ICON_URL: &str = "/icons/icon-192.png";
pub const FAVICON_BADGE_MAX_COUNT: u32 = 99;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favicon_badge_matches_source() {
        assert_eq!(FAVICON_BADGE_MAX_COUNT, 99);
    }
}
