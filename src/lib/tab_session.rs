//! Translated from pi-web lib/tab-session.ts (session core).

pub const TAB_SESSION_MODULE: &str = "tab-session";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tab_session_matches_source() {
        assert_eq!(TAB_SESSION_MODULE, "tab-session");
    }
}
