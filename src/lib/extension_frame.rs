//! Translated from pi-web lib/extension-frame.ts (frame core).

pub const MAX_EXTENSION_FRAME_COLUMNS: usize = 400;
pub const FOOTER_DATA_MODULE: &str = "dist/core/footer-data-provider.js";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_frame_matches_source() {
        assert_eq!(MAX_EXTENSION_FRAME_COLUMNS, 400);
    }
}
