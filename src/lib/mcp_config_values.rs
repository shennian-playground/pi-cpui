//! Translated from pi-web lib/mcp-config-values.ts (mcp core).

pub const WEB_PASSWORD_VARIABLE: &str = "PI_WEB_PASSWORD";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_values_matches_source() {
        assert_eq!(WEB_PASSWORD_VARIABLE, "PI_WEB_PASSWORD");
    }
}
