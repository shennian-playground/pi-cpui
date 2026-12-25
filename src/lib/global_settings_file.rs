//! Translated from pi-web lib/global-settings-file.ts.
//!
//! Locked read-modify-write of the global `settings.json` for keys pi's
//! SettingsManager has no setter for (`defaultTools`).
//!
//! `readGlobalSettings`/`updateGlobalSettings` are translated with
//! `std::fs`: `proper-lockfile`'s lock is a **directory** named
//! `<path>.lock` (mkdir is the atomic create), retried with the
//! source's backoff (10 retries, factor 2, 20 ms minimum, 500 ms
//! maximum), with a stale lock (older than the 10 s default) removed
//! before retrying; the write is `mkdirSync` of the parent, a `wx`
//! 0600 `{}` when the file is missing, and the pretty JSON back with
//! mode 0600.

use std::collections::BTreeMap;
use std::path::Path;

use crate::lib::codemode_settings::{json_stringify, SettingsValue};

pub const LOCK_RETRIES: u32 = 10;
pub const LOCK_MIN_TIMEOUT_MS: u64 = 20;
pub const LOCK_MAX_TIMEOUT_MS: u64 = 500;

/// `getGlobalSettingsPath(agentDir)`.
pub fn get_global_settings_path(agent_dir: &str) -> String {
    format!("{}/settings.json", agent_dir.trim_end_matches('/'))
}

/// A minimal strict-JSON parser for settings objects.
pub fn parse_json_value(text: &str) -> Result<SettingsValue, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut parser = JsonParser { chars: &chars, index: 0 };
    parser.skip_whitespace();
    let value = parser.value()?;
    parser.skip_whitespace();
    if parser.index != chars.len() {
        return Err("Unexpected trailing characters".to_string());
    }
    Ok(value)
}

struct JsonParser<'a> {
    chars: &'a [char],
    index: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_whitespace(&mut self) {
        while self.index < self.chars.len() && matches!(self.chars[self.index], ' ' | '\t' | '\n' | '\r') {
            self.index += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn value(&mut self) -> Result<SettingsValue, String> {
        self.skip_whitespace();
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => Ok(SettingsValue::String(self.string()?)),
            Some('t') => self.literal("true", SettingsValue::Bool(true)),
            Some('f') => self.literal("false", SettingsValue::Bool(false)),
            Some('n') => self.literal("null", SettingsValue::Null),
            Some(character) if character == '-' || character.is_ascii_digit() => self.number(),
            _ => Err("Invalid JSON value".to_string()),
        }
    }

    fn literal(&mut self, literal: &str, value: SettingsValue) -> Result<SettingsValue, String> {
        if self.chars[self.index..].iter().copied().take(literal.len()).collect::<String>() == literal {
            self.index += literal.len();
            Ok(value)
        } else {
            Err("Invalid JSON literal".to_string())
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.peek() != Some('"') {
            return Err("Expected string".to_string());
        }
        self.index += 1;
        let mut out = String::new();
        while let Some(character) = self.peek() {
            self.index += 1;
            match character {
                '"' => return Ok(out),
                '\\' => {
                    let escaped = self.peek().ok_or("Unterminated escape")?;
                    self.index += 1;
                    match escaped {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let hex: String = self.chars.get(self.index..self.index + 4).ok_or("Bad unicode escape")?.iter().collect();
                            self.index += 4;
                            out.push(char::from_u32(u32::from_str_radix(&hex, 16).map_err(|_| "Bad unicode escape")?).ok_or("Bad unicode escape")?);
                        }
                        _ => return Err("Invalid escape".to_string()),
                    }
                }
                c if (c as u32) < 0x20 => return Err("Control character in string".to_string()),
                c => out.push(c),
            }
        }
        Err("Unterminated string".to_string())
    }

    fn number(&mut self) -> Result<SettingsValue, String> {
        let start = self.index;
        if self.peek() == Some('-') {
            self.index += 1;
        }
        while let Some(character) = self.peek() {
            if character.is_ascii_digit() || matches!(character, '.' | 'e' | 'E' | '+' | '-') {
                self.index += 1;
            } else {
                break;
            }
        }
        let text: String = self.chars[start..self.index].iter().collect();
        text.parse::<f64>()
            .map(SettingsValue::Number)
            .map_err(|_| "Invalid number".to_string())
    }

    fn array(&mut self) -> Result<SettingsValue, String> {
        self.index += 1;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(']') {
            self.index += 1;
            return Ok(SettingsValue::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_whitespace();
            match self.peek() {
                Some(',') => {
                    self.index += 1;
                }
                Some(']') => {
                    self.index += 1;
                    return Ok(SettingsValue::Array(items));
                }
                _ => return Err("Expected , or ]".to_string()),
            }
        }
    }

    fn object(&mut self) -> Result<SettingsValue, String> {
        self.index += 1;
        let mut object = BTreeMap::new();
        self.skip_whitespace();
        if self.peek() == Some('}') {
            self.index += 1;
            return Ok(SettingsValue::Object(object));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.skip_whitespace();
            if self.peek() != Some(':') {
                return Err("Expected :".to_string());
            }
            self.index += 1;
            let value = self.value()?;
            object.insert(key, value);
            self.skip_whitespace();
            match self.peek() {
                Some(',') => {
                    self.index += 1;
                }
                Some('}') => {
                    self.index += 1;
                    return Ok(SettingsValue::Object(object));
                }
                _ => return Err("Expected , or }".to_string()),
            }
        }
    }
}

/// `parseSettings`: a missing file is `{}` (handled by the caller); an empty
/// text is `{}`; invalid JSON is an error naming the path.
pub fn parse_settings_text(path: &str, text: &str) -> Result<SettingsValue, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.is_empty() {
        return Ok(SettingsValue::Object(BTreeMap::new()));
    }
    match parse_json_value(text) {
        Ok(value @ SettingsValue::Object(_)) => Ok(value),
        Ok(_) => Err("Invalid settings.json: expected an object".to_string()),
        Err(reason) => Err(format!("{path}: {reason}")),
    }
}

/// `defaultToolEntries`: raw entries including modifiers; undefined when unset.
pub fn default_tool_entries(settings: &BTreeMap<String, SettingsValue>) -> Result<Option<Vec<String>>, String> {
    match settings.get("defaultTools") {
        None | Some(SettingsValue::Undefined) => Ok(None),
        Some(SettingsValue::Array(items)) => {
            let mut entries = Vec::new();
            for item in items {
                match item {
                    SettingsValue::String(value) => entries.push(value.clone()),
                    _ => return Err("Invalid settings.json: defaultTools must be an array of strings".to_string()),
                }
            }
            Ok(Some(entries))
        }
        Some(_) => Err("Invalid settings.json: defaultTools must be an array of strings".to_string()),
    }
}

/// `JSON.stringify(settings, null, 2)` for a settings object.
pub fn stringify_settings_pretty(settings: &BTreeMap<String, SettingsValue>) -> String {
    fn pretty(value: &SettingsValue, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        let child_pad = "  ".repeat(indent + 1);
        match value {
            SettingsValue::Object(object) if !object.is_empty() => {
                let body = object
                    .iter()
                    .map(|(key, value)| format!("{child_pad}{}: {}", json_stringify(&SettingsValue::String(key.clone())), pretty(value, indent + 1)))
                    .collect::<Vec<_>>()
                    .join(",\n");
                format!("{{\n{body}\n{pad}}}")
            }
            SettingsValue::Array(items) if !items.is_empty() => {
                let body = items
                    .iter()
                    .map(|item| format!("{child_pad}{}", pretty(item, indent + 1)))
                    .collect::<Vec<_>>()
                    .join(",\n");
                format!("[\n{body}\n{pad}]")
            }
            other => json_stringify(other),
        }
    }
    pretty(&SettingsValue::Object(settings.clone()), 0)
}

/// `settingsFileExists`/`existsSync(path)`.
pub fn settings_file_exists(path: &str) -> bool {
    Path::new(path).exists()
}

/// `proper-lockfile`'s default stale threshold, in ms.
pub const LOCK_STALE_MS: u64 = 10_000;

/// `lockfile.lock(path, LOCK_OPTIONS)`: the lock is the
/// directory `<path>.lock`, created with mkdir (the atomic
/// create), retried with the source's backoff. A lock older
/// than the stale threshold is removed before retrying.
/// The directory is removed when the lock is dropped.
pub struct SettingsLock {
    lock_path: String,
}

impl Drop for SettingsLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir(&self.lock_path);
    }
}

/// `lockfile.lock(path, LOCK_OPTIONS)`: `None` when the
/// lock could not be taken within the retries.
pub fn lock_settings_file(path: &str) -> Option<SettingsLock> {
    let lock_path = format!("{path}.lock");
    let mut retries = 0u32;
    loop {
        match std::fs::create_dir(&lock_path) {
            Ok(()) => return Some(SettingsLock { lock_path }),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                // A stale lock is removed and retried.
                let stale = std::fs::metadata(&lock_path)
                    .ok()
                    .and_then(|metadata| metadata.modified().ok())
                    .map(|modified| {
                        std::time::SystemTime::now()
                            .duration_since(modified)
                            .map(|elapsed| elapsed.as_millis() as u64)
                            .unwrap_or(0)
                            > LOCK_STALE_MS
                    })
                    .unwrap_or(false);
                if stale {
                    let _ = std::fs::remove_dir(&lock_path);
                }
                retries += 1;
                if retries > LOCK_RETRIES {
                    return None;
                }
                let delay = (LOCK_MIN_TIMEOUT_MS * 2u64.pow(retries - 1))
                    .min(LOCK_MAX_TIMEOUT_MS);
                std::thread::sleep(std::time::Duration::from_millis(delay));
            }
            Err(_) => return None,
        }
    }
}

/// `readGlobalSettings(settingsPath, read)`: the settings
/// under the lock; a missing file reads as `{}` without
/// being created.
pub fn read_global_settings<T>(
    settings_path: &str,
    read: impl FnOnce(&BTreeMap<String, SettingsValue>) -> Result<T, String>,
) -> Result<T, String> {
    if !settings_file_exists(settings_path) {
        return read(&BTreeMap::new());
    }
    let _lock = lock_settings_file(settings_path).ok_or_else(|| format!("{settings_path}: could not lock settings file"))?;
    let text = std::fs::read_to_string(settings_path)
        .map_err(|error| format!("{settings_path}: {error}"))?;
    let settings = parse_settings_text(settings_path, &text)?;
    match settings {
        SettingsValue::Object(object) => read(&object),
        _ => Err("Invalid settings.json: expected an object".to_string()),
    }
}

/// `updateGlobalSettings(settingsPath, update)`: the
/// settings changed under the lock and written back with
/// mode 0600. `update` mutates the object it is given; a
/// file that does not parse is left untouched.
pub fn update_global_settings<T>(
    settings_path: &str,
    update: impl FnOnce(&mut BTreeMap<String, SettingsValue>) -> Result<T, String>,
) -> Result<T, String> {
    use std::os::unix::fs::OpenOptionsExt;

    if let Some(parent) = Path::new(settings_path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|error| error.to_string())?;
        }
    }
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(settings_path)
    {
        Ok(_) => {}
        Err(error)
            if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.to_string()),
    }
    let _lock = lock_settings_file(settings_path).ok_or_else(|| format!("{settings_path}: could not lock settings file"))?;
    let text = std::fs::read_to_string(settings_path)
        .map_err(|error| format!("{settings_path}: {error}"))?;
    let settings = parse_settings_text(settings_path, &text)?;
    let mut settings = match settings {
        SettingsValue::Object(object) => object,
        _ => {
            return Err("Invalid settings.json: expected an object".to_string());
        }
    };
    let result = update(&mut settings)?;
    std::fs::write(settings_path, stringify_settings_pretty(&settings))
        .map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            settings_path,
            std::fs::Permissions::from_mode(0o600),
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(entries: &[(&str, SettingsValue)]) -> BTreeMap<String, SettingsValue> {
        entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect()
    }

    #[test]
    fn path_matches_source() {
        assert_eq!(get_global_settings_path("/agent"), "/agent/settings.json");
        assert_eq!(get_global_settings_path("/agent/"), "/agent/settings.json");
    }

    #[test]
    fn parses_json_objects_and_rejects_non_objects() {
        let value = parse_json_value("{\"a\":1,\"b\":[true,null,\"x\"]}").unwrap();
        let object = value.as_object().unwrap();
        assert_eq!(object.get("a"), Some(&SettingsValue::Number(1.0)));
        assert!(parse_json_value("[]").unwrap().as_object().is_none());
        assert!(parse_json_value("{").is_err());
        assert!(parse_json_value("{\"a\":1} trailing").is_err());
    }

    #[test]
    fn parsing_settings_handles_bom_and_empty_files() {
        assert_eq!(parse_settings_text("p", ""), Ok(SettingsValue::Object(BTreeMap::new())));
        assert_eq!(parse_settings_text("p", "\u{feff}{}"), Ok(SettingsValue::Object(BTreeMap::new())));
        assert_eq!(parse_settings_text("p", "[]"), Err("Invalid settings.json: expected an object".to_string()));
        let error = parse_settings_text("p", "{").unwrap_err();
        assert!(error.starts_with("p: "), "{error}");
    }

    #[test]
    fn default_tools_require_string_entries() {
        let settings = object(&[("defaultTools", SettingsValue::Array(vec![
            SettingsValue::String("+codemode".into()),
            SettingsValue::String("read".into()),
        ]))]);
        assert_eq!(default_tool_entries(&settings).unwrap(), Some(vec!["+codemode".into(), "read".into()]));
        assert_eq!(default_tool_entries(&BTreeMap::new()).unwrap(), None);
        let invalid = object(&[("defaultTools", SettingsValue::Array(vec![SettingsValue::Number(1.0)]))]);
        assert!(default_tool_entries(&invalid).is_err());
        let invalid = object(&[("defaultTools", SettingsValue::String("read".into()))]);
        assert!(default_tool_entries(&invalid).is_err());
    }

    #[test]
    fn pretty_output_uses_two_spaces() {
        let settings = object(&[("a", SettingsValue::Number(1.0))]);
        assert_eq!(stringify_settings_pretty(&settings), "{\n  \"a\": 1\n}");
    }
}

#[cfg(test)]
mod global_settings_file_depth_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-global-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_lock_is_a_directory_beside_the_file() {
        // `proper-lockfile` creates the lock at `<path>.lock`.
        let dir = temp_dir("lock");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{}").unwrap();
        let path_text = path.to_string_lossy().into_owned();
        let lock_path = format!("{path_text}.lock");
        let held = lock_settings_file(&path_text).unwrap();
        assert!(std::path::Path::new(&lock_path).is_dir());
        // A second lock cannot be taken while it is held.
        assert!(lock_settings_file(&path_text).is_none());
        drop(held);
        assert!(!std::path::Path::new(&lock_path).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_reads_as_empty_without_being_created() {
        let dir = temp_dir("missing");
        let path = dir.join("settings.json");
        let path_text = path.to_string_lossy().into_owned();
        let read = read_global_settings(&path_text, |settings| {
            Ok(settings.is_empty())
        })
        .unwrap();
        assert!(read);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_read_answers_the_parsed_settings() {
        let dir = temp_dir("read");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{\"a\": 1}").unwrap();
        let path_text = path.to_string_lossy().into_owned();
        let read = read_global_settings(&path_text, |settings| {
            settings
                .get("a")
                .and_then(SettingsValue::as_f64)
                .ok_or_else(|| "missing".to_string())
        })
        .unwrap();
        assert_eq!(read, 1.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unparsable_file_is_named_in_the_error() {
        let dir = temp_dir("broken");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{").unwrap();
        let path_text = path.to_string_lossy().into_owned();
        let error = read_global_settings(&path_text, |_| Ok(())).unwrap_err();
        assert!(error.starts_with(&path_text), "{error}");
        // The file stays where it is.
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_update_creates_the_file_with_0600_and_pretty_json() {
        let dir = temp_dir("update");
        let path = dir.join("settings.json");
        let path_text = path.to_string_lossy().into_owned();
        let answered = update_global_settings(&path_text, |settings| {
            settings.insert("defaultTools".to_string(), SettingsValue::Array(vec![SettingsValue::String("+codemode".into())]));
            Ok(42)
        })
        .unwrap();
        assert_eq!(answered, 42);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            "{\n  \"defaultTools\": [\n    \"+codemode\"\n  ]\n}"
        );
        #[cfg(unix)]
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_update_leaves_an_unparsable_file_untouched() {
        let dir = temp_dir("update-broken");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{").unwrap();
        let path_text = path.to_string_lossy().into_owned();
        assert!(update_global_settings(&path_text, |_| Ok(())).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_update_creates_missing_parent_directories() {
        let dir = temp_dir("update-parent");
        let path = dir.join("nested").join("settings.json");
        let path_text = path.to_string_lossy().into_owned();
        update_global_settings(&path_text, |_| Ok(())).unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_backoff_matches_the_source_options() {
        assert_eq!(LOCK_RETRIES, 10);
        assert_eq!(LOCK_MIN_TIMEOUT_MS, 20);
        assert_eq!(LOCK_MAX_TIMEOUT_MS, 500);
        assert_eq!(LOCK_STALE_MS, 10_000);
    }
}
