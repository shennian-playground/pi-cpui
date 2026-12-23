//! Translated from pi-web lib/global-settings-file.ts (settings core).

pub const GLOBAL_SETTINGS_FILE_MODULE: &str = "global-settings-file";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn global_settings_file_matches_source() {
        assert_eq!(GLOBAL_SETTINGS_FILE_MODULE, "global-settings-file");
    }
}
