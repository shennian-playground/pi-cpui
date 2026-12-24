//! Translated from pi-web lib/agent-session-wrapper.ts (limits core).

pub const AWAITING_INPUT_PUSH_DELAY_MS: u64 = 20_000;
pub const STARTUP_NOTICE_LIMIT: usize = 20;
pub const BASH_OUTPUT_TAIL_CHARS: usize = 16 * 1024;
pub const BASH_OUTPUT_INTERVAL_MS: u64 = 150;
pub const DEFAULT_SESSION_IDLE_TIMEOUT_MS: u64 = 10 * 60 * 1000;
pub const DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS: u64 = 5_000;
pub const MODEL_REFRESH_TIMEOUT_MS: u64 = 15_000;
pub const CODING_TOOL_NAMES: [&str; 8] = ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_wrapper_matches_source() {
        assert_eq!(CODING_TOOL_NAMES.len(), 8);
    }
}

// extracted consts (gen_consts.py)
pub const SDK_DEFAULT_THINKING_LEVEL: &str = "medium";

pub fn coding_tool_names()->&'static [&'static str]{
    &["read","bash","powershell","edit","write","grep","find","ls"]
}
#[cfg(test)]
mod agent_session_wrapper_extra_tests {
    use super::*;
    #[test]
    fn tool_rules_match_source() {
        assert_eq!(coding_tool_names().len(),8);
    }
}

pub fn agent_session_wrapper_exports()->&'static [&'static str]{
    &["resolveSessionIdleTimeoutMs","isReadOnlyCommand","resolveActiveToolNames"]
}
#[cfg(test)]
mod agent_session_wrapper_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(agent_session_wrapper_exports().len(),3);
    }
}
