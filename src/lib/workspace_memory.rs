//! Translated from pi-web lib/workspace-memory.ts, function by function: per
//! workspace "last open session" memory in localStorage, best-effort.
//! `STORAGE_KEY = "pi-web:last-open-by-workspace"`; `readWorkspaceMap(storage,
//! storageKey)` — no value → `{}`; a JSON parse that throws or yields anything
//! but a non-null, non-array object → `{}`; else the parsed record;
//! `getLastOpenSession(workspaceKey, storage)` — no storage or a throw → null;
//! the map's value when it is a non-empty string, else null;
//! `setLastOpenSession(workspaceKey, sessionId, storage)` — no storage → return;
//! read the map, set the entry, store `JSON.stringify(map)`; a throw is
//! swallowed ("storage unavailable — memory is best-effort");
//! `clearLastOpen(workspaceKey, storage)` — no storage → return; a key not in
//! the map returns without writing; deleting the entry drops the whole storage
//! key when nothing is remembered (`removeItem`), else stores the smaller map;
//! a throw is ignored; and `workspaceKeyOf(session)` — `projectKey ??
//! projectRoot ?? cwd` (the server-provided project identity when known, so
//! Windows path variants and all worktrees of one repo share one memory slot;
//! transient and legacy session objects fall back to projectRoot/cwd).
//!
//! TODO(untranslated): `localStorage`/`getBrowserStorage` (lib/browser-storage.ts)
//! — the browser; the key, the JSON map shape and all the fallbacks are here.

pub const MODULE: &str = "lib/workspace-memory.ts";

/// The storage key the last-open map lives under.
pub const STORAGE_KEY: &str = "pi-web:last-open-by-workspace";

/// The storage interface the module reads and writes.
pub trait StorageLike {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()>;
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()>;
    fn remove_item(&mut self, key: &str) -> Result<(), ()>;
}

/// A string per workspace key, as stored under `storageKey`.
pub type WorkspaceMap = Vec<(String, String)>;

/// `readWorkspaceMap(storage, storageKey)`: the stored map, empty when missing
/// or malformed.
pub fn read_workspace_map(storage: &dyn StorageLike, storage_key: &str) -> WorkspaceMap {
    let raw = match storage.get_item(storage_key) {
        Ok(Some(raw)) => raw,
        _ => return Vec::new(),
    };
    if raw.is_empty() {
        return Vec::new();
    }
    parse_workspace_json(&raw).unwrap_or_default()
}

/// `JSON.parse(raw)` accepted only as a non-null, non-array object of strings.
pub fn parse_workspace_json(raw: &str) -> Option<WorkspaceMap> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut entries: WorkspaceMap = Vec::new();
    let bytes = inner.as_bytes();
    let mut index = 0usize;
    loop {
        // Skip whitespace and commas.
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let (key, next) = parse_json_string(inner, index)?;
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b':' {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        // Only string values are kept; other JSON values parse but are
        // skipped (their map entry reads as undefined in the source).
        if index < bytes.len() && bytes[index] == b'"' {
            let (value, next) = parse_json_string(inner, index)?;
            index = next;
            entries.push((key, value));
        } else {
            while index < bytes.len() && bytes[index] != b',' {
                index += 1;
            }
        }
    }
    Some(entries)
}

/// A JSON string literal starting at `start` (which must be a quote); returns
/// the decoded text and the index after the closing quote.
fn parse_json_string(text: &str, start: usize) -> Option<(String, usize)> {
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
                // Copy one UTF-8 character as written.
                let char_len = utf8_char_len(byte);
                out.push_str(text.get(index..index + char_len)?);
                index += char_len;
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

/// `JSON.stringify(map)` for a string→string map.
pub fn serialize_workspace_map(map: &WorkspaceMap) -> String {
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

fn map_get<'a>(map: &'a WorkspaceMap, key: &str) -> Option<&'a str> {
    map.iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

fn map_set(map: &mut WorkspaceMap, key: &str, value: &str) {
    match map.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = value.to_string(),
        None => map.push((key.to_string(), value.to_string())),
    }
}

fn map_remove(map: &mut WorkspaceMap, key: &str) -> bool {
    let before = map.len();
    map.retain(|(name, _)| name != key);
    before != map.len()
}

/// `getLastOpenSession(workspaceKey, storage)`: the remembered session id, or
/// null when none/stale.
pub fn get_last_open_session(workspace_key: &str, storage: Option<&dyn StorageLike>) -> Option<String> {
    let storage = storage?;
    let map = read_workspace_map(storage, STORAGE_KEY);
    match map_get(&map, workspace_key) {
        Some(id) if !id.is_empty() => Some(id.to_string()),
        _ => None,
    }
}

/// `setLastOpenSession(workspaceKey, sessionId, storage)`.
pub fn set_last_open_session(
    workspace_key: &str,
    session_id: &str,
    storage: Option<&mut dyn StorageLike>,
) {
    let Some(storage) = storage else {
        return;
    };
    let _ = (|| -> Result<(), ()> {
        let mut map = read_workspace_map(storage, STORAGE_KEY);
        map_set(&mut map, workspace_key, session_id);
        storage.set_item(STORAGE_KEY, &serialize_workspace_map(&map))
    })();
}

/// `clearLastOpen(workspaceKey, storage)`: drop the entry; remove the whole
/// storage key when nothing is remembered.
pub fn clear_last_open(workspace_key: &str, storage: Option<&mut dyn StorageLike>) {
    let Some(storage) = storage else {
        return;
    };
    let _ = (|| -> Result<(), ()> {
        let mut map = read_workspace_map(storage, STORAGE_KEY);
        if !map_remove(&mut map, workspace_key) {
            return Ok(());
        }
        if map.is_empty() {
            storage.remove_item(STORAGE_KEY)
        } else {
            storage.set_item(STORAGE_KEY, &serialize_workspace_map(&map))
        }
    })();
}

/// `workspaceKeyOf(session)`: `projectKey ?? projectRoot ?? cwd`.
pub fn workspace_key_of(
    cwd: &str,
    project_root: Option<&str>,
    project_key: Option<&str>,
) -> String {
    match (project_key, project_root) {
        (Some(key), _) if !key.is_empty() => key.to_string(),
        (_, Some(root)) if !root.is_empty() => root.to_string(),
        _ => cwd.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        map: HashMap<String, String>,
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
            Ok(self.map.get(key).cloned())
        }

        fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
            self.map.insert(key.to_string(), value.to_string());
            Ok(())
        }

        fn remove_item(&mut self, key: &str) -> Result<(), ()> {
            self.map.remove(key);
            Ok(())
        }
    }

    #[test]
    fn the_storage_key_matches_source() {
        assert_eq!(STORAGE_KEY, "pi-web:last-open-by-workspace");
    }

    #[test]
    fn the_map_parses_only_objects() {
        assert_eq!(
            parse_workspace_json("{\"/repo\":\"s1\"}"),
            Some(vec![("/repo".to_string(), "s1".to_string())])
        );
        assert_eq!(parse_workspace_json("{}"), Some(Vec::new()));
        // Arrays and primitives are rejected.
        assert_eq!(parse_workspace_json("[]"), None);
        assert_eq!(parse_workspace_json("\"x\""), None);
        assert_eq!(parse_workspace_json("not json"), None);
        // A corrupt object is rejected as a whole.
        assert_eq!(parse_workspace_json("{bad}"), None);
    }

    #[test]
    fn the_session_round_trips() {
        let mut storage = MemoryStorage::default();
        assert_eq!(get_last_open_session("/repo", Some(&storage)), None);
        set_last_open_session("/repo", "s1", Some(&mut storage));
        assert_eq!(
            get_last_open_session("/repo", Some(&storage)).as_deref(),
            Some("s1")
        );
        // Another workspace has nothing.
        assert_eq!(get_last_open_session("/other", Some(&storage)), None);
        // Stored under STORAGE_KEY as a JSON map.
        assert_eq!(
            storage.map.get(STORAGE_KEY).map(String::as_str),
            Some("{\"/repo\":\"s1\"}")
        );
    }

    #[test]
    fn no_storage_answers_null_or_does_nothing() {
        assert_eq!(get_last_open_session("/repo", None), None);
        set_last_open_session("/repo", "s1", None);
        clear_last_open("/repo", None);
    }

    #[test]
    fn clearing_drops_the_entry_and_then_the_key() {
        let mut storage = MemoryStorage::default();
        set_last_open_session("/repo", "s1", Some(&mut storage));
        set_last_open_session("/other", "s2", Some(&mut storage));
        // Clearing one leaves the other.
        clear_last_open("/repo", Some(&mut storage));
        assert_eq!(get_last_open_session("/repo", Some(&storage)), None);
        assert_eq!(
            get_last_open_session("/other", Some(&storage)).as_deref(),
            Some("s2")
        );
        // Clearing a key not in the map writes nothing.
        let before = storage.map.get(STORAGE_KEY).cloned();
        clear_last_open("/missing", Some(&mut storage));
        assert_eq!(storage.map.get(STORAGE_KEY).cloned(), before);
        // Clearing the last one removes the storage key entirely.
        clear_last_open("/other", Some(&mut storage));
        assert!(!storage.map.contains_key(STORAGE_KEY));
    }

    #[test]
    fn an_empty_stored_id_reads_as_none() {
        let mut storage = MemoryStorage::default();
        storage
            .map
            .insert(STORAGE_KEY.to_string(), "{\"/repo\":\"\"}".to_string());
        assert_eq!(get_last_open_session("/repo", Some(&storage)), None);
    }

    #[test]
    fn the_workspace_key_falls_back_through_project_identity() {
        assert_eq!(
            workspace_key_of("/repo/sub", Some("/repo"), Some("proj-1")),
            "proj-1"
        );
        assert_eq!(
            workspace_key_of("/repo/sub", Some("/repo"), None),
            "/repo"
        );
        assert_eq!(workspace_key_of("/repo/sub", None, None), "/repo/sub");
    }
}
