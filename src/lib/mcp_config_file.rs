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
