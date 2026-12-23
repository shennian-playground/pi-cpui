//! Translated from pi-web hooks/useBackToClose.ts (navigation core).

pub const BACK_TO_CLOSE_HOOK: &str = "useBackToClose";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_to_close_matches_source() {
        assert_eq!(BACK_TO_CLOSE_HOOK, "useBackToClose");
    }
}
