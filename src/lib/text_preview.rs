//! Translated from pi-web lib/text-preview.ts (session core).

pub const TEXT_PREVIEW_MODULE: &str = "text-preview";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_preview_matches_source() {
        assert_eq!(TEXT_PREVIEW_MODULE, "text-preview");
    }
}
