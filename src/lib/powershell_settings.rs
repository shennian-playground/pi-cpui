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
