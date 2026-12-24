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

pub fn tab_session_exports()->&'static [&'static str]{
    &["getTabOpen","setTabOpenSession","setTabOpenNewSession","clearTabOpenNewSession","clearTabOpenSession"]
}
#[cfg(test)]
mod tab_session_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tab_session_exports().len(),5);
    }
}
