//! Translated from pi-web lib/settings-draft.ts, function by function with a
//! small `DraftValue` JSON model standing in for `unknown`:
//! `sameSettingsDraft(left, right)` — identical values are equal; if either
//! side is an array both must be arrays of the same length and every element
//! compares recursively (arrays keep their order, because a provider's model
//! list is ordered); otherwise both must be records (`isRecord`), and after
//! dropping keys whose value is `undefined` the key counts must match and
//! every remaining key must be present on the right (`Object.hasOwn`) with an
//! equal value — key order never matters and an `undefined` key equals an
//! absent one, as in JSON. `sameModelsConfigDraft(left, right)` compares
//! `modelsConfigSnapshot(left)` with `modelsConfigSnapshot(right)`, where
//! `modelsConfigSnapshot` returns `normalizeContextWindowOverrides(config)` and
//! falls back to `config` itself when that throws: save writes a context
//! window typed as text as the number pi stores, so both sides are compared in
//! that shape, while a draft Save refuses keeps its typed form and still reads
//! as a change.
//!
//! Integration: `isRecord` (lib/is-record.ts) and
//! `normalizeContextWindowOverrides` (lib/model-context.ts) are other files of
//! this same line; the snapshot's try/fallback is a parameter here.

pub const MODULE: &str = "lib/settings-draft.ts";

/// The JSON-like value model the drafts are made of. `Number` keeps `f64`
/// and `Int` keeps an exact integer, so a typed `"128000"` string can be told
/// from the stored `128000` number, as the source's snapshot knows.
#[derive(Debug, Clone, PartialEq)]
pub enum DraftValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<DraftValue>),
    /// Keys in insertion order, values may be `Undefined` (treated as absent).
    Object(Vec<(String, DraftValue)>),
}

impl DraftValue {
    pub fn is_record(&self) -> bool {
        matches!(self, DraftValue::Object(_))
    }

    /// `Object.keys(value).filter((key) => value[key] !== undefined)`.
    fn defined_entries(&self) -> Vec<(&str, &DraftValue)> {
        match self {
            DraftValue::Object(entries) => entries
                .iter()
                .filter(|(_, value)| !matches!(value, DraftValue::Undefined))
                .map(|(key, value)| (key.as_str(), value))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// `Object.hasOwn(right, key)`.
    fn own_value(&self, key: &str) -> Option<&DraftValue> {
        match self {
            DraftValue::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }
}

/// `sameSettingsDraft(left, right)`: deep equality where key order never
/// matters, an `undefined` key equals an absent one, and arrays keep their
/// order.
pub fn same_settings_draft(left: &DraftValue, right: &DraftValue) -> bool {
    if left == right {
        return true;
    }
    if matches!(left, DraftValue::Array(_)) || matches!(right, DraftValue::Array(_)) {
        return match (left, right) {
            (DraftValue::Array(a), DraftValue::Array(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b.iter())
                        .all(|(value, other)| same_settings_draft(value, other))
            }
            _ => false,
        };
    }
    if !left.is_record() || !right.is_record() {
        return false;
    }
    let left_keys = left.defined_entries();
    let right_keys = right.defined_entries();
    if left_keys.len() != right_keys.len() {
        return false;
    }
    left_keys.iter().all(|(key, value)| {
        right
            .own_value(key)
            .map(|other| same_settings_draft(value, other))
            .unwrap_or(false)
    })
}

/// `modelsConfigSnapshot(config)`: `normalizeContextWindowOverrides(config)`,
/// or `config` unchanged when the normalizer throws.
pub fn models_config_snapshot(
    config: &DraftValue,
    normalize: impl Fn(&DraftValue) -> Result<DraftValue, String>,
) -> DraftValue {
    match normalize(config) {
        Ok(snapshot) => snapshot,
        Err(_) => config.clone(),
    }
}

/// `sameModelsConfigDraft(left, right)`: both sides compared in their
/// normalized (stored) shape; a draft the normalizer refuses keeps its typed
/// form.
pub fn same_models_config_draft(
    left: &DraftValue,
    right: &DraftValue,
    normalize: impl Fn(&DraftValue) -> Result<DraftValue, String>,
) -> bool {
    let left_snapshot = models_config_snapshot(left, &normalize);
    let right_snapshot = models_config_snapshot(right, &normalize);
    same_settings_draft(&left_snapshot, &right_snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(entries: &[(&str, DraftValue)]) -> DraftValue {
        DraftValue::Object(
            entries
                .iter()
                .map(|(key, value)| ((*key).to_string(), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn identical_values_are_equal() {
        assert!(same_settings_draft(
            &DraftValue::Text("a".into()),
            &DraftValue::Text("a".into())
        ));
        assert!(same_settings_draft(&DraftValue::Null, &DraftValue::Null));
        // Different types are not.
        assert!(!same_settings_draft(
            &DraftValue::Text("1".into()),
            &DraftValue::Number(1.0)
        ));
    }

    #[test]
    fn key_order_never_matters() {
        let left = object(&[
            ("a", DraftValue::Number(1.0)),
            ("b", DraftValue::Text("x".into())),
        ]);
        let right = object(&[
            ("b", DraftValue::Text("x".into())),
            ("a", DraftValue::Number(1.0)),
        ]);
        assert!(same_settings_draft(&left, &right));
    }

    #[test]
    fn an_undefined_key_equals_an_absent_one() {
        let left = object(&[
            ("a", DraftValue::Number(1.0)),
            ("b", DraftValue::Undefined),
        ]);
        let right = object(&[("a", DraftValue::Number(1.0))]);
        assert!(same_settings_draft(&left, &right));
        // Both empty: equal.
        let left = object(&[("b", DraftValue::Undefined)]);
        let right = object(&[]);
        assert!(same_settings_draft(&left, &right));
        // A defined value and an undefined one differ.
        let left = object(&[("b", DraftValue::Undefined)]);
        let right = object(&[("b", DraftValue::Number(0.0))]);
        assert!(!same_settings_draft(&left, &right));
    }

    #[test]
    fn arrays_keep_their_order() {
        let left = DraftValue::Array(vec![
            DraftValue::Text("a".into()),
            DraftValue::Text("b".into()),
        ]);
        let right = DraftValue::Array(vec![
            DraftValue::Text("b".into()),
            DraftValue::Text("a".into()),
        ]);
        assert!(!same_settings_draft(&left, &right));
        let same = DraftValue::Array(vec![
            DraftValue::Text("a".into()),
            DraftValue::Text("b".into()),
        ]);
        assert!(same_settings_draft(&left, &same));
        // Different lengths differ.
        let shorter = DraftValue::Array(vec![DraftValue::Text("a".into())]);
        assert!(!same_settings_draft(&left, &shorter));
        // An array is never a record.
        assert!(!same_settings_draft(&left, &object(&[])));
    }

    #[test]
    fn nested_records_compare_recursively() {
        let left = object(&[(
            "provider",
            object(&[("name", DraftValue::Text("x".into()))]),
        )]);
        let right = object(&[(
            "provider",
            object(&[("name", DraftValue::Text("y".into()))]),
        )]);
        assert!(!same_settings_draft(&left, &right));
    }

    #[test]
    fn the_models_snapshot_normalizes_or_keeps_the_draft() {
        // A normalizer that turns a typed text context window into a number:
        // the draft saves as the stored shape.
        let normalize = |value: &DraftValue| -> Result<DraftValue, String> {
            match value {
                DraftValue::Text(text) if text == "128000" => {
                    Ok(DraftValue::Number(128000.0))
                }
                _ => Err("refused".into()),
            }
        };
        let typed = DraftValue::Text("128000".into());
        let saved = DraftValue::Number(128000.0);
        assert_eq!(
            models_config_snapshot(&typed, normalize),
            DraftValue::Number(128000.0)
        );
        // Normalized, the typed draft equals the stored one.
        assert!(same_models_config_draft(&typed, &saved, normalize));
        // A draft the normalizer refuses keeps its typed form, so it still
        // reads as a change from the saved number.
        let refused = DraftValue::Text("abc".into());
        assert_eq!(models_config_snapshot(&refused, normalize), refused);
        assert!(!same_models_config_draft(&refused, &saved, normalize));
    }
}
