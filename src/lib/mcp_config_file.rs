//! Translated from pi-web lib/mcp-config-file.ts (limits core).

pub const MAX_LINK_HOPS: usize = 40;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_file_matches_source() {
        assert_eq!(MAX_LINK_HOPS, 40);
    }
}

pub fn mcp_global_config_mode()->u32{
    0o600
}
#[cfg(test)]
mod mcp_config_file_extra_tests {
    use super::*;
    #[test]
    fn mode_rules_match_source() {
        assert_eq!(mcp_global_config_mode(),0o600);
    }
}
