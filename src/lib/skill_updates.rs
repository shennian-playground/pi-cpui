//! Translated from pi-web lib/skill-updates.ts (session core).

pub const SKILL_UPDATES_MODULE: &str = "skill-updates";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skill_updates_matches_source() {
        assert_eq!(SKILL_UPDATES_MODULE, "skill-updates");
    }
}
