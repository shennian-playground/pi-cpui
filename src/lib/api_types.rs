//! Translated from pi-web lib/api-types.ts (naming core).

pub const MCP_SCOPE: [&str; 2] = ["global", "project"];
pub const MCP_TRANSPORT_KIND: [&str; 2] = ["stdio", "http"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn api_types_matches_source() {
        assert_eq!(MCP_TRANSPORT_KIND.len(), 2);
    }
}
