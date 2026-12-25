//! Translated from pi-web `lib/mcp-config-key.ts`: how an `mcp.json` entry is identified
//! across the modules that compare entries.
//!
//! The MCP host diffs what it registered against the files, and Settings › MCP lists
//! entries with the key their last known status was recorded under. The host writes those
//! statuses too, and the reader already imports the host's module chain, so both live here
//! rather than in either of them.
//!
//! TODO(untranslated): `createHmac("sha256", randomBytes(32))` — the crate has no crypto
//! dependency and no per-process secret store, so the digest is produced by `sign`, which
//! integration supplies (HMAC-SHA256 of the canonical JSON under a process-random key,
//! base64url). `canonical_json` and the entry-key rule are the source's.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/mcp-config-key.ts";

/// How deep `canonical_json()` follows arrays and objects. Real entries are a few levels
/// deep; the entries hashed include an untrusted repository's `.pi/mcp.json`, which
/// `JSON.parse` accepts hundreds of thousands of levels deep, and one recursion per level
/// would overflow the stack at a few thousand.
pub const MCP_CONFIG_KEY_MAX_DEPTH: usize = 64;

/// What stands for an array or object below the depth limit: not JSON, so no value prints
/// as it.
pub const TOO_DEEP: &str = "<too deep>";

/// The process-wide secret store, `globalThis[Symbol.for("pi-web:mcp-config-key-secret")]`.
pub const CONFIG_KEY_SECRET: &str = "pi-web:mcp-config-key-secret";

/// `JSON.stringify()` of a string.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `JSON.stringify()` of a number: an integer has no fraction part.
fn json_number(value: f64) -> String {
    if !value.is_finite() {
        return "null".to_string();
    }
    if value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{}", value as i64);
    }
    let mut text = format!("{value}");
    if let Some(dot) = text.find('.') {
        if !text[dot..].contains('e') {
            text = text.trim_end_matches('0').trim_end_matches('.').to_string();
        }
    }
    text
}

/// `JSON.stringify()` of a primitive; `Undefined` prints as `null`, as the source's `?? "null"`.
pub fn json_primitive(value: &ConfigValue) -> String {
    match value {
        ConfigValue::Undefined | ConfigValue::Null => "null".to_string(),
        ConfigValue::Bool(true) => "true".to_string(),
        ConfigValue::Bool(false) => "false".to_string(),
        ConfigValue::Number(number) => json_number(*number),
        ConfigValue::String(text) => json_string(text),
        ConfigValue::Array(_) | ConfigValue::Object(_) => "null".to_string(),
    }
}

/// JSON with sorted keys, so an entry compares equal however its file orders it.
///
/// Total: past `MCP_CONFIG_KEY_MAX_DEPTH` levels an array or object prints as a fixed
/// marker instead of being followed. The result only has to be the same for the same value,
/// so two entries that differ only that deep compare equal.
pub fn canonical_json(value: &ConfigValue, depth: usize) -> String {
    match value {
        ConfigValue::Array(items) => {
            if depth >= MCP_CONFIG_KEY_MAX_DEPTH {
                return TOO_DEEP.to_string();
            }
            let parts: Vec<String> = items
                .iter()
                .map(|item| canonical_json(item, depth + 1))
                .collect();
            format!("[{}]", parts.join(","))
        }
        ConfigValue::Object(entries) => {
            if depth >= MCP_CONFIG_KEY_MAX_DEPTH {
                return TOO_DEEP.to_string();
            }
            let mut sorted: Vec<&(String, ConfigValue)> = entries.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            let parts: Vec<String> = sorted
                .into_iter()
                .map(|(key, value)| {
                    format!("{}:{}", json_string(key), canonical_json(value, depth + 1))
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        other => json_primitive(other),
    }
}

/// `canonicalJson(value)` with `depth = 0`.
pub fn canonical_json_at_root(value: &ConfigValue) -> String {
    canonical_json(value, 0)
}

/// What identifies an entry's content, so a status recorded for it can be dropped once the
/// entry changes: an HMAC of its canonical JSON (sorted keys) under a key this process
/// picked at random. Never the JSON itself, which would carry every literal env and header
/// value to the browser, and not a plain hash either, which a weak password in an otherwise
/// visible entry would not survive. Stable for the life of the process, like the statuses it
/// is compared with.
pub fn mcp_config_key(value: &ConfigValue, sign: &dyn Fn(&str) -> String) -> String {
    sign(&canonical_json_at_root(value))
}

/// The key of an `mcp.json` entry as pi loads it: the validator's copy when it accepts the
/// entry (`validated`, the return of `validateMcpServerConfig()`), else the entry as written.
///
/// The copy has the exposure aliases resolved (`codemode-deferred` reads `codemode`), and it
/// is what `loadMcpConfig()` hands the MCP host, so the host and Settings key an entry
/// alike.
pub fn mcp_entry_config_key(
    value: &ConfigValue,
    validated: Option<&ConfigValue>,
    sign: &dyn Fn(&str) -> String,
) -> String {
    match validated.filter(|validated| validated.as_object().is_some()) {
        Some(validated) => mcp_config_key(validated, sign),
        None => mcp_config_key(value, sign),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(text: &str) -> String {
        // Stands in for the HMAC: the tests pin the canonical JSON, not the digest.
        format!("len:{}", text.len())
    }

    #[test]
    fn keys_are_sorted_so_order_does_not_matter() {
        let a = ConfigValue::object(vec![
            ("b", ConfigValue::Number(2.0)),
            ("a", ConfigValue::String("x".to_string())),
        ]);
        let b = ConfigValue::object(vec![
            ("a", ConfigValue::String("x".to_string())),
            ("b", ConfigValue::Number(2.0)),
        ]);
        assert_eq!(canonical_json_at_root(&a), r#"{"a":"x","b":2}"#);
        assert_eq!(canonical_json_at_root(&a), canonical_json_at_root(&b));
        assert_eq!(mcp_config_key(&a, &sign), "len:15");
    }

    #[test]
    fn arrays_and_primitives_print_as_json() {
        let value = ConfigValue::Array(vec![
            ConfigValue::Null,
            ConfigValue::Bool(true),
            ConfigValue::Number(1.5),
            ConfigValue::String("a\"b".to_string()),
            ConfigValue::Undefined,
        ]);
        assert_eq!(
            canonical_json_at_root(&value),
            r#"[null,true,1.5,"a\"b",null]"#
        );
        assert_eq!(json_primitive(&ConfigValue::Number(2.0)), "2");
        assert_eq!(json_primitive(&ConfigValue::Number(-0.25)), "-0.25");
        assert_eq!(json_primitive(&ConfigValue::Number(f64::NAN)), "null");
    }

    #[test]
    fn a_deep_array_prints_the_marker() {
        let mut value = ConfigValue::Array(Vec::new());
        for _ in 0..MCP_CONFIG_KEY_MAX_DEPTH {
            value = ConfigValue::Array(vec![value]);
        }
        let deep = canonical_json(&value, 0);
        assert!(deep.contains(TOO_DEEP));
        assert_eq!(MCP_CONFIG_KEY_MAX_DEPTH, 64);
        assert_eq!(
            canonical_json(
                &ConfigValue::Array(vec![ConfigValue::Number(1.0)]),
                MCP_CONFIG_KEY_MAX_DEPTH - 1
            ),
            "[1]"
        );
    }

    #[test]
    fn the_validator_copy_wins_when_it_is_a_record() {
        let written = ConfigValue::object(vec![(
            "exposure",
            ConfigValue::String("codemode-deferred".to_string()),
        )]);
        let validated = ConfigValue::object(vec![(
            "exposure",
            ConfigValue::String("codemode".to_string()),
        )]);
        assert_ne!(
            mcp_entry_config_key(&written, None, &sign),
            mcp_entry_config_key(&written, Some(&validated), &sign)
        );
        assert_eq!(
            mcp_entry_config_key(&written, Some(&validated), &sign),
            mcp_config_key(&validated, &sign)
        );
        // A refusal (`undefined` or a string) keys the entry as written.
        assert_eq!(
            mcp_entry_config_key(
                &written,
                Some(&ConfigValue::String("invalid".to_string())),
                &sign
            ),
            mcp_config_key(&written, &sign)
        );
        assert_eq!(CONFIG_KEY_SECRET, "pi-web:mcp-config-key-secret");
    }
}


#[cfg(test)]
mod mcp_config_key_depth_tests {
    use super::*;

    fn sign(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn nested_objects_sort_keys_recursively() {
        let value = ConfigValue::object(vec![(
            "outer".to_string(),
            ConfigValue::object(vec![
                ("z".to_string(), ConfigValue::Number(1.0)),
                ("a".to_string(), ConfigValue::Number(2.0)),
            ]),
        )]);
        assert_eq!(
            canonical_json_at_root(&value),
            r#"{"outer":{"a":2,"z":1}}"#
        );
    }

    #[test]
    fn strings_and_control_characters_are_escaped() {
        let value = ConfigValue::object(vec![
            ("key".to_string(), ConfigValue::String("a\"b\\c\nd\t".to_string())),
            ("control".to_string(), ConfigValue::String("\u{1}".to_string())),
        ]);
        assert_eq!(
            canonical_json_at_root(&value),
            r#"{"control":"\u0001","key":"a\"b\\c\nd\t"}"#
        );
    }

    #[test]
    fn the_depth_marker_is_not_valid_json_and_stops_recursion() {
        let deep = ConfigValue::Array(vec![ConfigValue::Array(vec![
            ConfigValue::Number(1.0),
        ])]);
        assert_eq!(canonical_json(&deep, MCP_CONFIG_KEY_MAX_DEPTH - 1), "[<too deep>]");
        assert_eq!(canonical_json(&deep, MCP_CONFIG_KEY_MAX_DEPTH), TOO_DEEP);
    }

    #[test]
    fn the_signing_callback_sees_the_canonical_text() {
        let value = ConfigValue::object(vec![
            ("b".to_string(), ConfigValue::Bool(true)),
            ("a".to_string(), ConfigValue::Null),
        ]);
        assert_eq!(mcp_config_key(&value, &sign), r#"{"a":null,"b":true}"#);
    }

    #[test]
    fn a_non_object_validation_result_does_not_replace_the_written_entry() {
        let written = ConfigValue::object(vec![("command".to_string(), ConfigValue::String("npx".to_string()))]);
        let invalid = ConfigValue::String("invalid".to_string());
        assert_eq!(
            mcp_entry_config_key(&written, Some(&invalid), &sign),
            canonical_json_at_root(&written)
        );
    }
}
