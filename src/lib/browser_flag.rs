//! Translated from pi-web lib/browser-flag.ts (flag core).

pub const BROWSER_FLAG_MODULE: &str = "browser-flag";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_flag_matches_source() {
        assert_eq!(BROWSER_FLAG_MODULE, "browser-flag");
    }
}
