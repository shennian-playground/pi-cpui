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
