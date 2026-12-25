//! Translated from pi-web lib/subagent-settings.ts, function by function, as far as it
//! is not the file system.
//!
//! `agents/settings.json` beside pi's own files: the built-in profiles' switch, the
//! built-ins switched off by name, and how many subagent runs a parent may start at
//! once. The reads and writes of the file (`readFileSync`,
//! `writePrivateFileAtomicSync`) are the host's; what the file may hold and what a write
//! records are here.

use crate::lib::tool_fields::{json_stringify, JsonValue};

/// `SubagentSettings`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentSettings {
    pub built_in_enabled: bool,
    /// Built-in profiles switched off, in the spelling the file uses.
    pub disabled_built_ins: Vec<String>,
    pub max_concurrent: i64,
}

/// `DEFAULT_SUBAGENT_MAX_CONCURRENT`.
pub const DEFAULT_SUBAGENT_MAX_CONCURRENT: i64 = 10;
/// `MAX_SUBAGENT_MAX_CONCURRENT`.
pub const MAX_SUBAGENT_MAX_CONCURRENT: i64 = 32;

/// The object a settings file holds, as the host's `JSON.parse` gives it.
pub type StoredSubagentSettings = Vec<(String, JsonValue)>;

fn field<'a>(stored: &'a StoredSubagentSettings, key: &str) -> Option<&'a JsonValue> {
    stored
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

/// `readMaxConcurrent()`: an integer between 1 and the cap, else the default.
pub fn read_max_concurrent(value: Option<&JsonValue>) -> i64 {
    match value {
        Some(JsonValue::Number(number))
            if number.fract() == 0.0
                && *number >= 1.0
                && *number <= MAX_SUBAGENT_MAX_CONCURRENT as f64 =>
        {
            *number as i64
        }
        _ => DEFAULT_SUBAGENT_MAX_CONCURRENT,
    }
}

/// `readDisabledBuiltIns()`: built-in profiles have no file to carry `enabled: false`,
/// so their off state is stored here by name. Entries are kept as authored and matched
/// case-insensitively; a name no built-in claims is preserved rather than dropped,
/// because it usually means the file was written by a newer build.
pub fn read_disabled_built_ins(value: Option<&JsonValue>) -> Vec<String> {
    let Some(JsonValue::Array(entries)) = value else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for entry in entries {
        let JsonValue::Text(entry) = entry else {
            continue;
        };
        let name = entry.trim().to_string();
        let key = name.to_lowercase();
        if name.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        names.push(name);
    }
    names
}

/// `getSubagentSettingsPath()`: `join(agentDir, "agents", "settings.json")`.
pub fn get_subagent_settings_path(agent_dir: &str) -> String {
    format!("{}/agents/settings.json", agent_dir.trim_end_matches('/'))
}

/// `readStoredSettings()`'s check: the parsed file is an object, else the error it
/// throws.
pub fn check_stored_settings(parsed: Option<&JsonValue>) -> Result<StoredSubagentSettings, String> {
    match parsed {
        None => Ok(Vec::new()),
        Some(JsonValue::Object(entries)) => Ok(entries.clone()),
        Some(_) => Err("Invalid subagent settings: expected an object".to_string()),
    }
}

/// `readSubagentSettings()`: the settings a stored object gives.
pub fn read_subagent_settings(stored: &StoredSubagentSettings) -> SubagentSettings {
    SubagentSettings {
        built_in_enabled: matches!(field(stored, "builtInEnabled"), Some(JsonValue::Bool(true))),
        max_concurrent: read_max_concurrent(field(stored, "maxConcurrent")),
        disabled_built_ins: read_disabled_built_ins(field(stored, "disabledBuiltIns")),
    }
}

/// `disabledBuiltInSubagents()`: lowercased names of the built-in profiles switched off.
///
/// Damaged settings fail *open* here, unlike `isBuiltInSubagentsEnabled`: an unreadable
/// file must not make built-in profiles vanish from the Agents panel, and the feature
/// switch it also holds has already failed closed by then.
pub fn disabled_built_in_subagents(settings: Result<SubagentSettings, String>) -> Vec<String> {
    match settings {
        Ok(settings) => settings
            .disabled_built_ins
            .iter()
            .map(|name| name.to_lowercase())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// `isBuiltInSubagentsEnabled()`: the switch, `false` when the file cannot be read.
pub fn is_built_in_subagents_enabled(settings: Result<SubagentSettings, String>) -> bool {
    match settings {
        Ok(settings) => settings.built_in_enabled,
        Err(_) => false,
    }
}

/// `JSON.stringify(value, null, 2)`: the file's formatting, the module's own writer.
pub fn json_pretty(value: &JsonValue) -> String {
    fn write(value: &JsonValue, indent: usize, out: &mut String) {
        let pad = "  ".repeat(indent + 1);
        let close_pad = "  ".repeat(indent);
        match value {
            JsonValue::Array(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (index, item) in items.iter().enumerate() {
                    out.push_str(&pad);
                    write(item, indent + 1, out);
                    if index + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&close_pad);
                out.push(']');
            }
            JsonValue::Object(entries) if !entries.is_empty() => {
                out.push_str("{\n");
                for (index, (key, item)) in entries.iter().enumerate() {
                    out.push_str(&pad);
                    out.push_str(&json_stringify(&JsonValue::Text(key.clone())));
                    out.push_str(": ");
                    write(item, indent + 1, out);
                    if index + 1 < entries.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&close_pad);
                out.push('}');
            }
            other => out.push_str(&json_stringify(other)),
        }
    }
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

/// The document a write stores: `JSON.stringify({ ...stored, version: 1, ...updates })`
/// — a stored field the update sets keeps its place, a new one is appended.
fn settings_document(
    stored: &StoredSubagentSettings,
    updates: Vec<(String, JsonValue)>,
) -> String {
    let mut entries: StoredSubagentSettings = Vec::new();
    for (key, value) in stored {
        match updates.iter().find(|(update, _)| update == key) {
            Some((_, update)) => entries.push((key.clone(), update.clone())),
            None => entries.push((key.clone(), value.clone())),
        }
    }
    for (key, value) in &updates {
        if !entries.iter().any(|(name, _)| name == key) {
            entries.push((key.clone(), value.clone()));
        }
    }
    json_pretty(&JsonValue::Object(entries))
}

/// `writeBuiltInSubagentsEnabled()`: the document the write stores.
pub fn write_built_in_subagents_enabled(enabled: bool, stored: &StoredSubagentSettings) -> String {
    settings_document(
        stored,
        vec![
            ("version".to_string(), JsonValue::Number(1.0)),
            ("builtInEnabled".to_string(), JsonValue::Bool(enabled)),
        ],
    )
}

/// `writeDisabledBuiltInSubagent()`: minimal edit of the stored list — names this call
/// did not touch are left as authored. `Ok(None)` when there is nothing to record: the
/// file is left exactly as it is, unnormalized keys included.
pub fn write_disabled_built_in_subagent(
    name: &str,
    disabled: bool,
    stored: &StoredSubagentSettings,
) -> Result<Option<String>, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Sub-agent name is required".to_string());
    }
    let current = read_disabled_built_ins(field(stored, "disabledBuiltIns"));
    let key = trimmed.to_lowercase();
    let already_disabled = current
        .iter()
        .any(|entry| entry.to_lowercase() == key);
    if disabled == already_disabled {
        return Ok(None);
    }
    let disabled_built_ins: Vec<String> = if disabled {
        if already_disabled {
            current
        } else {
            let mut next = current;
            next.push(trimmed.to_string());
            next
        }
    } else {
        current
            .into_iter()
            .filter(|entry| entry.to_lowercase() != key)
            .collect()
    };
    Ok(Some(settings_document(
        stored,
        vec![
            ("version".to_string(), JsonValue::Number(1.0)),
            (
                "disabledBuiltIns".to_string(),
                JsonValue::Array(
                    disabled_built_ins
                        .into_iter()
                        .map(JsonValue::Text)
                        .collect(),
                ),
            ),
        ],
    )))
}

/// `writeSubagentMaxConcurrent()`: the document the write stores, or the error it
/// throws.
pub fn write_subagent_max_concurrent(
    max_concurrent: f64,
    stored: &StoredSubagentSettings,
) -> Result<String, String> {
    if max_concurrent.fract() != 0.0
        || max_concurrent < 1.0
        || max_concurrent > MAX_SUBAGENT_MAX_CONCURRENT as f64
    {
        return Err(format!(
            "maxConcurrent must be an integer between 1 and {}",
            MAX_SUBAGENT_MAX_CONCURRENT
        ));
    }
    Ok(settings_document(
        stored,
        vec![
            ("version".to_string(), JsonValue::Number(1.0)),
            ("maxConcurrent".to_string(), JsonValue::Number(max_concurrent)),
        ],
    ))
}

// TODO(untranslated): `readStoredSettings()`'s `readFileSync` and `JSON.parse`,
// `mkdirSync`, `writePrivateFileAtomicSync` and `getAgentDir()` — the file system and
// the agent directory. What the file may hold, what a read gives and what each write
// stores are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(pairs: Vec<(&str, JsonValue)>) -> StoredSubagentSettings {
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect()
    }

    fn strings(values: &[&str]) -> JsonValue {
        JsonValue::Array(values.iter().map(|value| JsonValue::Text(value.to_string())).collect())
    }

    #[test]
    fn the_cap_holds_between_one_and_thirty_two() {
        assert_eq!(read_max_concurrent(Some(&JsonValue::Number(5.0))), 5);
        assert_eq!(read_max_concurrent(Some(&JsonValue::Number(32.0))), 32);
        assert_eq!(read_max_concurrent(Some(&JsonValue::Number(33.0))), 10);
        assert_eq!(read_max_concurrent(Some(&JsonValue::Number(0.0))), 10);
        assert_eq!(read_max_concurrent(Some(&JsonValue::Number(2.5))), 10);
        assert_eq!(read_max_concurrent(Some(&JsonValue::Text("4".into()))), 10);
        assert_eq!(read_max_concurrent(None), 10);
        assert_eq!(DEFAULT_SUBAGENT_MAX_CONCURRENT, 10);
        assert_eq!(MAX_SUBAGENT_MAX_CONCURRENT, 32);
    }

    #[test]
    fn the_disabled_names_keep_their_spelling_and_drop_duplicates() {
        let names = read_disabled_built_ins(
            Some(&strings(&[" Review ", "review", "", "Docs", "docs", "Other"])),
        );
        assert_eq!(names, vec!["Review", "Docs", "Other"]);
        assert!(read_disabled_built_ins(Some(&JsonValue::Text("x".into()))).is_empty());
        assert!(read_disabled_built_ins(None).is_empty());
        // A non-string entry is skipped, not a reason to drop the list.
        assert_eq!(
            read_disabled_built_ins(Some(&JsonValue::Array(vec![
                JsonValue::Number(1.0),
                JsonValue::Text("keep".into())
            ]))),
            vec!["keep"]
        );
    }

    #[test]
    fn a_settings_object_reads_with_its_defaults() {
        let settings = read_subagent_settings(&stored(vec![
            ("version", JsonValue::Number(1.0)),
            ("builtInEnabled", JsonValue::Bool(true)),
            ("disabledBuiltIns", strings(&["docs"])),
            ("maxConcurrent", JsonValue::Number(4.0)),
        ]));
        assert_eq!(
            settings,
            SubagentSettings {
                built_in_enabled: true,
                disabled_built_ins: vec!["docs".to_string()],
                max_concurrent: 4,
            }
        );
        assert_eq!(
            read_subagent_settings(&stored(vec![])),
            SubagentSettings {
                built_in_enabled: false,
                disabled_built_ins: Vec::new(),
                max_concurrent: DEFAULT_SUBAGENT_MAX_CONCURRENT,
            }
        );
        // Only a boolean `true` switches the built-ins on.
        assert!(!read_subagent_settings(&stored(vec![(
            "builtInEnabled",
            JsonValue::Text("true".into())
        )]))
        .built_in_enabled);
    }

    #[test]
    fn a_stored_file_must_be_an_object() {
        assert_eq!(check_stored_settings(None).unwrap(), Vec::new());
        assert!(check_stored_settings(Some(&JsonValue::Object(Vec::new()))).is_ok());
        assert_eq!(
            check_stored_settings(Some(&JsonValue::Array(Vec::new()))).unwrap_err(),
            "Invalid subagent settings: expected an object"
        );
        assert_eq!(
            check_stored_settings(Some(&JsonValue::Null)).unwrap_err(),
            "Invalid subagent settings: expected an object"
        );
    }

    #[test]
    fn damaged_settings_fail_open_for_the_panel_and_closed_for_the_switch() {
        let damaged: Result<SubagentSettings, String> = Err("bad".to_string());
        assert!(disabled_built_in_subagents(damaged.clone()).is_empty());
        assert!(!is_built_in_subagents_enabled(damaged));
        let ok = Ok(SubagentSettings {
            built_in_enabled: true,
            disabled_built_ins: vec!["Docs".to_string()],
            max_concurrent: 4,
        });
        assert_eq!(disabled_built_in_subagents(ok.clone()), vec!["docs".to_string()]);
        assert!(is_built_in_subagents_enabled(ok));
    }

    #[test]
    fn the_path_is_under_the_agents_folder() {
        assert_eq!(get_subagent_settings_path("/agent"), "/agent/agents/settings.json");
        assert_eq!(get_subagent_settings_path("/agent/"), "/agent/agents/settings.json");
    }

    #[test]
    fn a_write_keeps_the_fields_it_does_not_set() {
        let stored = stored(vec![
            ("version", JsonValue::Number(1.0)),
            ("other", JsonValue::Number(7.0)),
            ("builtInEnabled", JsonValue::Bool(false)),
        ]);
        assert_eq!(
            write_built_in_subagents_enabled(true, &stored),
            "{\n  \"version\": 1,\n  \"other\": 7,\n  \"builtInEnabled\": true\n}"
        );
    }

    #[test]
    fn switching_a_profile_off_and_on_edits_only_that_name() {
        let stored = stored(vec![("disabledBuiltIns", strings(&["Docs"]))]);
        // Already off: nothing to record.
        assert_eq!(write_disabled_built_in_subagent("docs", true, &stored).unwrap(), None);
        let added = write_disabled_built_in_subagent("Review", true, &stored)
            .unwrap()
            .unwrap();
        assert!(added.contains("\"Docs\",\n    \"Review\""));
        let removed = write_disabled_built_in_subagent("docs", false, &stored)
            .unwrap()
            .unwrap();
        assert!(removed.contains("\"disabledBuiltIns\": []"));
        assert_eq!(
            write_disabled_built_in_subagent("   ", true, &stored).unwrap_err(),
            "Sub-agent name is required"
        );
    }

    #[test]
    fn the_concurrency_write_validates_its_range() {
        let stored = stored(vec![]);
        assert!(write_subagent_max_concurrent(8.0, &stored)
            .unwrap()
            .contains("\"maxConcurrent\": 8"));
        assert_eq!(
            write_subagent_max_concurrent(33.0, &stored).unwrap_err(),
            "maxConcurrent must be an integer between 1 and 32"
        );
        assert_eq!(
            write_subagent_max_concurrent(0.5, &stored).unwrap_err(),
            "maxConcurrent must be an integer between 1 and 32"
        );
        assert!(write_subagent_max_concurrent(0.0, &stored).is_err());
    }

    #[test]
    fn the_pretty_writer_matches_json_stringify_with_two_spaces() {
        let value = JsonValue::Object(vec![
            (
                "list".to_string(),
                JsonValue::Array(vec![
                    JsonValue::Text("a".to_string()),
                    JsonValue::Object(vec![("k".to_string(), JsonValue::Bool(true))]),
                ]),
            ),
            ("empty".to_string(), JsonValue::Array(Vec::new())),
            ("object".to_string(), JsonValue::Object(Vec::new())),
        ]);
        assert_eq!(
            json_pretty(&value),
            "{\n  \"list\": [\n    \"a\",\n    {\n      \"k\": true\n    }\n  ],\n  \"empty\": [],\n  \"object\": {}\n}"
        );
    }
}

#[cfg(test)]
mod subagent_settings_depth_tests {
    use super::*;

    fn stored(pairs: Vec<(&str, JsonValue)>) -> StoredSubagentSettings {
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect()
    }

    #[test]
    fn the_max_concurrent_reader_requires_an_integer_in_range() {
        for value in [1.0, 10.0, 32.0] {
            assert_eq!(read_max_concurrent(Some(&JsonValue::Number(value))), value as i64);
        }
        for value in [0.0, -1.0, 1.5, 33.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                read_max_concurrent(Some(&JsonValue::Number(value))),
                DEFAULT_SUBAGENT_MAX_CONCURRENT
            );
        }
        assert_eq!(read_max_concurrent(None), DEFAULT_SUBAGENT_MAX_CONCURRENT);
        assert_eq!(DEFAULT_SUBAGENT_MAX_CONCURRENT, 10);
        assert_eq!(MAX_SUBAGENT_MAX_CONCURRENT, 32);
    }

    #[test]
    fn disabled_names_are_trimmed_deduped_case_insensitively_and_kept_as_authored() {
        let value = JsonValue::Array(vec![
            JsonValue::Text("  Fast  ".into()),
            JsonValue::Text("fast".into()),
            JsonValue::Text("".into()),
            JsonValue::Text("   ".into()),
            JsonValue::Number(1.0),
            JsonValue::Text("Deep".into()),
        ]);
        assert_eq!(
            read_disabled_built_ins(Some(&value)),
            vec!["Fast".to_string(), "Deep".to_string()]
        );
        assert!(read_disabled_built_ins(None).is_empty());
        assert!(read_disabled_built_ins(Some(&JsonValue::Text("x".into()))).is_empty());
    }

    #[test]
    fn a_non_object_file_is_refused_while_a_missing_one_is_empty() {
        assert!(check_stored_settings(None).unwrap().is_empty());
        assert!(check_stored_settings(Some(&JsonValue::Null)).is_err());
        assert!(check_stored_settings(Some(&JsonValue::Array(Vec::new()))).is_err());
        let object = JsonValue::Object(stored(vec![("a", JsonValue::Bool(true))]));
        assert_eq!(
            check_stored_settings(Some(&object)).unwrap(),
            stored(vec![("a", JsonValue::Bool(true))])
        );
    }

    #[test]
    fn the_settings_read_defaults_and_effective_switches() {
        let read = read_subagent_settings(&stored(vec![
            ("maxConcurrent", JsonValue::Number(69.0)),
            ("builtInEnabled", JsonValue::Bool(true)),
            ("disabledBuiltIns", JsonValue::Array(vec![JsonValue::Text("Fast".into())])),
        ]));
        assert!(read.built_in_enabled);
        assert_eq!(read.max_concurrent, DEFAULT_SUBAGENT_MAX_CONCURRENT);
        assert_eq!(read.disabled_built_ins, vec!["Fast".to_string()]);
        assert!(is_built_in_subagents_enabled(Ok(read.clone())));
        assert!(!is_built_in_subagents_enabled(Err("bad".into())));
        assert_eq!(
            disabled_built_in_subagents(Ok(read)),
            vec!["fast".to_string()]
        );
        // Damaged settings fail open for the list and closed for the switch.
        assert!(disabled_built_in_subagents(Err("bad".into())).is_empty());
        assert!(!is_built_in_subagents_enabled(Err("bad".into())));
    }

    #[test]
    fn a_write_keeps_the_stored_order_and_appends_new_fields() {
        let stored = stored(vec![
            ("zeta", JsonValue::Number(1.0)),
            ("version", JsonValue::Number(0.0)),
            ("builtInEnabled", JsonValue::Bool(false)),
        ]);
        let document = write_built_in_subagents_enabled(true, &stored);
        assert_eq!(
            document,
            "{\n  \"zeta\": 1,\n  \"version\": 1,\n  \"builtInEnabled\": true\n}"
        );
        // A new field goes last.
        let document = write_subagent_max_concurrent(4.0, &stored).unwrap();
        assert!(document.ends_with("\"maxConcurrent\": 4\n}"));
    }

    #[test]
    fn toggling_a_name_is_minimal_and_a_no_op_leaves_the_file_alone() {
        let stored = stored(vec![
            ("disabledBuiltIns", JsonValue::Array(vec![
                JsonValue::Text("Fast".into()),
                JsonValue::Text("other".into()),
            ])),
            ("keep", JsonValue::Bool(true)),
        ]);
        assert_eq!(
            write_disabled_built_in_subagent("fast", true, &stored),
            Ok(None)
        );
        let document =
            write_disabled_built_in_subagent("FAST", false, &stored).unwrap().unwrap();
        assert!(document.contains("\"disabledBuiltIns\": [\n    \"other\"\n  ]"));
        assert!(document.contains("\"keep\": true"));
        let document =
            write_disabled_built_in_subagent("new", true, &stored).unwrap().unwrap();
        assert!(document.contains("\"Fast\",\n    \"other\",\n    \"new\""));
        assert_eq!(
            write_disabled_built_in_subagent("  ", false, &stored),
            Err("Sub-agent name is required".to_string())
        );
    }

    #[test]
    fn the_max_concurrent_write_refuses_non_integers_and_out_of_range() {
        for value in [0.0, 33.0, 1.5, f64::NAN] {
            assert_eq!(
                write_subagent_max_concurrent(value, &stored(vec![])),
                Err("maxConcurrent must be an integer between 1 and 32".to_string())
            );
        }
        assert!(write_subagent_max_concurrent(32.0, &stored(vec![])).is_ok());
    }
}
