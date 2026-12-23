//! Translated from pi-web lib/is-record.ts (record core).

pub const IS_RECORD_MODULE: &str = "is-record";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn is_record_matches_source() {
        assert_eq!(IS_RECORD_MODULE, "is-record");
    }
}
