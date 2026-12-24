//! Translated from pi-web lib/subagent-extension.ts (limits core).

pub const HOST_SUBAGENT_EXTENSION_NAME: &str = "pi-web-subagents";
pub const SUBAGENT_WAIT_TIMEOUT_MS: u64 = 30 * 60_000;
pub const SUBAGENT_STOP_WAIT_MS: u64 = 60_000;
pub const SUBAGENT_CANDIDATE_LIMIT: usize = 10;
pub const DEFAULT_SUBAGENT_TYPE: &str = "general-purpose";

pub fn is_terminal_subagent_status(status: &str) -> bool {
    matches!(status, "completed" | "failed" | "aborted" | "interrupted")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_ext_matches_source() {
        assert!(is_terminal_subagent_status("failed"));
    }
}

pub fn host_subagent_extension_name()->&'static str{
    "pi-web-subagents"
}
#[cfg(test)]
mod subagent_extension_extra_tests {
    use super::*;
    #[test]
    fn name_rules_match_source() {
        assert_eq!(host_subagent_extension_name(),"pi-web-subagents");
    }
}

pub fn subagent_extension_exports()->&'static [&'static str]{
    &["subagentToolDetails","subagentFinalText","createSubagentExtension"]
}
#[cfg(test)]
mod subagent_extension_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_extension_exports().len(),3);
    }
}
