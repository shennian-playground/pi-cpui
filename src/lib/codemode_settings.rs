//! Translated from pi-web lib/codemode-settings.ts.
//!
//! Code mode offers one choice (ADR 0006): "automatic" writes nothing, while
//! "always" adds `+codemode` to the global `defaultTools`. Settings › MCP also
//! edits the global `codemode` object: `codemode.mode` and
//! `codemode.inlineBudget`.
//!
//! The value decisions are translated over a small JSON value model. File and
//! SDK integration is host code:
//!
//! TODO(untranslated): readCodemodePreference / writeCodemodePreference /
//! readCodemodeSettings / writeCodemodeValue / writeCodemodeMode /
//! writeCodemodeInlineBudget — these read/update the global settings file
//! through `readGlobalSettings`/`updateGlobalSettings` and the async pi SDK.
//! The pure value functions they call are translated below.
//! TODO(untranslated): projectCodemodePreference / projectCodemodeMode /
//! projectCodemodeInlineBudget — merging global and project settings requires
//! pi's `SettingsManager`, which is an SDK host dependency.

use std::collections::BTreeMap;

use crate::lib::text_cut::shorten_text;

pub const CODEMODE_MODULE: &str = "codemode";
pub const CODEMODE_PREFERENCES: [&str; 2] = ["automatic", "always"];
pub const CODEMODE_MODES: [&str; 2] = ["on", "only"];
/// pi's `SETTINGS_DEFAULTS.codemode.inlineBudget`.
pub const CODEMODE_INLINE_BUDGET_DEFAULT: u64 = 0;
/// The largest budget Settings saves.
pub const CODEMODE_INLINE_BUDGET_MAX: u64 = 1_000_000;
const INVALID_VALUE_MAX_CHARS: usize = 60;
/// `DEFAULT_TOOLS` from lib/powershell-settings.ts.
const DEFAULT_TOOLS: [&str; 4] = ["read", "bash", "edit", "write"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodemodePreference {
    Automatic,
    Always,
}

impl CodemodePreference {
    pub fn id(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Always => "always",
        }
    }
}

/// `isCodemodePreference`.
pub fn is_codemode_preference(value: &str) -> bool {
    CODEMODE_PREFERENCES.contains(&value)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodemodeMode {
    On,
    Only,
}

impl CodemodeMode {
    pub fn id(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Only => "only",
        }
    }
}

/// `isCodemodeMode`.
pub fn is_codemode_mode(value: &str) -> bool {
    CODEMODE_MODES.contains(&value)
}

/// The JSON-ish value the settings functions receive. `Undefined` is a missing
/// key; `Null` is an explicit JSON `null`.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingsValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<SettingsValue>),
    Object(BTreeMap<String, SettingsValue>),
}

pub type SettingsObject = BTreeMap<String, SettingsValue>;

impl SettingsValue {
    pub fn as_object(&self) -> Option<&SettingsObject> {
        match self {
            SettingsValue::Object(object) => Some(object),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            SettingsValue::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            SettingsValue::Number(value) => Some(*value),
            _ => None,
        }
    }
}

/// `JSON.stringify` for the value shapes a setting can hold.
pub fn json_stringify(value: &SettingsValue) -> String {
    match value {
        SettingsValue::Undefined => "undefined".to_string(),
        SettingsValue::Null => "null".to_string(),
        SettingsValue::Bool(value) => value.to_string(),
        SettingsValue::Number(value) => {
            if value.is_finite() {
                if value.fract() == 0.0 && value.abs() < 1e15 {
                    format!("{}", *value as i64)
                } else {
                    format!("{value}")
                }
            } else {
                "null".to_string()
            }
        }
        SettingsValue::String(value) => {
            let mut out = String::from("\"");
            for character in value.chars() {
                match character {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }
        SettingsValue::Array(items) => {
            let parts: Vec<String> = items.iter().map(json_stringify).collect();
            format!("[{}]", parts.join(","))
        }
        SettingsValue::Object(object) => {
            let parts: Vec<String> = object
                .iter()
                .map(|(key, value)| format!("{}:{}", json_stringify(&SettingsValue::String(key.clone())), json_stringify(value)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// `invalidValueText(raw)`: JSON shortened for a notice.
fn invalid_value_text(raw: &SettingsValue) -> String {
    shorten_text(&json_stringify(raw), INVALID_VALUE_MAX_CHARS as i64)
}

/// `isToolModifier` from lib/powershell-settings.ts.
fn is_tool_modifier(entry: &str) -> bool {
    entry.starts_with('+') || entry.starts_with('-')
}

/// `resolveDefaultToolEntries` from lib/powershell-settings.ts.
fn resolve_default_tool_entries(entries: &[String]) -> Vec<String> {
    let plain: Vec<String> = entries.iter().filter(|entry| !is_tool_modifier(entry)).cloned().collect();
    let mut tools = if !plain.is_empty() || entries.is_empty() {
        plain
    } else {
        DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect()
    };
    for entry in entries {
        if !is_tool_modifier(entry) {
            continue;
        }
        let name = &entry[1..];
        let index = tools.iter().position(|tool| tool == name);
        if entry.starts_with('+') && index.is_none() && !name.is_empty() {
            tools.push(name.to_string());
        } else if entry.starts_with('-') {
            if let Some(index) = index {
                tools.remove(index);
            }
        }
    }
    tools
}

fn names_codemode(entry: &str) -> bool {
    let name = if is_tool_modifier(entry) { &entry[1..] } else { entry };
    name == CODEMODE_MODULE
}

/// `codemodePreferenceOf(entries)`: "always" when resolved `defaultTools`
/// start sessions with `codemode` active.
pub fn codemode_preference_of(entries: Option<&[String]>) -> CodemodePreference {
    match entries {
        Some(entries) if resolve_default_tool_entries(entries).iter().any(|tool| tool == CODEMODE_MODULE) => {
            CodemodePreference::Always
        }
        _ => CodemodePreference::Automatic,
    }
}

/// `withCodemodePreference(entries, preference)`: drop every entry naming
/// codemode; "always" appends `+codemode`. Undefined means "remove the key".
pub fn with_codemode_preference(
    entries: Option<&[String]>,
    preference: CodemodePreference,
) -> Option<Vec<String>> {
    let kept: Vec<String> = entries
        .unwrap_or(&[])
        .iter()
        .filter(|entry| !names_codemode(entry))
        .cloned()
        .collect();
    if preference == CodemodePreference::Always {
        let mut next = kept;
        next.push(format!("+{CODEMODE_MODULE}"));
        return Some(next);
    }
    if !kept.is_empty() {
        return Some(kept);
    }
    match entries {
        Some(entries) if entries.iter().any(|entry| !is_tool_modifier(entry)) => Some(Vec::new()),
        _ => None,
    }
}

/// A `codemode.mode` setting as the codemode extension reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodemodeModeSetting {
    pub value: CodemodeMode,
    /// Present when the stored value is not a mode; pi reads it as "on".
    pub invalid: Option<String>,
}

/// `codemodeModeSetting(raw)`.
pub fn codemode_mode_setting(raw: &SettingsValue) -> CodemodeModeSetting {
    match raw {
        SettingsValue::String(value) if value == "only" => CodemodeModeSetting { value: CodemodeMode::Only, invalid: None },
        SettingsValue::Undefined => CodemodeModeSetting { value: CodemodeMode::On, invalid: None },
        SettingsValue::String(value) if value == "on" => CodemodeModeSetting { value: CodemodeMode::On, invalid: None },
        other => CodemodeModeSetting { value: CodemodeMode::On, invalid: Some(invalid_value_text(other)) },
    }
}

/// A `codemode.inlineBudget` setting: `{}` (both `None`), `{value}`, or
/// `{invalid}`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct CodemodeInlineBudgetSetting {
    pub value: Option<u64>,
    pub invalid: Option<String>,
}

/// `inlineBudgetSetting(raw)`: a finite number of 0 or more is used; anything
/// else leaves the default (and reports the value when one is present).
pub fn inline_budget_setting(raw: &SettingsValue) -> CodemodeInlineBudgetSetting {
    match raw {
        SettingsValue::Undefined => CodemodeInlineBudgetSetting::default(),
        SettingsValue::Number(value) if value.is_finite() && *value >= 0.0 => {
            CodemodeInlineBudgetSetting { value: Some(*value as u64), invalid: None }
        }
        other => CodemodeInlineBudgetSetting { value: None, invalid: Some(invalid_value_text(other)) },
    }
}

/// `isCodemodeInlineBudget`: a whole number from 0 to
/// `CODEMODE_INLINE_BUDGET_MAX`.
pub fn is_codemode_inline_budget(value: f64) -> bool {
    value.is_finite()
        && value.fract() == 0.0
        && value >= 0.0
        && value <= CODEMODE_INLINE_BUDGET_MAX as f64
        && value.abs() <= 9_007_199_254_740_991.0
}

/// `isSettingsObject(value)`: a non-null, non-array object.
pub fn is_settings_object(value: &SettingsValue) -> bool {
    matches!(value, SettingsValue::Object(_))
}

/// `codemodeValueOf(settings, key)`: `settings.codemode?.[key]`; a `codemode`
/// that is not an object holds no key.
pub fn codemode_value_of(settings: &SettingsObject, key: &str) -> SettingsValue {
    match settings.get(CODEMODE_MODULE).and_then(SettingsValue::as_object) {
        Some(codemode) => codemode.get(key).cloned().unwrap_or(SettingsValue::Undefined),
        None => SettingsValue::Undefined,
    }
}

/// `codemodeModeOf(settings)`.
pub fn codemode_mode_of(settings: &SettingsObject) -> CodemodeModeSetting {
    codemode_mode_setting(&codemode_value_of(settings, "mode"))
}

/// `codemodeInlineBudgetOf(settings)`.
pub fn codemode_inline_budget_of(settings: &SettingsObject) -> CodemodeInlineBudgetSetting {
    inline_budget_setting(&codemode_value_of(settings, "inlineBudget"))
}

/// The value `writeCodemodeMode` stores: "only" as itself, "on" by removing
/// the key.
pub fn codemode_mode_write_value(mode: CodemodeMode) -> SettingsValue {
    match mode {
        CodemodeMode::Only => SettingsValue::String("only".to_string()),
        CodemodeMode::On => SettingsValue::Undefined,
    }
}

/// `writeCodemodeMode`'s `unchanged` check.
pub fn codemode_mode_unchanged(mode: CodemodeMode, stored: &SettingsValue) -> bool {
    match mode {
        CodemodeMode::Only => stored.as_str() == Some("only"),
        CodemodeMode::On => matches!(stored, SettingsValue::Undefined) || stored.as_str() == Some("on"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(entries: &[(&str, SettingsValue)]) -> SettingsObject {
        entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect()
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn preference_predicate_matches_source() {
        assert!(is_codemode_preference("automatic"));
        assert!(is_codemode_preference("always"));
        assert!(!is_codemode_preference("never"));
        assert!(!is_codemode_preference(""));
    }

    #[test]
    fn preference_of_resolves_default_tools() {
        assert_eq!(codemode_preference_of(None), CodemodePreference::Automatic);
        assert_eq!(codemode_preference_of(Some(&strings(&["read", "bash"]))), CodemodePreference::Automatic);
        assert_eq!(codemode_preference_of(Some(&strings(&["+codemode"]))), CodemodePreference::Always);
        assert_eq!(
            codemode_preference_of(Some(&strings(&["read", "+codemode", "-codemode"]))),
            CodemodePreference::Automatic
        );
        assert_eq!(codemode_preference_of(Some(&strings(&["codemode"]))), CodemodePreference::Always);
    }

    #[test]
    fn with_preference_drops_and_appends_minimally() {
        assert_eq!(
            with_codemode_preference(Some(&strings(&["read", "+codemode", "bash"])), CodemodePreference::Automatic),
            Some(strings(&["read", "bash"]))
        );
        assert_eq!(
            with_codemode_preference(Some(&strings(&["read"])), CodemodePreference::Always),
            Some(strings(&["read", "+codemode"]))
        );
        assert_eq!(
            with_codemode_preference(Some(&strings(&["+codemode"])), CodemodePreference::Automatic),
            None
        );
        assert_eq!(
            with_codemode_preference(Some(&strings(&["read"])), CodemodePreference::Automatic),
            Some(strings(&["read"]))
        );
        // A plain list emptied of codemode keeps an empty list.
        assert_eq!(
            with_codemode_preference(Some(&strings(&["codemode"])), CodemodePreference::Automatic),
            Some(Vec::new())
        );
    }

    #[test]
    fn mode_setting_reads_only_and_defaults_to_on() {
        assert_eq!(codemode_mode_setting(&SettingsValue::Undefined).value, CodemodeMode::On);
        assert_eq!(codemode_mode_setting(&SettingsValue::String("on".into())).invalid, None);
        let only = codemode_mode_setting(&SettingsValue::String("only".into()));
        assert_eq!(only.value, CodemodeMode::Only);
        assert_eq!(only.invalid, None);
        let junk = codemode_mode_setting(&SettingsValue::String("never".into()));
        assert_eq!(junk.value, CodemodeMode::On);
        assert_eq!(junk.invalid.as_deref(), Some("\"never\""));
    }

    #[test]
    fn mode_of_reads_the_codemode_object() {
        let settings = object(&[(
            "codemode",
            SettingsValue::Object(object(&[("mode", SettingsValue::String("only".into()))])),
        )]);
        assert_eq!(codemode_mode_of(&settings).value, CodemodeMode::Only);
        let not_an_object = object(&[("codemode", SettingsValue::String("x".into()))]);
        assert_eq!(codemode_mode_of(&not_an_object).value, CodemodeMode::On);
    }

    #[test]
    fn inline_budget_setting_accepts_finite_non_negative_numbers() {
        assert_eq!(inline_budget_setting(&SettingsValue::Undefined), CodemodeInlineBudgetSetting::default());
        assert_eq!(
            inline_budget_setting(&SettingsValue::Number(4.0)),
            CodemodeInlineBudgetSetting { value: Some(4), invalid: None }
        );
        assert_eq!(inline_budget_setting(&SettingsValue::Number(-1.0)).value, None);
        assert!(inline_budget_setting(&SettingsValue::Number(-1.0)).invalid.is_some());
        assert!(inline_budget_setting(&SettingsValue::String("x".into())).invalid.is_some());
    }

    #[test]
    fn inline_budget_predicate_matches_saved_range() {
        assert!(is_codemode_inline_budget(0.0));
        assert!(is_codemode_inline_budget(1_000_000.0));
        assert!(!is_codemode_inline_budget(1_000_001.0));
        assert!(!is_codemode_inline_budget(-1.0));
        assert!(!is_codemode_inline_budget(1.5));
    }

    #[test]
    fn mode_write_value_and_unchanged_check() {
        assert_eq!(codemode_mode_write_value(CodemodeMode::Only), SettingsValue::String("only".into()));
        assert_eq!(codemode_mode_write_value(CodemodeMode::On), SettingsValue::Undefined);
        assert!(codemode_mode_unchanged(CodemodeMode::On, &SettingsValue::Undefined));
        assert!(codemode_mode_unchanged(CodemodeMode::On, &SettingsValue::String("on".into())));
        assert!(!codemode_mode_unchanged(CodemodeMode::On, &SettingsValue::String("only".into())));
        assert!(codemode_mode_unchanged(CodemodeMode::Only, &SettingsValue::String("only".into())));
        assert!(!codemode_mode_unchanged(CodemodeMode::Only, &SettingsValue::String("on".into())));
    }

    #[test]
    fn invalid_value_text_is_shortened_json() {
        let long = "x".repeat(100);
        let text = invalid_value_text(&SettingsValue::String(long));
        assert_eq!(text.chars().count(), INVALID_VALUE_MAX_CHARS);
        assert!(text.ends_with('…'));
        let short = invalid_value_text(&SettingsValue::Bool(true));
        assert_eq!(short, "true");
    }

    #[test]
    fn json_stringify_handles_containers_and_escapes() {
        let value = SettingsValue::Object(object(&[
            ("a", SettingsValue::Number(2.0)),
            ("s", SettingsValue::String("a\"b\n".into())),
        ]));
        assert_eq!(json_stringify(&value), "{\"a\":2,\"s\":\"a\\\"b\\n\"}");
        assert_eq!(
            json_stringify(&SettingsValue::Array(vec![SettingsValue::Null, SettingsValue::Bool(false)])),
            "[null,false]"
        );
        assert_eq!(json_stringify(&SettingsValue::Number(1.5)), "1.5");
    }

    #[test]
    fn is_settings_object_excludes_null_and_arrays() {
        assert!(is_settings_object(&SettingsValue::Object(SettingsObject::new())));
        assert!(!is_settings_object(&SettingsValue::Null));
        assert!(!is_settings_object(&SettingsValue::Array(vec![])));
    }
}
