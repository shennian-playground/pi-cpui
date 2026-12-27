//! JSONC config parsing: jsonc-to-json strips comments/trailing
//! commas, serde_json parses. Replaces the hand-rolled stripper
//! (translated from pi-web lib/jsonc.ts) with mature crates.

use crate::lib::codemode_settings::SettingsValue;

fn convert(v: serde_json::Value) -> SettingsValue {
    match v {
        serde_json::Value::Null => SettingsValue::Null,
        serde_json::Value::Bool(b) => SettingsValue::Bool(b),
        serde_json::Value::Number(n) => SettingsValue::Number(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => SettingsValue::String(s),
        serde_json::Value::Array(items) => {
            SettingsValue::Array(items.into_iter().map(convert).collect())
        }
        serde_json::Value::Object(map) => SettingsValue::Object(
            map.into_iter().map(|(k, v)| (k, convert(v))).collect(),
        ),
    }
}


/// Strip comments/trailing commas via json_comments, returning text
/// (for callers that parse with their own parser).
pub fn strip_json_comments(input: &str) -> String {
    jsonc_to_json::jsonc_to_json(input).into_owned()
}

pub fn parse_jsonc(text: &str) -> Result<SettingsValue, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Direct parse first: jsonc-to-json mangles some pretty JSON whose
    // strings contain // (observed dropping a comma, 2026-12-27).
    let v: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => {
            let json = jsonc_to_json::jsonc_to_json(text);
            serde_json::from_str(&json).map_err(|e| e.to_string())?
        }
    };
    Ok(convert(v))
}

pub fn parse_jsonc_config(
    text: &str,
) -> Result<crate::lib::mcp_config_values::ConfigValue, String> {
    fn conv(
        value: SettingsValue,
    ) -> crate::lib::mcp_config_values::ConfigValue {
        use crate::lib::codemode_settings::SettingsValue as S;
        use crate::lib::mcp_config_values::ConfigValue as C;
        match value {
            S::Undefined => C::Undefined,
            S::Null => C::Null,
            S::Bool(value) => C::Bool(value),
            S::Number(value) => C::Number(value),
            S::String(value) => C::String(value),
            S::Array(items) => C::Array(items.into_iter().map(conv).collect()),
            S::Object(entries) => C::Object(
                entries.into_iter().map(|(k, v)| (k, conv(v))).collect(),
            ),
        }
    }
    parse_jsonc(text).map(conv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comments_and_trailing_commas() {
        let v = parse_jsonc("{\"a\":1, // x\n\"b\":[1,2,],}").unwrap();
        let obj = v.as_object().unwrap();
        assert_eq!(obj.get("a").and_then(|x| x.as_f64()), Some(1.0));
    }

    #[test]
    fn keeps_comment_like_strings() {
        let v = parse_jsonc("{\"a\":\"// not /* here */\"}").unwrap();
        let obj = v.as_object().unwrap();
        assert_eq!(obj.get("a").and_then(|x| x.as_str()), Some("// not /* here */"));
    }
}
