//! Translated from pi-web lib/edit-preview.ts (preview core).

pub const EDIT_PREVIEW_CONTEXT_LINES: usize = 4;
pub const EDIT_PREVIEW_MAX_ROWS: usize = 1000;
pub const EDIT_PREVIEW_MAX_LINE_CHARS: usize = 4000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_preview_matches_source() {
        assert_eq!(EDIT_PREVIEW_CONTEXT_LINES, 4);
        assert_eq!(EDIT_PREVIEW_MAX_ROWS, 1000);
    }
}


