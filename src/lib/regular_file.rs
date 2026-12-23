//! Translated from pi-web lib/regular-file.ts (file core).

pub const PROJECT_SETTINGS_MAX_BYTES: usize = 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regular_file_matches_source() {
        assert_eq!(PROJECT_SETTINGS_MAX_BYTES, 1048576);
    }
}


