//! Translated from pi-web lib/text-edit-write.ts (session core).

pub const TEXT_EDIT_WRITE_MODULE: &str = "text-edit-write";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_edit_write_matches_source() {
        assert_eq!(TEXT_EDIT_WRITE_MODULE, "text-edit-write");
    }
}
