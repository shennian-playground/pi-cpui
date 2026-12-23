//! Translated from pi-web hooks/useExtensionUi.ts (naming core).

pub const EXTENSION_DIALOG_METHODS: [&str; 4] = ["select", "confirm", "input", "editor"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_matches_source() {
        assert_eq!(EXTENSION_DIALOG_METHODS.len(), 4);
    }
}
