//! Translated from pi-web lib/side-tool-policy.ts (session core).

pub const SIDE_TOOL_POLICY_EXTENSION_NAME: &str = "pi-web-side-tool-policy";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_tool_policy_matches_source() {
        assert_eq!(SIDE_TOOL_POLICY_EXTENSION_NAME, "pi-web-side-tool-policy");
    }
}
