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
