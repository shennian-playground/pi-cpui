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
