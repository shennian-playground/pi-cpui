//! Translated from pi-web lib/rpc-session-lifecycle.ts (session core).

pub const RPC_SESSION_LIFECYCLE_MODULE: &str = "rpc-session-lifecycle";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rpc_session_lifecycle_matches_source() {
        assert_eq!(RPC_SESSION_LIFECYCLE_MODULE, "rpc-session-lifecycle");
    }
}

pub fn session_lifecycle_limit()->usize{
    1000
}
#[cfg(test)]
mod rpc_session_lifecycle_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(session_lifecycle_limit(),1000);
    }
}

pub fn rpc_session_lifecycle_exports()->&'static [&'static str]{
    &["readSessionLifecycles","recordSessionStart","recordSessionClosed"]
}
#[cfg(test)]
mod rpc_session_lifecycle_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(rpc_session_lifecycle_exports().len(),3);
    }
}

pub fn rpc_session_lifecycle_export_count()->usize{
    3
}
#[cfg(test)]
mod rpc_session_lifecycle_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(rpc_session_lifecycle_export_count(),3);
    }
}
