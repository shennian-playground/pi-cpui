//! Translated from pi-web lib/entry-labels.ts (labels core).

pub const ENTRY_LABELS_MODULE: &str = "entry-labels";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_labels_matches_source() {
        assert_eq!(ENTRY_LABELS_MODULE, "entry-labels");
    }
}
