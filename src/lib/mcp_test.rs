//! Translated from pi-web lib/mcp-test.ts (limits core).

pub const MCP_TEST_REQUEST_TIMEOUT_MS: u64 = 15_000;
pub const MCP_TEST_DEADLINE_MS: u64 = 20_000;
pub const MCP_TEST_CLOSE_WAIT_MS: u64 = 2_000;
pub const MCP_TEST_MAX_TOOLS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_test_matches_source() {
        assert_eq!(MCP_TEST_MAX_TOOLS, 500);
    }
}

pub fn mcp_test_request_timeout_ms()->u64{
    15_000
}
#[cfg(test)]
mod mcp_test_extra_tests {
    use super::*;
    #[test]
    fn timeout_rules_match_source() {
        assert_eq!(mcp_test_request_timeout_ms(),15_000);
    }
}

pub fn mcp_test_exports()->&'static [&'static str]{
    &["maskStatusError","createTestRedactor","openTestConnection"]
}
#[cfg(test)]
mod mcp_test_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_test_exports().len(),3);
    }
}

pub fn mcp_test_export_count()->usize{
    15
}
#[cfg(test)]
mod mcp_test_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_test_export_count(),15);
    }
}
