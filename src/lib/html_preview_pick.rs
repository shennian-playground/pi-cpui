//! Translated from pi-web lib/html-preview-pick.ts (pick core).

pub const HTML_PICK_ATTRIBUTE: &str = "data-pi-l";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_pick_matches_source() {
        assert_eq!(HTML_PICK_ATTRIBUTE, "data-pi-l");
    }
}
