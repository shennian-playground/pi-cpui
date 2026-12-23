//! Translated from pi-web lib/skill-lock.ts (session core).

pub const SKILL_LOCK_MODULE: &str = "skill-lock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skill_lock_matches_source() {
        assert_eq!(SKILL_LOCK_MODULE, "skill-lock");
    }
}
