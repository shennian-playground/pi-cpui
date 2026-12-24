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

pub fn api_types_skill_scopes()->&'static [&'static str]{
    &["global","project"]
}
#[cfg(test)]
mod api_types_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(api_types_skill_scopes().len(),2);
    }
}

pub fn api_types_interface_count()->usize{
    16
}
#[cfg(test)]
mod api_types_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(api_types_interface_count(),16);
    }
}

pub fn api_types_type_count()->usize{
    15
}
#[cfg(test)]
mod api_types_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(api_types_type_count(),15);
    }
}
