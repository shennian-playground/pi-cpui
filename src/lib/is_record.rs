//! Translated from pi-web lib/is-record.ts.

use crate::lib::codemode_settings::SettingsValue;

/// `isRecord`: a plain object, not null and not an array.
pub fn is_record(value: &SettingsValue) -> bool {
    matches!(value, SettingsValue::Object(_))
}

/// The same test for an optional value (`undefined` is not a record).
pub fn is_record_option(value: Option<&SettingsValue>) -> bool {
    value.map(is_record).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn only_objects_are_records() {
        assert!(is_record(&SettingsValue::Object(BTreeMap::new())));
        assert!(!is_record(&SettingsValue::Array(vec![])));
        assert!(!is_record(&SettingsValue::Null));
        assert!(!is_record(&SettingsValue::Undefined));
        assert!(!is_record(&SettingsValue::Number(1.0)));
        assert!(!is_record(&SettingsValue::String("x".into())));
        assert!(is_record_option(Some(&SettingsValue::Object(BTreeMap::new()))));
        assert!(!is_record_option(None));
    }
}
