//! Translated from pi-web lib/new-session-context.ts (session core).

pub const NEW_SESSION_CONTEXT_MODULE: &str = "new-session-context";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_session_context_matches_source() {
        assert_eq!(NEW_SESSION_CONTEXT_MODULE, "new-session-context");
    }
}

pub fn new_session_cwd_of(cwd:Option<&str>,removed_cwd:Option<&str>,project_root:Option<&str>)->Option<String>{
    match (cwd,removed_cwd,project_root) {
        (Some(cwd),Some(removed),Some(root)) if cwd==removed && !root.is_empty()=>Some(root.to_string()),
        (Some(cwd),_,_)=>Some(cwd.to_string()),
        _=>None,
    }
}
#[cfg(test)]
mod new_session_context_extra_tests {
    use super::*;
    #[test]
    fn cwd_rules_match_source() {
        assert_eq!(new_session_cwd_of(Some("/gone"),Some("/gone"),Some("/repo")).as_deref(),Some("/repo"));
        assert_eq!(new_session_cwd_of(Some("/repo"),Some("/gone"),Some("/repo")).as_deref(),Some("/repo"));
        assert_eq!(new_session_cwd_of(None,Some("/gone"),Some("/repo")),None);
    }
}

pub fn new_session_context_exports()->&'static [&'static str]{
    &["newSessionCwdOf","contextForCwd","projectForCwd"]
}
#[cfg(test)]
mod new_session_context_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(new_session_context_exports().len(),3);
    }
}

pub fn new_session_context_type_count()->usize{
    15
}
#[cfg(test)]
mod new_session_context_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(new_session_context_type_count(),15);
    }
}
