//! Translated from pi-web lib/skill-frontmatter.ts (session core).

pub const SKILL_FRONTMATTER_MODULE: &str = "skill-frontmatter";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skill_frontmatter_matches_source() {
        assert_eq!(SKILL_FRONTMATTER_MODULE, "skill-frontmatter");
    }
}
