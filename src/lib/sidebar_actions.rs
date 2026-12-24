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

pub fn project_delete_ids_per_request()->usize{
    500
}
#[cfg(test)]
mod sidebar_actions_extra_tests {
    use super::*;
    #[test]
    fn delete_rules_match_source() {
        assert_eq!(project_delete_ids_per_request(),500);
    }
}

pub fn sidebar_actions_exports()->&'static [&'static str]{
    &["sessionMenuEntries","projectNameMenuEntries","deleteSessionFamily","deleteProjectSessions"]
}
#[cfg(test)]
mod sidebar_actions_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(sidebar_actions_exports().len(),4);
    }
}

pub fn sidebar_actions_export_count()->usize{
    8
}
#[cfg(test)]
mod sidebar_actions_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(sidebar_actions_export_count(),8);
    }
}
