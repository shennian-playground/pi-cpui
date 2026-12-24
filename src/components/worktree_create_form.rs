//! Translated from pi-web components/WorktreeCreateForm.tsx (form core).

pub const WORKTREE_CREATE_FORM_COMPONENT: &str = "WorktreeCreateForm";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worktree_create_form_matches_source() {
        assert_eq!(WORKTREE_CREATE_FORM_COMPONENT, "WorktreeCreateForm");
    }
}

pub fn worktree_can_submit(branch:&str,busy:bool)->bool{
    !branch.trim().is_empty() && !busy
}
#[cfg(test)]
mod worktree_create_form_extra_tests {
    use super::*;
    #[test]
    fn submit_rules_match_source() {
        assert!(worktree_can_submit(" feature ",false));
        assert!(!worktree_can_submit(" ",false));
    }
}
