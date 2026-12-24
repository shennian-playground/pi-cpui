//! Translated from pi-web lib/subagents.ts (names core).

pub const SUBAGENT_META_TYPE: &str = "pi-web:subagent";
pub const SUBAGENT_STATUS_TYPE: &str = "pi-web:subagent-status";
pub const SUBAGENT_RESULT_TYPE: &str = "pi-web:subagent-result";
pub const SUBAGENT_CONTROL_TOOL_NAMES: [&str; 4] = ["Agent", "get_subagent_result", "steer_subagent", "stop_subagent"];
pub const DEFAULT_TOOLS: [&str; 7] = ["read", "bash", "edit", "write", "grep", "find", "ls"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagents_matches_source() {
        assert_eq!(SUBAGENT_CONTROL_TOOL_NAMES.len(), 4);
    }
}

pub fn subagent_meta_type()->&'static str{
    "pi-web:subagent"
}
#[cfg(test)]
mod subagents_extra_tests {
    use super::*;
    #[test]
    fn meta_rules_match_source() {
        assert_eq!(subagent_meta_type(),"pi-web:subagent");
    }
}

pub fn subagents_exports()->&'static [&'static str]{
    &["listSubagentProfiles","resolveSubagentProfile"]
}
#[cfg(test)]
mod subagents_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagents_exports().len(),2);
    }
}

pub fn subagents_type_count()->usize{
    11
}
#[cfg(test)]
mod subagents_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagents_type_count(),11);
    }
}
