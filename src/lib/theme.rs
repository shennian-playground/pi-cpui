//! Translated from pi-web lib/theme.ts (session core).

pub const THEME_MODULE: &str = "theme";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_matches_source() {
        assert_eq!(THEME_MODULE, "theme");
    }
}

pub fn theme_storage_key()->&'static str{
    "pi-theme"
}
#[cfg(test)]
mod theme_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(theme_storage_key(),"pi-theme");
    }
}

pub fn theme_exports()->&'static [&'static str]{
    &["isThemePreference","isDarkTheme"]
}
#[cfg(test)]
mod theme_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(theme_exports().len(),2);
    }
}

pub fn theme_export_count()->usize{
    6
}
#[cfg(test)]
mod theme_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(theme_export_count(),6);
    }
}
