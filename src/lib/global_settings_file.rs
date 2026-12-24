//! Translated from pi-web lib/global-settings-file.ts.
//!
//! Locked read-modify-write of the global `settings.json` for keys pi's
//! SettingsManager has no setter for (`defaultTools`).
//!
//! TODO(untranslated): readGlobalSettings / updateGlobalSettings — the
//! `proper-lockfile` lock, `mkdirSync` and the 0600 write are host file-system
//! operations. The JSON parsing and `defaultTools` validation are translated.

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

/// TODO(untranslated): readGlobalSettings — the lock and file read (see the
/// module TODO). The parse step is `parse_settings_text`.
/// TODO(untranslated): updateGlobalSettings — mkdir, lock, the 0600 initial
/// file and the write; `stringify_settings_pretty` is the JSON output.
pub fn settings_file_exists(path: &str) -> bool {
    Path::new(path).exists()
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
