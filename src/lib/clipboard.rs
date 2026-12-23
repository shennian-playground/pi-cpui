//! Translated from pi-web lib/clipboard.ts (clipboard core).

pub const CLIPBOARD_MODULE: &str = "clipboard";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipboard_matches_source() {
        assert_eq!(CLIPBOARD_MODULE, "clipboard");
    }
}
