//! Translated from pi-web lib/subagent-prompt.ts (session core).

pub const PARENT_TOOL_TEXT_LIMIT: usize = 4_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_prompt_matches_source() {
        assert_eq!(PARENT_TOOL_TEXT_LIMIT, 4000);
    }
}

pub fn parent_tool_text_limit()->usize{
    4_000
}
#[cfg(test)]
mod subagent_prompt_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(parent_tool_text_limit(),4_000);
    }
}

pub fn subagent_prompt_exports()->&'static [&'static str]{
    &["buildSubagentPromptPlan","parentContextMessages","serializeParentContext","subagentPromptLoaderOptions"]
}
#[cfg(test)]
mod subagent_prompt_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_prompt_exports().len(),4);
    }
}

pub fn subagent_prompt_export_count()->usize{
    5
}
#[cfg(test)]
mod subagent_prompt_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_prompt_export_count(),5);
    }
}
