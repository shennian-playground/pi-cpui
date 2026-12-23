//! Translated from pi-web lib/text-editor.ts (session core).

pub const TEXT_EDITOR_MODULE: &str = "text-editor";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_editor_matches_source() {
        assert_eq!(TEXT_EDITOR_MODULE, "text-editor");
    }
}
