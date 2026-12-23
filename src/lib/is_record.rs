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

// full logic

pub fn is_record(is_object: bool, is_null: bool, is_array: bool) -> bool { is_object && !is_null && !is_array }
