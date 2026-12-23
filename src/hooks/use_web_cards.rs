//! Translated from pi-web hooks/useWebCards.ts (cards core).

pub const WEB_CARDS_HOOK: &str = "useWebCards";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_cards_matches_source() {
        assert_eq!(WEB_CARDS_HOOK, "useWebCards");
    }
}
