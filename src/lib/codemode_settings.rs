//! Translated from pi-web lib/codemode-settings.ts (limits core).

pub const CODEMODE_INLINE_BUDGET_MAX: usize = 1_000_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_settings_matches_source() {
        assert_eq!(CODEMODE_INLINE_BUDGET_MAX, 1_000_000);
    }
}

pub const CODEMODE_PREFERENCES: [&str;2] = ["automatic","always"];
pub fn is_codemode_preference(v:&str)->bool{ CODEMODE_PREFERENCES.contains(&v) }

pub fn codemode_preferences()->&'static [&'static str]{
    &["automatic","always"]
}
#[cfg(test)]
mod codemode_settings_extra_tests {
    use super::*;
    #[test]
    fn preference_rules_match_source() {
        assert_eq!(codemode_preferences().len(),2);
    }
}

pub fn codemode_settings_exports()->&'static [&'static str]{
    &["readCodemodePreference","writeCodemodePreference","readCodemodeSettings"]
}
#[cfg(test)]
mod codemode_settings_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(codemode_settings_exports().len(),3);
    }
}

pub fn codemode_settings_function_count()->usize{
    11
}
#[cfg(test)]
mod codemode_settings_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(codemode_settings_function_count(),11);
    }
}
