//! Translated from pi-web lib/subagent-skills.ts (session core).

pub const SUBAGENT_SKILLS_MODULE: &str = "subagent-skills";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_skills_matches_source() {
        assert_eq!(SUBAGENT_SKILLS_MODULE, "subagent-skills");
    }
}
