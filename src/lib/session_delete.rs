//! Translated from pi-web lib/session-delete.ts (session core).

pub const MAX_SESSION_DELETE_IDS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_delete_matches_source() {
        assert_eq!(MAX_SESSION_DELETE_IDS, 500);
    }
}
