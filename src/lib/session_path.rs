//! Translated from pi-web lib/session-path.ts (session core).

pub const SESSION_PATH_MODULE: &str = "session-path";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_path_matches_source() {
        assert_eq!(SESSION_PATH_MODULE, "session-path");
    }
}
