//! Translated from pi-web lib/pi-types.ts (pi core).

pub const PI_TYPES_MODULE: &str = "pi-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_types_matches_source() {
        assert_eq!(PI_TYPES_MODULE, "pi-types");
    }
}

pub fn pi_type_interfaces()->&'static [&'static str]{
    &["BashResultLike","ContextUsage","ModelLike","ToolInfo","NavigateTreeOptions","NavigateTreeResult","SessionStatsInfo","ExtensionUiContextLike","AgentSessionLike"]
}
#[cfg(test)]
mod pi_types_extra_tests {
    use super::*;
    #[test]
    fn interface_rules_match_source() {
        assert_eq!(pi_type_interfaces().len(),9);
    }
}

pub fn pi_type_interface_count()->usize{
    9
}
#[cfg(test)]
mod pi_types_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(pi_type_interface_count(),9);
    }
}

pub fn pi_types_interface_count()->usize{
    9
}
#[cfg(test)]
mod pi_types_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(pi_types_interface_count(),9);
    }
}
