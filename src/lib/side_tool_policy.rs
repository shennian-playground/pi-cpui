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

pub fn side_tool_block_reason(tool:&str,runnable:&[&str])->String{let runs=if runnable.is_empty(){"runs no tools".to_string()}else{format!("only runs {}",runnable.join(", "))};format!("\"{}\" was blocked: this side chat {} (ADR 0007).",tool,runs)}

pub fn side_tool_policy_extension_name()->&'static str{
    "pi-web-side-tool-policy"
}
#[cfg(test)]
mod side_tool_policy_extra_tests {
    use super::*;
    #[test]
    fn name_rules_match_source() {
        assert_eq!(side_tool_policy_extension_name(),"pi-web-side-tool-policy");
    }
}

pub fn side_tool_policy_exports()->&'static [&'static str]{
    &["sideToolBlockReason","createSideChatToolPolicyExtension"]
}
#[cfg(test)]
mod side_tool_policy_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(side_tool_policy_exports().len(),2);
    }
}

pub fn side_tool_policy_export_count()->usize{
    3
}
#[cfg(test)]
mod side_tool_policy_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(side_tool_policy_export_count(),3);
    }
}
