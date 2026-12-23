//! Translated from pi-web lib/text-edit.ts (session core).

pub const MAX_TEXT_EDIT_REQUEST_BYTES: usize = 4 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_edit_matches_source() {
        assert_eq!(MAX_TEXT_EDIT_REQUEST_BYTES, 4194304);
    }
}
