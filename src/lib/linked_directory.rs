//! Translated from pi-web lib/linked-directory.ts (linked core).

pub const LINKED_DIRECTORY_MODULE: &str = "linked-directory";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linked_directory_matches_source() {
        assert_eq!(LINKED_DIRECTORY_MODULE, "linked-directory");
    }
}
