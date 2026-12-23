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
