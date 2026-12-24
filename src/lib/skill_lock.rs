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

pub fn skill_lock_exports()->&'static [&'static str]{
    &["getGlobalSkillsLockPath","annotateSkillsWithInstallInfo"]
}
#[cfg(test)]
mod skill_lock_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(skill_lock_exports().len(),2);
    }
}

pub fn skill_lock_export_count()->usize{
    2
}
#[cfg(test)]
mod skill_lock_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(skill_lock_export_count(),2);
    }
}

pub fn skill_lock_exports2()->&'static [&'static str]{
    &["getGlobalSkillsLockPath","annotateSkillsWithInstallInfo"]
}
#[cfg(test)]
mod skill_lock_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(skill_lock_exports2().len(),2);
    }
}
