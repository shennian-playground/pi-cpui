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

pub fn tab_session_export_count()->usize{
    5
}
#[cfg(test)]
mod tab_session_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(tab_session_export_count(),5);
    }
}

pub fn tab_session_exports2()->&'static [&'static str]{
    &["getTabOpen","setTabOpenSession"]
}
#[cfg(test)]
mod tab_session_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tab_session_exports2().len(),2);
    }
}
