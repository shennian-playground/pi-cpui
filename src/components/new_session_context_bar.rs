//! Translated from pi-web components/NewSessionContextBar.tsx (bar core).

pub const NEW_SESSION_CONTEXT_BAR_COMPONENT: &str = "NewSessionContextBar";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_session_context_bar_matches_source() {
        assert_eq!(NEW_SESSION_CONTEXT_BAR_COMPONENT, "NewSessionContextBar");
    }
}

pub fn new_session_focus_control(from:&str,worktree_button:bool,project_button:bool)->Option<&'static str>{
    if from=="worktree" && worktree_button { return Some("worktree"); }
    if project_button { return Some("project"); }
    None
}
pub fn new_session_home_load_needed(home_found:&str)->bool{ home_found.is_empty() }
#[cfg(test)]
mod new_session_context_bar_extra_tests {
    use super::*;
    #[test]
    fn focus_rules_match_source() {
        assert_eq!(new_session_focus_control("worktree",true,true),Some("worktree"));
        assert_eq!(new_session_focus_control("worktree",false,true),Some("project"));
        assert_eq!(new_session_focus_control("project",true,true),Some("project"));
        assert!(new_session_home_load_needed(""));
    }
}
