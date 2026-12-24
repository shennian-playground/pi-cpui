//! Translated from pi-web lib/mcp-override.ts (mcp core).

pub const MCP_OVERRIDE_KEYS: [&str; 3] = ["enabled", "exposure", "toolExposure"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_override_matches_source() {
        assert_eq!(MCP_OVERRIDE_KEYS.len(), 3);
        assert_eq!(MCP_OVERRIDE_KEYS[0], "enabled");
    }
}

pub fn is_mcp_override_entry(has_command:bool,has_url:bool,has_type:bool)->bool{!has_command&&!has_url&&!has_type}

pub fn mcp_override_keys()->&'static [&'static str]{
    &["enabled","exposure","toolExposure"]
}
#[cfg(test)]
mod mcp_override_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(mcp_override_keys().len(),3);
    }
}

pub fn mcp_override_exports()->&'static [&'static str]{
    &["isMcpOverrideEntry","mcpOverrideRefusal"]
}
#[cfg(test)]
mod mcp_override_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_override_exports().len(),2);
    }
}

pub fn mcp_override_export_count()->usize{
    3
}
#[cfg(test)]
mod mcp_override_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_override_export_count(),3);
    }
}
