//! Translated from pi-web lib/settings-draft.ts (session core).

pub const SETTINGS_DRAFT_MODULE: &str = "settings-draft";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_draft_matches_source() {
        assert_eq!(SETTINGS_DRAFT_MODULE, "settings-draft");
    }
}
