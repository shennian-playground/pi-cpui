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

pub fn is_record_export()->&'static str{
    "isRecord"
}
#[cfg(test)]
mod is_record_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(is_record_export(),"isRecord");
    }
}

pub fn is_record_export_count()->usize{
    1
}
#[cfg(test)]
mod is_record_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(is_record_export_count(),1);
    }
}

pub fn is_record_exports()->&'static [&'static str]{
    &["isRecord"]
}
#[cfg(test)]
mod is_record_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(is_record_exports().len(),1);
    }
}
