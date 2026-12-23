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
