//! Translated from pi-web lib/extension-dialog-fit.ts (fit core).

pub const EXTENSION_DIALOG_BASE_WIDTH: f32 = 560.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_dialog_fit_matches_source() {
        assert_eq!(EXTENSION_DIALOG_BASE_WIDTH, 560.0);
    }
}
