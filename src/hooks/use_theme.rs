//! Translated from pi-web hooks/useTheme.ts (storage core).

pub const THEME_STORAGE_KEY: &str = "pi-theme";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_matches_source() {
        assert_eq!(THEME_STORAGE_KEY, "pi-theme");
    }
}
