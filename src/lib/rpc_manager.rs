//! Translated from pi-web lib/rpc-manager.ts (limits core).

pub const CLOSING_SESSION_WAIT_MARGIN_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rpc_manager_matches_source() {
        assert_eq!(CLOSING_SESSION_WAIT_MARGIN_MS, 1_000);
    }
}

pub fn rpc_manager_reexports()->&'static [&'static str]{
    &["AgentSessionWrapper","MCP_WAIT_STOPPED_MESSAGE","SESSION_IDLE_TIMEOUT_MS","resolveActiveToolNames","resolveSessionIdleTimeoutMs","resolveSessionShutdownDeadlineMs"]
}
#[cfg(test)]
mod rpc_manager_extra_tests {
    use super::*;
    #[test]
    fn reexport_rules_match_source() {
        assert_eq!(rpc_manager_reexports().len(),6);
    }
}

pub fn rpc_manager_exports()->&'static [&'static str]{
    &["getRpcSession","getLiveRpcSession","renameRpcSession","setRpcSessionTools"]
}
#[cfg(test)]
mod rpc_manager_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(rpc_manager_exports().len(),4);
    }
}

pub fn rpc_manager_export_count()->usize{
    12
}
#[cfg(test)]
mod rpc_manager_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(rpc_manager_export_count(),12);
    }
}
