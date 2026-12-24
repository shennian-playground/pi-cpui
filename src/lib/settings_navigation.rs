//! Translated from pi-web lib/settings-navigation.ts, data and all:
//! `SETTINGS_SECTION_VALUES = ["general", "models", "skills", "agents",
//! "plugins", "mcp"]`, `ModelsSettingsTarget` (`{ type: "oauth" | "apikey",
//! providerId }` or `{ type: "add-provider" }`),
//! `STORAGE_KEY = "pi-web:settings-navigation"`, `PROJECT_SECTIONS = {skills,
//! agents, plugins}` (sections that need a project to show anything; Settings >
//! MCP is not one: it lists the global mcp.json without a project and adds a
//! Project group with one), `settingsSectionRequiresProject(section)`,
//! `isSettingsSection(value)`, `readState(storage)` — no value → `{}`; a value
//! that does not parse, or is not a non-array object → `{}`; else `section` as
//! a string or undefined, `selections` as a non-array object or undefined;
//! `selectionKey(section, cwd)` — `models` is its own key; with a `cwd`,
//! `JSON.stringify([section, cwd])`; without one, `mcp` is its own bare key
//! (which no project key, always an array, can collide with) and the rest are
//! null; `getLastSettingsSection(cwd, storage)` — no storage or a throw →
//! `"general"`; an invalid or missing stored section → `"general"`; a project
//! section without a `cwd` → `"general"`; else the stored section;
//! `setLastSettingsSection(section, storage)` — read, set `section`, store the
//! JSON (a throw is swallowed); `getLastSettingsSelection(section, cwd,
//! storage)` — no storage, no key or a throw → null; the key's value when it is
//! a non-empty string, else null; `setLastSettingsSelection(section, value,
//! cwd, storage)` — no storage or an empty value → return; no key → return;
//! read, spread the selections and set the key, store the JSON.
//!
//! TODO(untranslated): `localStorage`/`getBrowserStorage` — the browser; the
//! key, the JSON state shape and every fallback are here.

pub const MODULE: &str = "lib/settings-navigation.ts";

/// The settings sections, in the source's order.
pub const SETTINGS_SECTION_VALUES: [&str; 6] = [
    "general", "models", "skills", "agents", "plugins", "mcp",
];
/// The sections that need a project.
pub const PROJECT_SECTIONS: [&str; 3] = ["skills", "agents", "plugins"];
/// The storage key the navigation state lives under.
pub const STORAGE_KEY: &str = "pi-web:settings-navigation";
/// The section used when nothing (or nothing usable) is stored.
pub const DEFAULT_SECTION: &str = "general";
/// The section a project needs to be open for.
pub const MODELS_SECTION: &str = "models";
/// The one section that works without a project but keeps a bare selection key.
pub const MCP_SECTION: &str = "mcp";

/// Where Settings > Models opens: a provider's sign-in or API-key pane, or the
/// Add provider picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelsSettingsTarget {
    Oauth { provider_id: String },
    ApiKey { provider_id: String },
    AddProvider,
}

/// `settingsSectionRequiresProject(section)`.
pub fn settings_section_requires_project(section: &str) -> bool {
    PROJECT_SECTIONS.contains(&section)
}

/// `isSettingsSection(value)`.
pub fn is_settings_section(value: &str) -> bool {
    SETTINGS_SECTION_VALUES.contains(&value)
}

/// The storage interface the module reads and writes.
pub trait StorageLike {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()>;
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()>;
}

/// The persisted navigation state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsNavigationState {
    pub section: Option<String>,
    /// The selections map, as raw (key, value) pairs; values are strings.
    pub selections: Option<Vec<(String, String)>>,
}

/// `selectionKey(section, cwd)`: the storage key a selection lives under.
pub fn selection_key(section: &str, cwd: Option<&str>) -> Option<String> {
    if section == MODELS_SECTION {
        return Some(section.to_string());
    }
    if let Some(cwd) = cwd {
        if !cwd.is_empty() {
            // `JSON.stringify([section, cwd])`
            return Some(format!(
                "[\"{}\",\"{}\"]",
                escape_json(section),
                escape_json(cwd)
            ));
        }
    }
    // MCP works without a project; its selection then lives under the bare
    // name.
    if section == MCP_SECTION {
        Some(section.to_string())
    } else {
        None
    }
}

fn escape_json(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch => out.push(ch),
        }
    }
    out
}

/// `readState(storage)`: the stored state, `{}` when missing or malformed.
pub fn read_state(storage: &dyn StorageLike) -> SettingsNavigationState {
    let raw = match storage.get_item(STORAGE_KEY) {
        Ok(Some(raw)) => raw,
        _ => return SettingsNavigationState::default(),
    };
    if raw.is_empty() {
        return SettingsNavigationState::default();
    }
    parse_state(&raw).unwrap_or_default()
}

/// The JSON state parser: an object with an optional string `section` and an
/// optional object `selections` of strings. Anything that is not a non-array
/// object is `None`.
pub fn parse_state(raw: &str) -> Option<SettingsNavigationState> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    let mut state = SettingsNavigationState::default();
    if inner.is_empty() {
        return Some(state);
    }
    for (key, value) in top_level_pairs(inner)? {
        match key.as_str() {
            "section" => {
                state.section = match value {
                    ParsedValue::String(text) => Some(text),
                    _ => None,
                };
            }
            "selections" => {
                state.selections = match value {
                    ParsedValue::Object(entries) => Some(entries),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    Some(state)
}

/// A parsed JSON value, as much as `parse_state` needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedValue {
    String(String),
    Object(Vec<(String, String)>),
    Other,
}

/// Splits a JSON object's top-level pairs. Returns `None` when malformed.
fn top_level_pairs(inner: &str) -> Option<Vec<(String, ParsedValue)>> {
    let bytes = inner.as_bytes();
    let mut pairs = Vec::new();
    let mut index = 0usize;
    loop {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let (key, next) = json_string(inner, index)?;
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b':') {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) == Some(&b'"') {
            let (text, next) = json_string(inner, index)?;
            index = next;
            pairs.push((key, ParsedValue::String(text)));
        } else if bytes.get(index) == Some(&b'{') {
            // Parse the nested object's string entries.
            let mut depth = 1usize;
            let start = index;
            index += 1;
            while index < bytes.len() && depth > 0 {
                match bytes[index] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    b'"' => {
                        let (_, next) = json_string(inner, index)?;
                        index = next;
                        continue;
                    }
                    _ => {}
                }
                index += 1;
            }
            if depth != 0 {
                return None;
            }
            let nested = &inner[start + 1..index - 1];
            let entries = nested_entries(nested)?;
            pairs.push((key, ParsedValue::Object(entries)));
        } else {
            // Any other JSON value: skip to the next comma at this level.
            let mut depth = 0usize;
            while index < bytes.len() {
                match bytes[index] {
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                    }
                    b',' if depth == 0 => break,
                    _ => {}
                }
                index += 1;
            }
            pairs.push((key, ParsedValue::Other));
        }
    }
    Some(pairs)
}

fn nested_entries(inner: &str) -> Option<Vec<(String, String)>> {
    let mut entries = Vec::new();
    let bytes = inner.as_bytes();
    let mut index = 0usize;
    loop {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let (key, next) = json_string(inner, index)?;
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b':') {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) == Some(&b'"') {
            let (text, next) = json_string(inner, index)?;
            index = next;
            entries.push((key, text));
        } else {
            // Non-string values are kept out of the map (they read as absent).
            while index < bytes.len() && bytes[index] != b',' {
                index += 1;
            }
        }
    }
    Some(entries)
}

/// A JSON string literal at `start`; returns the text and the index after the
/// closing quote.
fn json_string(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                let escape = *bytes.get(index)?;
                match escape {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'u' => {
                        let hex = text.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 5;
                        continue;
                    }
                    other => out.push(other as char),
                }
                index += 1;
            }
            byte => {
                let len = utf8_char_len(byte);
                out.push_str(text.get(index..index + len)?);
                index += len;
            }
        }
    }
    None
}

fn utf8_char_len(byte: u8) -> usize {
    if byte < 0x80 {
        1
    } else if byte & 0xe0 == 0xc0 {
        2
    } else if byte & 0xf0 == 0xe0 {
        3
    } else {
        4
    }
}

/// `JSON.stringify(state)`'s shape.
pub fn serialize_state(state: &SettingsNavigationState) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(section) = &state.section {
        parts.push(format!("\"section\":\"{}\"", escape_json(section)));
    }
    if let Some(selections) = &state.selections {
        let entries: Vec<String> = selections
            .iter()
            .map(|(key, value)| {
                format!("\"{}\":\"{}\"", escape_json(key), escape_json(value))
            })
            .collect();
        parts.push(format!("\"selections\":{{{}}}", entries.join(",")));
    }
    format!("{{{}}}", parts.join(","))
}

/// `getLastSettingsSection(cwd, storage)`: the remembered section, or
/// `"general"` when none, invalid, or a project section without a cwd.
pub fn get_last_settings_section(
    cwd: Option<&str>,
    storage: Option<&dyn StorageLike>,
) -> String {
    let Some(storage) = storage else {
        return DEFAULT_SECTION.to_string();
    };
    let state = read_state(storage);
    let section = match state.section {
        Some(section) if is_settings_section(&section) => section,
        _ => return DEFAULT_SECTION.to_string(),
    };
    let has_cwd = cwd.map(|cwd| !cwd.is_empty()).unwrap_or(false);
    if settings_section_requires_project(&section) && !has_cwd {
        return DEFAULT_SECTION.to_string();
    }
    section
}

/// `setLastSettingsSection(section, storage)`.
pub fn set_last_settings_section(section: &str, storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let _ = (|| -> Result<(), ()> {
        let mut state = read_state(storage);
        state.section = Some(section.to_string());
        storage.set_item(STORAGE_KEY, &serialize_state(&state))
    })();
}

/// `getLastSettingsSelection(section, cwd, storage)`.
pub fn get_last_settings_selection(
    section: &str,
    cwd: Option<&str>,
    storage: Option<&dyn StorageLike>,
) -> Option<String> {
    let storage = storage?;
    let key = selection_key(section, cwd)?;
    let state = read_state(storage);
    state
        .selections
        .and_then(|selections| {
            selections
                .into_iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value)
        })
        .filter(|value| !value.is_empty())
}

/// `setLastSettingsSelection(section, value, cwd, storage)`.
pub fn set_last_settings_selection(
    section: &str,
    value: &str,
    cwd: Option<&str>,
    storage: Option<&mut dyn StorageLike>,
) {
    let Some(storage) = storage else {
        return;
    };
    if value.is_empty() {
        return;
    }
    let Some(key) = selection_key(section, cwd) else {
        return;
    };
    let _ = (|| -> Result<(), ()> {
        let mut state = read_state(storage);
        let mut selections = state.selections.take().unwrap_or_default();
        match selections.iter_mut().find(|(name, _)| *name == key) {
            Some((_, existing)) => *existing = value.to_string(),
            None => selections.push((key.clone(), value.to_string())),
        }
        state.selections = Some(selections);
        storage.set_item(STORAGE_KEY, &serialize_state(&state))
    })();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        map: HashMap<String, String>,
        fail: bool,
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
            if self.fail {
                return Err(());
            }
            Ok(self.map.get(key).cloned())
        }

        fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
            if self.fail {
                return Err(());
            }
            self.map.insert(key.to_string(), value.to_string());
            Ok(())
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(
            SETTINGS_SECTION_VALUES,
            ["general", "models", "skills", "agents", "plugins", "mcp"]
        );
        assert_eq!(PROJECT_SECTIONS, ["skills", "agents", "plugins"]);
        assert_eq!(STORAGE_KEY, "pi-web:settings-navigation");
        assert_eq!(DEFAULT_SECTION, "general");
        assert!(settings_section_requires_project("skills"));
        assert!(settings_section_requires_project("plugins"));
        // Mcp and models do not need a project.
        assert!(!settings_section_requires_project("mcp"));
        assert!(!settings_section_requires_project("models"));
        assert!(is_settings_section("general"));
        assert!(!is_settings_section("bogus"));
    }

    #[test]
    fn the_selection_keys_match_source() {
        // Models is always its own key.
        assert_eq!(selection_key("models", Some("/repo")).as_deref(), Some("models"));
        assert_eq!(selection_key("models", None).as_deref(), Some("models"));
        // With a cwd, the key is the JSON array.
        assert_eq!(
            selection_key("skills", Some("/repo")).as_deref(),
            Some("[\"skills\",\"/repo\"]")
        );
        // Mcp without a project keeps the bare name.
        assert_eq!(selection_key("mcp", None).as_deref(), Some("mcp"));
        // Any other section without a cwd has no key.
        assert_eq!(selection_key("skills", None), None);
        assert_eq!(selection_key("agents", None), None);
    }

    #[test]
    fn the_state_parses_only_objects() {
        let state = parse_state("{\"section\":\"models\"}").unwrap();
        assert_eq!(state.section.as_deref(), Some("models"));
        assert_eq!(state.selections, None);
        // A malformed value or a non-object answers None.
        assert_eq!(parse_state("[]"), None);
        assert_eq!(parse_state("nope"), None);
        // A non-string section reads as undefined.
        let state = parse_state("{\"section\":3}").unwrap();
        assert_eq!(state.section, None);
        // Selections are a string map.
        let state = parse_state("{\"selections\":{\"mcp\":\"global\"}}").unwrap();
        assert_eq!(
            state.selections,
            Some(vec![("mcp".to_string(), "global".to_string())])
        );
    }

    #[test]
    fn the_section_round_trips() {
        let mut storage = MemoryStorage::default();
        assert_eq!(get_last_settings_section(None, Some(&storage)), "general");
        set_last_settings_section("models", Some(&mut storage));
        assert_eq!(
            get_last_settings_section(None, Some(&storage)),
            "models"
        );
        // A project section without a cwd falls back to general.
        set_last_settings_section("skills", Some(&mut storage));
        assert_eq!(get_last_settings_section(None, Some(&storage)), "general");
        assert_eq!(
            get_last_settings_section(Some("/repo"), Some(&storage)),
            "skills"
        );
        // An invalid stored section falls back.
        storage
            .map
            .insert(STORAGE_KEY.to_string(), "{\"section\":\"bogus\"}".to_string());
        assert_eq!(
            get_last_settings_section(Some("/repo"), Some(&storage)),
            "general"
        );
    }

    #[test]
    fn no_storage_answers_the_defaults() {
        assert_eq!(get_last_settings_section(Some("/repo"), None), "general");
        assert_eq!(get_last_settings_selection("models", None, None), None);
        set_last_settings_section("models", None);
        set_last_settings_selection("models", "openai", None, None);
    }

    #[test]
    fn the_selection_round_trips_per_section() {
        let mut storage = MemoryStorage::default();
        assert_eq!(
            get_last_settings_selection("mcp", None, Some(&storage)),
            None
        );
        set_last_settings_selection("mcp", "global", None, Some(&mut storage));
        assert_eq!(
            get_last_settings_selection("mcp", None, Some(&storage)).as_deref(),
            Some("global")
        );
        // A project section keeps one selection per cwd.
        set_last_settings_selection("skills", "deploy", Some("/repo"), Some(&mut storage));
        assert_eq!(
            get_last_settings_selection("skills", Some("/repo"), Some(&storage)).as_deref(),
            Some("deploy")
        );
        assert_eq!(
            get_last_settings_selection("skills", Some("/other"), Some(&storage)),
            None
        );
        // An empty value is not stored, and an empty stored one reads as none.
        set_last_settings_selection("mcp", "", None, Some(&mut storage));
        assert_eq!(
            get_last_settings_selection("mcp", None, Some(&storage)).as_deref(),
            Some("global")
        );
    }

    #[test]
    fn a_project_section_without_a_cwd_has_no_selection() {
        let mut storage = MemoryStorage::default();
        set_last_settings_selection("skills", "deploy", None, Some(&mut storage));
        assert!(storage.map.is_empty());
        assert_eq!(
            get_last_settings_selection("skills", None, Some(&storage)),
            None
        );
    }

    #[test]
    fn a_failing_storage_falls_back_quietly() {
        let storage = MemoryStorage {
            fail: true,
            ..Default::default()
        };
        assert_eq!(
            get_last_settings_section(Some("/repo"), Some(&storage)),
            "general"
        );
        assert_eq!(
            get_last_settings_selection("models", None, Some(&storage)),
            None
        );
    }
}
