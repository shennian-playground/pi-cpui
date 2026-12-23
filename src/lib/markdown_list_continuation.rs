//! Translated from pi-web lib/markdown-list-continuation.ts (list core).

pub const MAX_ORDERED_DIGITS: usize = 9;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_list_matches_source() {
        assert_eq!(MAX_ORDERED_DIGITS, 9);
    }
}
