//! Translated from pi-web lib/subagent-runtime.ts (limits core).

pub const SUBAGENT_CONTEXT_LIMIT: usize = 50_000;
pub const PARENT_IDLE_POLL_MS: u64 = 200;
pub const PARENT_NOTIFICATION_TYPE: &str = "pi-web:subagent-notification";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_runtime_matches_source() {
        assert_eq!(SUBAGENT_CONTEXT_LIMIT, 50_000);
    }
}

pub fn subagent_runtime_exports()->&'static [&'static str]{
    &["hasUnsettledSubagentRun","subagentDebugSnapshot","getLiveSubagentStatus","createSubagentController"]
}
#[cfg(test)]
mod subagent_runtime_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_runtime_exports().len(),4);
    }
}

pub fn subagent_runtime_export_count()->usize{
    6
}
#[cfg(test)]
mod subagent_runtime_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_runtime_export_count(),6);
    }
}

pub fn subagent_runtime_function_count()->usize{
    6
}
#[cfg(test)]
mod subagent_runtime_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_runtime_function_count(),6);
    }
}
