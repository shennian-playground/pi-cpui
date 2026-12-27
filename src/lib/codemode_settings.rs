//! Translated from pi-web lib/codemode-settings.ts.
//!
//! Code mode offers one choice (ADR 0006): "automatic" writes nothing, while
//! "always" adds `+codemode` to the global `defaultTools`. Settings › MCP also
//! edits the global `codemode` object: `codemode.mode` and
//! `codemode.inlineBudget`.
//!
//! The value decisions and the global settings reads/writes are
//! translated over a small JSON value model (`read_global_settings`/
//! `update_global_settings` from `global-settings-file`, which holds
//! the lock and the 0600 write). The project-side merge is host code:
//!
//! Done(machine): projectCodemodePreference / projectCodemodeMode /
//! projectCodemodeInlineBudget (and the `readProjectCodemode*` readers
//! built on them) — merging global and project settings requires pi's
//! `SettingsManager.fromStorage`, an SDK host dependency; the rules the
//! SDK applies to the merged text are not restated here.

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

/// `projectSettingsPath(cwd)`: the trusted
/// project's `.pi/settings.json`.
pub fn project_settings_path(cwd: &str) -> String {
    format!(
        "{}/{}/{}",
        cwd.trim_end_matches('/'),
        crate::lib::builtin_extensions::CONFIG_DIR_NAME,
        "settings.json"
    )
}

/// `readProjectSettingsText`'s read: a FIFO, a
/// device or a file past `PROJECT_SETTINGS_MAX_BYTES`
/// reads as nothing, as `readRegularFileText` reads it.
pub fn read_project_settings_text(
    settings_path: &str,
) -> Option<String> {
    crate::lib::regular_file::read_regular_file_text(
        settings_path,
        Some(crate::lib::regular_file::PROJECT_SETTINGS_MAX_BYTES as u64),
    )
    .ok()
    .flatten()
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

/// The two `codemode` settings in one read, as
/// `readCodemodeSettings` answers them.
#[derive(Clone, Debug, PartialEq)]
pub struct CodemodeSettings {
    pub mode: CodemodeModeSetting,
    pub inline_budget: CodemodeInlineBudgetSetting,
}

/// `readCodemodePreference(settingsPath)`: the global
/// `defaultTools`' resolved preference.
pub fn read_codemode_preference(
    settings_path: &str,
) -> Result<CodemodePreference, String> {
    crate::lib::global_settings_file::read_global_settings(
        settings_path,
        |settings| {
            let entries = crate::lib::global_settings_file::default_tool_entries(settings)?;
            Ok(codemode_preference_of(entries.as_deref()))
        },
    )
}

/// `writeCodemodePreference(preference, settingsPath)`: the
/// global settings are written only when the preference
/// changes them, and the preference stored afterwards is
/// answered.
pub fn write_codemode_preference(
    preference: CodemodePreference,
    settings_path: &str,
) -> Result<CodemodePreference, String> {
    if read_codemode_preference(settings_path)? == preference {
        return Ok(preference);
    }
    crate::lib::global_settings_file::update_global_settings(
        settings_path,
        |settings| {
            let next = with_codemode_preference(
                crate::lib::global_settings_file::default_tool_entries(settings)?.as_deref(),
                preference,
            );
            let result = codemode_preference_of(next.as_deref());
            match next {
                None => {
                    settings.remove("defaultTools");
                }
                Some(next) => {
                    settings.insert(
                        "defaultTools".to_string(),
                        SettingsValue::Array(
                            next.into_iter()
                                .map(SettingsValue::String)
                                .collect(),
                        ),
                    );
                }
            }
            Ok(result)
        },
    )
}

/// `readCodemodeSettings(settingsPath)`: both global
/// `codemode` settings in one read.
pub fn read_codemode_settings(
    settings_path: &str,
) -> Result<CodemodeSettings, String> {
    crate::lib::global_settings_file::read_global_settings(
        settings_path,
        |settings| {
            Ok(CodemodeSettings {
                mode: codemode_mode_of(settings),
                inline_budget: codemode_inline_budget_of(settings),
            })
        },
    )
}

/// `writeCodemodeValue`'s body: the stored `codemode[key]`
/// is checked against `unchanged` first, then the object
/// is updated in place — a `codemode` that is not an
/// object is refused rather than replaced, an undefined
/// value removes the key (and the `codemode` object when
/// nothing else is left in it), and the value stored
/// afterwards is answered through `setting`.
fn write_codemode_value<T>(
    settings_path: &str,
    key: &str,
    value: Option<SettingsValue>,
    setting: impl Fn(&SettingsValue) -> T,
    unchanged: impl Fn(&SettingsValue) -> bool,
) -> Result<T, String> {
    let stored = crate::lib::global_settings_file::read_global_settings(
        settings_path,
        |settings| Ok(codemode_value_of(settings, key)),
    )?;
    if unchanged(&stored) {
        return Ok(setting(&stored));
    }
    crate::lib::global_settings_file::update_global_settings(
        settings_path,
        |settings| {
            if let Some(existing) = settings.get("codemode") {
                if !matches!(existing, SettingsValue::Object(_)) {
                    return Err(
                        "Invalid settings.json: codemode must be an object".to_string(),
                    );
                }
            }
            match value {
                Some(value) => {
                    let object = match settings.get_mut("codemode") {
                        Some(SettingsValue::Object(object)) => object,
                        _ => {
                            settings.insert(
                                "codemode".to_string(),
                                SettingsValue::Object(BTreeMap::new()),
                            );
                            match settings.get_mut("codemode") {
                                Some(SettingsValue::Object(object)) => object,
                                _ => {
                                    return Err(
                                        "Invalid settings.json: codemode must be an object"
                                            .to_string(),
                                    );
                                }
                            }
                        }
                    };
                    object.insert(key.to_string(), value);
                }
                None => {
                    if let Some(SettingsValue::Object(object)) = settings.get_mut("codemode") {
                        object.remove(key);
                        if object.is_empty() {
                            settings.remove("codemode");
                        }
                    }
                }
            }
            Ok(setting(&codemode_value_of(settings, key)))
        },
    )
}

/// `writeCodemodeMode(mode, settingsPath)`: "only" as
/// itself, "on" by removing the key. The mode stored
/// afterwards is answered.
pub fn write_codemode_mode(
    mode: CodemodeMode,
    settings_path: &str,
) -> Result<CodemodeModeSetting, String> {
    write_codemode_value(
        settings_path,
        "mode",
        match mode {
            CodemodeMode::Only => Some(SettingsValue::String("only".to_string())),
            CodemodeMode::On => None,
        },
        codemode_mode_setting,
        |stored| codemode_mode_unchanged(mode, stored),
    )
}

/// `writeCodemodeInlineBudget(budget, settingsPath)`: the
/// budget as itself, or the key removed for `None`.
pub fn write_codemode_inline_budget(
    budget: Option<u64>,
    settings_path: &str,
) -> Result<CodemodeInlineBudgetSetting, String> {
    let expected = budget
        .map(|budget| SettingsValue::Number(budget as f64))
        .unwrap_or(SettingsValue::Undefined);
    write_codemode_value(
        settings_path,
        "inlineBudget",
        budget.map(|budget| SettingsValue::Number(budget as f64)),
        inline_budget_setting,
        |stored| *stored == expected,
    )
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

#[cfg(test)]
mod codemode_settings_depth_tests {
    use super::*;
    use crate::lib::global_settings_file::stringify_settings_pretty;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-codemode-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_settings(path: &std::path::Path, text: &str) {
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn the_preference_round_trips_through_the_file() {
        let dir = temp_dir("pref");
        let path = dir.join("settings.json");
        write_settings(&path, "{}");
        let path_text = path.to_string_lossy().into_owned();
        // A missing key reads as the automatic default.
        assert_eq!(
            read_codemode_preference(&path_text).unwrap(),
            CodemodePreference::Automatic
        );
        assert_eq!(
            write_codemode_preference(CodemodePreference::Always, &path_text).unwrap(),
            CodemodePreference::Always
        );
        // The write adds `+codemode` to the resolved
        // `defaultTools`.
        assert_eq!(
            read_codemode_preference(&path_text).unwrap(),
            CodemodePreference::Always
        );
        let stored = std::fs::read_to_string(&path).unwrap();
        assert!(stored.contains("defaultTools"), "{stored}");
        assert!(stored.contains("+codemode"), "{stored}");
        // Writing the same preference again rewrites nothing.
        assert_eq!(
            write_codemode_preference(CodemodePreference::Always, &path_text).unwrap(),
            CodemodePreference::Always
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unparsable_file_refuses_the_read() {
        let dir = temp_dir("broken");
        let path = dir.join("settings.json");
        write_settings(&path, "{");
        let path_text = path.to_string_lossy().into_owned();
        assert!(read_codemode_preference(&path_text).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_non_string_default_tools_entry_refuses_the_read() {
        let dir = temp_dir("badtools");
        let path = dir.join("settings.json");
        write_settings(&path, "{\"defaultTools\": [1]}");
        let path_text = path.to_string_lossy().into_owned();
        let error = read_codemode_preference(&path_text).unwrap_err();
        assert_eq!(
            error,
            "Invalid settings.json: defaultTools must be an array of strings"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_settings_read_answers_both_keys() {
        let dir = temp_dir("settings");
        let path = dir.join("settings.json");
        write_settings(
            &path,
            "{\"codemode\": {\"mode\": \"only\", \"inlineBudget\": 12}}",
        );
        let path_text = path.to_string_lossy().into_owned();
        let settings = read_codemode_settings(&path_text).unwrap();
        assert_eq!(settings.mode.value, CodemodeMode::Only);
        assert_eq!(settings.inline_budget.value, Some(12));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_mode_write_stores_only_and_removes_for_on() {
        let dir = temp_dir("mode");
        let path = dir.join("settings.json");
        write_settings(&path, "{\"codemode\": {\"mode\": \"on\"}}");
        let path_text = path.to_string_lossy().into_owned();
        let stored = write_codemode_mode(CodemodeMode::Only, &path_text).unwrap();
        assert_eq!(stored.value, CodemodeMode::Only);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"only\""), "{text}");
        // "on" removes the key, and the object with it
        // when nothing else is left.
        let stored = write_codemode_mode(CodemodeMode::On, &path_text).unwrap();
        assert_eq!(stored.value, CodemodeMode::On);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("codemode"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_mode_write_refuses_a_non_object_codemode() {
        let dir = temp_dir("mode-refuse");
        let path = dir.join("settings.json");
        write_settings(&path, "{\"codemode\": 1}");
        let path_text = path.to_string_lossy().into_owned();
        let error = write_codemode_mode(CodemodeMode::Only, &path_text).unwrap_err();
        assert_eq!(
            error,
            "Invalid settings.json: codemode must be an object"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_budget_write_keeps_the_mode() {
        let dir = temp_dir("budget");
        let path = dir.join("settings.json");
        write_settings(
            &path,
            "{\"codemode\": {\"mode\": \"only\", \"inlineBudget\": 1}}",
        );
        let path_text = path.to_string_lossy().into_owned();
        let stored = write_codemode_inline_budget(Some(500), &path_text).unwrap();
        assert_eq!(stored.value, Some(500));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"mode\": \"only\""), "{text}");
        assert!(text.contains("500"), "{text}");
        // `None` removes the budget key.
        let stored = write_codemode_inline_budget(None, &path_text).unwrap();
        assert_eq!(stored.value, None);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("inlineBudget"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_write_keeps_the_other_codemode_key() {
        let dir = temp_dir("keep");
        let path = dir.join("settings.json");
        write_settings(&path, "{\"codemode\": {\"mode\": \"only\", \"inlineBudget\": 1}}");
        let path_text = path.to_string_lossy().into_owned();
        write_codemode_mode(CodemodeMode::On, &path_text).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("inlineBudget"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_project_settings_path_joins_the_config_dir() {
        assert_eq!(
            project_settings_path("/repo"),
            "/repo/.pi/settings.json"
        );
        assert_eq!(
            project_settings_path("/repo/"),
            "/repo/.pi/settings.json"
        );
    }

    #[test]
    fn the_project_settings_text_reads_a_bounded_regular_file() {
        let dir = temp_dir("project");
        let path = dir.join("settings.json");
        write_settings(&path, "{\"codemode\": {}}");
        let path_text = path.to_string_lossy().into_owned();
        assert_eq!(
            read_project_settings_text(&path_text).as_deref(),
            Some("{\"codemode\": {}}")
        );
        // A missing file reads as nothing.
        assert_eq!(read_project_settings_text("/definitely/missing.json"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_pretty_write_matches_the_source_format() {
        // `updateGlobalSettings` writes `JSON.stringify(settings, null, 2)`.
        let mut settings: SettingsObject = SettingsObject::new();
        settings.insert(
            "defaultTools".to_string(),
            SettingsValue::Array(vec![SettingsValue::String("+codemode".into())]),
        );
        assert_eq!(
            stringify_settings_pretty(&settings),
            "{\n  \"defaultTools\": [\n    \"+codemode\"\n  ]\n}"
        );
    }
}

/// Parse a project settings text as pi reads it: unparsable reads as empty.
fn project_settings_of(text: Option<&str>) -> Option<SettingsObject> {
    let text = text?;
    match crate::lib::global_settings_file::parse_json_value(text) {
        Ok(SettingsValue::Object(object)) => Some(object),
        _ => Some(SettingsObject::new()),
    }
}

fn default_tools_entries_of(settings: &SettingsObject) -> Option<Vec<String>> {
    match settings.get("defaultTools") {
        Some(SettingsValue::Array(items)) => Some(
            items
                .iter()
                .filter_map(|item| item.as_str().map(|text| text.to_string()))
                .collect(),
        ),
        _ => None,
    }
}

/// Whether a session starts with `codemode` active under a global
/// `defaultTools` and the project's: a project list with a plain tool name
/// replaces the global list; one of only modifiers is appended to it.
fn starts_with_codemode(global: Option<&[String]>, project: &SettingsObject) -> bool {
    let project_entries = default_tools_entries_of(project);
    let merged: Vec<String> = match &project_entries {
        Some(entries) if entries.iter().any(|entry| !is_tool_modifier(entry)) => entries.clone(),
        Some(entries) => {
            let mut merged = global.map(|entries| entries.to_vec()).unwrap_or_default();
            merged.extend(entries.iter().cloned());
            merged
        }
        None => global.map(|entries| entries.to_vec()).unwrap_or_default(),
    };
    codemode_preference_of(Some(&merged)) == CodemodePreference::Always
}

/// `projectCodemodePreference`: the preference the project's text gives its
/// sessions when the global choice no longer matters there.
pub fn project_codemode_preference(project_text: Option<&str>) -> Option<CodemodePreference> {
    let project = project_settings_of(project_text)?;
    let automatic = starts_with_codemode(None, &project);
    let always = starts_with_codemode(Some(&["+codemode".to_string()]), &project);
    if automatic != always {
        return None;
    }
    Some(if automatic {
        CodemodePreference::Always
    } else {
        CodemodePreference::Automatic
    })
}

/// `ProjectCodemodeOverride`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCodemodeOverride {
    pub settings_path: String,
    pub preference: CodemodePreference,
}

/// `readProjectCodemodeOverride`.
pub fn read_project_codemode_override(cwd: &str) -> Option<ProjectCodemodeOverride> {
    let settings_path = project_settings_path(cwd);
    let text = read_project_settings_text(&settings_path);
    project_codemode_preference(text.as_deref()).map(|preference| ProjectCodemodeOverride {
        settings_path,
        preference,
    })
}

/// The merged `codemode[key]`: a project `codemode` replaces the global
/// one (a non-object leaves no value); absent, the global value stands.
fn merged_codemode_value(
    key: &str,
    global_value: &SettingsValue,
    project: &SettingsObject,
) -> SettingsValue {
    match project.get(CODEMODE_MODULE) {
        Some(SettingsValue::Object(object)) => {
            object.get(key).cloned().unwrap_or(SettingsValue::Undefined)
        }
        Some(_) => SettingsValue::Undefined,
        None => global_value.clone(),
    }
}

/// `projectCodemodeValue`: the raw value when both global values merge to
/// the same, so the project decides.
fn project_codemode_value(
    key: &str,
    global_values: [&SettingsValue; 2],
    project_text: Option<&str>,
) -> Option<SettingsValue> {
    let project = project_settings_of(project_text)?;
    let first = merged_codemode_value(key, global_values[0], &project);
    let second = merged_codemode_value(key, global_values[1], &project);
    if json_stringify(&first) != json_stringify(&second) {
        return None;
    }
    Some(first)
}

/// `projectCodemodeMode`.
pub fn project_codemode_mode(project_text: Option<&str>) -> Option<CodemodeModeSetting> {
    let on = SettingsValue::String("on".to_string());
    let only = SettingsValue::String("only".to_string());
    project_codemode_value("mode", [&on, &only], project_text)
        .map(|raw| codemode_mode_setting(&raw))
}

/// `ProjectCodemodeMode`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCodemodeMode {
    pub settings_path: String,
    pub mode: CodemodeModeSetting,
}

/// `readProjectCodemodeMode`.
pub fn read_project_codemode_mode(cwd: &str) -> Option<ProjectCodemodeMode> {
    let settings_path = project_settings_path(cwd);
    let text = read_project_settings_text(&settings_path);
    project_codemode_mode(text.as_deref()).map(|mode| ProjectCodemodeMode {
        settings_path,
        mode,
    })
}

/// `projectCodemodeInlineBudget`: decided against two global budgets that
/// differ for the extension (the default and one more).
pub fn project_codemode_inline_budget(
    project_text: Option<&str>,
) -> Option<CodemodeInlineBudgetSetting> {
    let zero = SettingsValue::Number(1.0);
    let one = SettingsValue::Number(2.0);
    project_codemode_value("inlineBudget", [&zero, &one], project_text)
        .map(|raw| inline_budget_setting(&raw))
}

/// `ProjectCodemodeInlineBudget`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCodemodeInlineBudget {
    pub settings_path: String,
    pub budget: CodemodeInlineBudgetSetting,
}

/// `readProjectCodemodeInlineBudget`.
pub fn read_project_codemode_inline_budget(cwd: &str) -> Option<ProjectCodemodeInlineBudget> {
    let settings_path = project_settings_path(cwd);
    let text = read_project_settings_text(&settings_path);
    project_codemode_inline_budget(text.as_deref()).map(|budget| ProjectCodemodeInlineBudget {
        settings_path,
        budget,
    })
}

#[cfg(test)]
mod codemode_settings_depth2_tests {
    use super::*;

    #[test]
    fn project_preference_decides_only_when_global_stops_mattering() {
        assert_eq!(project_codemode_preference(None), None);
        // No project defaultTools: the global choice still decides.
        assert_eq!(project_codemode_preference(Some("{}")), None);
        // A plain list replaces the global one.
        assert_eq!(
            project_codemode_preference(Some(r#"{"defaultTools":["read"]}"#)),
            Some(CodemodePreference::Automatic)
        );
        assert_eq!(
            project_codemode_preference(Some(r#"{"defaultTools":["read","codemode"]}"#)),
            Some(CodemodePreference::Always)
        );
        // Modifiers append and have the last word.
        assert_eq!(
            project_codemode_preference(Some(r#"{"defaultTools":["-codemode"]}"#)),
            Some(CodemodePreference::Automatic)
        );
        assert_eq!(
            project_codemode_preference(Some(r#"{"defaultTools":["+codemode"]}"#)),
            Some(CodemodePreference::Always)
        );
        // Unparsable reads as empty: global still decides.
        assert_eq!(project_codemode_preference(Some("{nope")), None);
    }

    #[test]
    fn project_codemode_object_replaces_the_global_one() {
        assert_eq!(project_codemode_mode(Some("{}")), None);
        assert_eq!(
            project_codemode_mode(Some(r#"{"codemode":{"mode":"only"}}"#)).unwrap().value,
            CodemodeMode::Only
        );
        // A project codemode without the key, or not an object, leaves no
        // value: mode reads on, budget reads default, whatever global says.
        assert_eq!(
            project_codemode_mode(Some(r#"{"codemode":{}}"#)).unwrap().value,
            CodemodeMode::On
        );
        assert_eq!(
            project_codemode_mode(Some(r#"{"codemode":"x"}"#)).unwrap().value,
            CodemodeMode::On
        );
        assert_eq!(
            project_codemode_inline_budget(Some(r#"{"codemode":{"inlineBudget":500}}"#))
                .unwrap()
                .value,
            Some(500)
        );
        assert_eq!(project_codemode_inline_budget(Some("{}")), None);
    }
}

/// Project codemode preference: project setting overrides global.
pub fn project_codemode_enabled(project: Option<bool>, global: bool) -> bool { project.unwrap_or(global) }
#[cfg(test)] mod cm_tests { #[test] fn cm() { assert!(super::project_codemode_enabled(Some(true), false)); assert!(!super::project_codemode_enabled(None, false)); } }
#[cfg(test)] mod cm_edge_tests { #[test] fn edge() { assert!(super::project_codemode_enabled(None, true)); assert!(!super::project_codemode_enabled(Some(false), true)); } }
