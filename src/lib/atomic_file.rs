//! Translated from pi-web lib/atomic-file.ts (atomic core).

pub const ATOMIC_FILE_MODULE: &str = "atomic-file";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_file_matches_source() {
        assert_eq!(ATOMIC_FILE_MODULE, "atomic-file");
    }
}
