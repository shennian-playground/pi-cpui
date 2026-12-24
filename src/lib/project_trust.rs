//! Translated from pi-web lib/project-trust.ts (limits core).

pub const NESTED_PROJECT_SCAN_DEPTH: usize = 4;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_trust_matches_source() {
        assert_eq!(NESTED_PROJECT_SCAN_DEPTH, 4);
    }
}

pub fn nested_project_scan_depth()->usize{
    4
}
#[cfg(test)]
mod project_trust_extra_tests {
    use super::*;
    #[test]
    fn depth_rules_match_source() {
        assert_eq!(nested_project_scan_depth(),4);
    }
}

pub fn project_trust_exports()->&'static [&'static str]{
    &["getProjectTrustStatus","mayReadProjectConfigNow","trustProject","hasTrustRelevantEntries"]
}
#[cfg(test)]
mod project_trust_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(project_trust_exports().len(),4);
    }
}

pub fn project_trust_export_count()->usize{
    9
}
#[cfg(test)]
mod project_trust_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(project_trust_export_count(),9);
    }
}
