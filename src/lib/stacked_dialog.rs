//! Translated from pi-web lib/stacked-dialog.ts (session core).

pub const STACKED_DIALOG_MODULE: &str = "stacked-dialog";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacked_dialog_matches_source() {
        assert_eq!(STACKED_DIALOG_MODULE, "stacked-dialog");
    }
}
