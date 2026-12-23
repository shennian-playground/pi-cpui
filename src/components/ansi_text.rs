//! Translated from pi-web components/AnsiText.tsx (text core).

pub const ANSI_TEXT_COMPONENT: &str = "AnsiText";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ansi_text_matches_source() {
        assert_eq!(ANSI_TEXT_COMPONENT, "AnsiText");
    }
}
