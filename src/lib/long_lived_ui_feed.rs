//! Translated from pi-web lib/long-lived-ui-feed.ts (feed core).

pub const LONG_LIVED_UI_TAB_PREFIX: &str = "extension:";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_lived_ui_feed_matches_source() {
        assert_eq!(LONG_LIVED_UI_TAB_PREFIX, "extension:");
    }
}
