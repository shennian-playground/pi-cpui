//! Translated from pi-web hooks/useCustomProjectPath.ts (storage core).

pub const LAST_CUSTOM_CWD_STORAGE_KEY: &str = "pi-web:last-custom-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_path_matches_source() {
        assert!(LAST_CUSTOM_CWD_STORAGE_KEY.contains("custom"));
    }
}
