//! Translated from pi-web lib/tool-preset-preference.ts, function by function:
//! the tool preset last picked in each project (`workspaceKeyOf`, so the
//! worktrees of one repo share a pick), in localStorage.
//! `STORAGE_KEY = "pi-web:tool-preset-by-project"` — the one pick for every
//! project this replaces (`pi-tool-preset`) is not read: it hid the
//! `defaultTools` of every other project's settings.json (#2204).
//! `getPreferredToolPreset(projectKey, storage)` — no storage or a throw →
//! `CONFIGURED_TOOL_PRESET`; else `readWorkspaceMap(storage, STORAGE_KEY)`,
//! the value when `Object.hasOwn(map, projectKey)`, and `isToolPreset(value) ?
//! value : CONFIGURED_TOOL_PRESET` — only an explicit pick from the tool
//! dropdown is ever stored, so a project with none means "never chose here",
//! and it falls back to the configured preset rather than silently pinning
//! pi-web's four built-ins over settings.json defaultTools (#700).
//! `setPreferredToolPreset(projectKey, preset, storage)` — no storage → return;
//! read the map, set `map[projectKey] = preset`, store
//! `JSON.stringify(map)`; a throw is swallowed ("browser storage is
//! best-effort").
//!
//! TODO(untranslated): `localStorage`/`getBrowserStorage` — the browser; the
//! key, the stored JSON map shape and both fallback rules are here.
//! Integration: `CONFIGURED_TOOL_PRESET`/`isToolPreset` (lib/tool-presets.ts),
//! `getBrowserStorage` (lib/browser-storage.ts) and `readWorkspaceMap`
//! (lib/workspace-memory.ts) are other files of this line; the map is passed
//! in here as a plain string→string store.

pub const MODULE: &str = "lib/tool-preset-preference.ts";

/// The storage key the per-project picks live under.
pub const STORAGE_KEY: &str = "pi-web:tool-preset-by-project";
/// The retired global key the source explicitly does not read.
pub const RETIRED_STORAGE_KEY: &str = "pi-tool-preset";

/// The presets the source knows (`isToolPreset`), from lib/tool-presets.ts's
/// `TOOL_PRESET_VALUES`.
pub const KNOWN_TOOL_PRESETS: [&str; 5] =
    ["configured", "none", "read-only", "default", "full"];
/// `CONFIGURED_TOOL_PRESET` (lib/tool-presets.ts): "send no override", so pi
/// resolves the loadout from settings.json defaultTools — the preset a project
/// with no pick falls back to.
pub const CONFIGURED_TOOL_PRESET: &str = "configured";

/// `isToolPreset(value)`.
pub fn is_tool_preset(value: &str) -> bool {
    KNOWN_TOOL_PRESETS.contains(&value)
}

/// A minimal storage interface: `getItem`/`setItem` that may throw.
pub trait StorageLike {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()>;
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()>;
}

/// `getPreferredToolPreset(projectKey, storage)`: the stored pick for the
/// project when it is a known preset, else the configured preset.
pub fn get_preferred_tool_preset(
    project_key: &str,
    storage: Option<&dyn StorageLike>,
) -> String {
    let Some(storage) = storage else {
        return CONFIGURED_TOOL_PRESET.to_string();
    };
    let result = (|| -> Option<String> {
        let raw = storage.get_item(STORAGE_KEY).ok()??;
        // `readWorkspaceMap` answers `{}` for a missing or corrupt entry.
        let map = parse_workspace_map(&raw).unwrap_or_default();
        let value = map
            .iter()
            .find(|(key, _)| key == project_key)
            .map(|(_, value)| value.as_str());
        Some(match value {
            Some(value) if is_tool_preset(value) => value.to_string(),
            _ => CONFIGURED_TOOL_PRESET.to_string(),
        })
    })();
    result.unwrap_or_else(|| CONFIGURED_TOOL_PRESET.to_string())
}

/// `setPreferredToolPreset(projectKey, preset, storage)`: set the project's
/// entry in the stored map; a storage failure is swallowed.
pub fn set_preferred_tool_preset(
    project_key: &str,
    preset: &str,
    storage: Option<&mut dyn StorageLike>,
) {
    let Some(storage) = storage else {
        return;
    };
    let _ = (|| -> Result<(), ()> {
        let raw = storage.get_item(STORAGE_KEY)?.unwrap_or_else(|| "{}".to_string());
        let mut map = parse_workspace_map(&raw).unwrap_or_default();
        match map.iter_mut().find(|(key, _)| key == project_key) {
            Some((_, value)) => *value = preset.to_string(),
            None => map.push((project_key.to_string(), preset.to_string())),
        }
        storage.set_item(STORAGE_KEY, &serialize_workspace_map(&map))
    })();
}

/// `readWorkspaceMap(storage, key)`'s shape: a JSON object of string values.
/// Unparsable text is an empty map here (the reader answers `{}` for a
/// missing or corrupt entry).
pub fn parse_workspace_map(raw: &str) -> Option<Vec<(String, String)>> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut entries = Vec::new();
    for pair in inner.split(',') {
        let pair = pair.trim();
        let (key, value) = pair.split_once(':')?;
        let key = unquote(key.trim())?;
        let value = unquote(value.trim())?;
        entries.push((key, value));
    }
    Some(entries)
}

fn unquote(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                other => out.push(other),
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

/// `JSON.stringify(map)`'s shape for a string→string map.
pub fn serialize_workspace_map(map: &[(String, String)]) -> String {
    let pairs: Vec<String> = map
        .iter()
        .map(|(key, value)| format!("{}:{}", json_string(key), json_string(value)))
        .collect();
    format!("{{{}}}", pairs.join(","))
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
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
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A storage backed by a map, with a switch to make reads or writes throw.
    #[derive(Default)]
    struct MemoryStorage {
        map: HashMap<String, String>,
        fail_reads: bool,
        fail_writes: bool,
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
            if self.fail_reads {
                return Err(());
            }
            Ok(self.map.get(key).cloned())
        }

        fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
            if self.fail_writes {
                return Err(());
            }
            self.map.insert(key.to_string(), value.to_string());
            Ok(())
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(STORAGE_KEY, "pi-web:tool-preset-by-project");
        assert_eq!(RETIRED_STORAGE_KEY, "pi-tool-preset");
        assert_eq!(CONFIGURED_TOOL_PRESET, "configured");
        assert!(is_tool_preset("configured"));
        assert!(is_tool_preset("read-only"));
        assert!(is_tool_preset("full"));
        assert!(is_tool_preset("none"));
        assert!(!is_tool_preset("bogus"));
    }

    #[test]
    fn no_storage_means_the_configured_preset() {
        assert_eq!(
            get_preferred_tool_preset("/repo", None),
            CONFIGURED_TOOL_PRESET
        );
    }

    #[test]
    fn a_project_with_no_pick_falls_back_to_the_configured_preset() {
        let storage = MemoryStorage::default();
        assert_eq!(
            get_preferred_tool_preset("/repo", Some(&storage)),
            CONFIGURED_TOOL_PRESET
        );
    }

    #[test]
    fn a_stored_pick_is_read_back() {
        let mut storage = MemoryStorage::default();
        set_preferred_tool_preset("/repo", "none", Some(&mut storage));
        assert_eq!(
            get_preferred_tool_preset("/repo", Some(&storage)),
            "none"
        );
        // Another project keeps the configured preset.
        assert_eq!(
            get_preferred_tool_preset("/other", Some(&storage)),
            CONFIGURED_TOOL_PRESET
        );
        // The value is stored under STORAGE_KEY as a JSON map.
        assert_eq!(
            storage.map.get(STORAGE_KEY).map(String::as_str),
            Some("{\"/repo\":\"none\"}")
        );
    }

    #[test]
    fn an_unknown_stored_value_falls_back() {
        let mut storage = MemoryStorage::default();
        storage
            .map
            .insert(STORAGE_KEY.to_string(), "{\"/repo\":\"bogus\"}".to_string());
        assert_eq!(
            get_preferred_tool_preset("/repo", Some(&storage)),
            CONFIGURED_TOOL_PRESET
        );
    }

    #[test]
    fn the_retired_global_key_is_never_read() {
        let mut storage = MemoryStorage::default();
        storage
            .map
            .insert(RETIRED_STORAGE_KEY.to_string(), "\"none\"".to_string());
        assert_eq!(
            get_preferred_tool_preset("/repo", Some(&storage)),
            CONFIGURED_TOOL_PRESET
        );
    }

    #[test]
    fn a_throw_reads_as_the_configured_preset() {
        let storage = MemoryStorage {
            fail_reads: true,
            ..Default::default()
        };
        assert_eq!(
            get_preferred_tool_preset("/repo", Some(&storage)),
            CONFIGURED_TOOL_PRESET
        );
    }

    #[test]
    fn a_failed_write_is_swallowed() {
        let mut storage = MemoryStorage {
            fail_writes: true,
            ..Default::default()
        };
        // No panic, nothing stored.
        set_preferred_tool_preset("/repo", "none", Some(&mut storage));
        assert!(storage.map.is_empty());
    }

    #[test]
    fn the_map_round_trips_through_json() {
        let map = vec![("/a".to_string(), "default".to_string())];
        let text = serialize_workspace_map(&map);
        assert_eq!(text, "{\"/a\":\"default\"}");
        assert_eq!(parse_workspace_map(&text), Some(map));
        assert_eq!(parse_workspace_map("{}"), Some(Vec::new()));
        assert_eq!(parse_workspace_map("not json"), None);
    }
}
