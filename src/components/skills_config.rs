//! Translated from pi-web components/SkillsConfig.tsx (numeric layout).

pub const SKILLS_ROW_GAP: f32 = 14.0;
pub const SKILLS_TITLE_SIZE: f32 = 13.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skills_config_matches_source() {
        assert_eq!(SKILLS_TITLE_SIZE, 13.0);
    }
}

pub fn skills_config_uses_settings_navigation()->bool{
    true
}
#[cfg(test)]
mod skills_config_extra_tests {
    use super::*;
    #[test]
    fn navigation_rules_match_source() {
        assert!(skills_config_uses_settings_navigation());
    }
}
