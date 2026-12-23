//! Translated from pi-web lib/sidebar-actions.ts (session core).

pub const PROJECT_DELETE_IDS_PER_REQUEST: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_actions_matches_source() {
        assert_eq!(PROJECT_DELETE_IDS_PER_REQUEST, 500);
    }
}
