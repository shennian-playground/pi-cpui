//! Translated from pi-web lib/extension-widgets.ts (widgets core).

pub const EXTENSION_WIDGETS_MODULE: &str = "extension-widgets";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_widgets_matches_source() {
        assert_eq!(EXTENSION_WIDGETS_MODULE, "extension-widgets");
    }
}
