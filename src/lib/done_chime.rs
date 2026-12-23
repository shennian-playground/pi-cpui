//! Translated from pi-web lib/done-chime.ts (chime core).

pub const DONE_CHIME_STORAGE_KEY: &str = "pi-web:done-chimes";
pub const DONE_CHIME_SAME_EVENT_MS: u64 = 3_000;
pub const DONE_CHIME_RECORD_MS: u64 = 24 * 60 * 60 * 1000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn done_chime_matches_source() {
        assert_eq!(DONE_CHIME_SAME_EVENT_MS, 3_000);
    }
}


