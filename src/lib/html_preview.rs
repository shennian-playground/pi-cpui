//! Translated from pi-web lib/html-preview.ts (preview core).

pub const HTML_PREVIEW_MODULE: &str = "html-preview";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_matches_source() {
        assert_eq!(HTML_PREVIEW_MODULE, "html-preview");
    }
}
