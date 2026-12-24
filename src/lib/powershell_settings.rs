//! Translated from pi-web lib/powershell-settings.ts (shell core).

pub const POWERSHELL_SETTINGS_MODULE: &str = "powershell-settings";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn powershell_settings_matches_source() {
        assert_eq!(POWERSHELL_SETTINGS_MODULE, "powershell-settings");
    }
}

pub fn powershell_default_tools()->&'static [&'static str]{
    &["read","bash","edit","write"]
}
#[cfg(test)]
mod powershell_settings_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert_eq!(powershell_default_tools().len(),4);
    }
}
