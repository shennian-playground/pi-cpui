//! Translated from pi-web lib/jsonc.ts.
//!
//! JSON with comments and trailing commas, as hand-edited config files use it.

/// `stripJsonComments`: drop line/block comments outside strings and trailing
/// commas before `}`/`]`, leaving string literals untouched. A block comment
/// becomes one space so it never joins two tokens.
pub fn strip_json_comments(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut without_comments = String::with_capacity(input.len());
    let mut index = 0usize;
    while index < chars.len() {
        match chars[index] {
            '"' => {
                // A string literal: copy verbatim, honouring backslash escapes.
                without_comments.push('"');
                index += 1;
                while index < chars.len() {
                    let character = chars[index];
                    without_comments.push(character);
                    index += 1;
                    if character == '\\' {
                        if index < chars.len() {
                            without_comments.push(chars[index]);
                            index += 1;
                        }
                    } else if character == '"' {
                        break;
                    }
                }
            }
            '/' if index + 1 < chars.len() && chars[index + 1] == '/' => {
                index += 2;
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '/' if index + 1 < chars.len() && chars[index + 1] == '*' => {
                without_comments.push(' ');
                index += 2;
                while index + 1 < chars.len() && !(chars[index] == '*' && chars[index + 1] == '/') {
                    index += 1;
                }
                index = (index + 2).min(chars.len());
            }
            character => {
                without_comments.push(character);
                index += 1;
            }
        }
    }

    // A trailing comma before `}`/`]`, outside a string.
    let chars: Vec<char> = without_comments.chars().collect();
    let mut out = String::with_capacity(without_comments.len());
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '"' {
            out.push('"');
            index += 1;
            while index < chars.len() {
                let character = chars[index];
                out.push(character);
                index += 1;
                if character == '\\' {
                    if index < chars.len() {
                        out.push(chars[index]);
                        index += 1;
                    }
                } else if character == '"' {
                    break;
                }
            }
            continue;
        }
        if chars[index] == ',' {
            let mut lookahead = index + 1;
            while lookahead < chars.len() && chars[lookahead].is_whitespace() {
                lookahead += 1;
            }
            if lookahead < chars.len() && matches!(chars[lookahead], '}' | ']') {
                index += 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// `parseJsonc`: a leading BOM, comments and trailing commas are allowed.
pub fn parse_jsonc(text: &str) -> Result<crate::lib::codemode_settings::SettingsValue, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    crate::lib::global_settings_file::parse_json_value(&strip_json_comments(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::codemode_settings::SettingsValue;

    #[test]
    fn strips_line_and_block_comments_outside_strings() {
        assert_eq!(strip_json_comments("{\"a\":1 // x\n}"), "{\"a\":1 \n}");
        assert_eq!(strip_json_comments("{\"a\":1 /* x */}"), "{\"a\":1  }");
        assert_eq!(strip_json_comments("{\"a\":\"// not /* here */\"}"), "{\"a\":\"// not /* here */\"}");
    }

    #[test]
    fn strips_trailing_commas() {
        assert_eq!(strip_json_comments("[1,2,]"), "[1,2]");
        assert_eq!(strip_json_comments("{\"a\":1, }"), "{\"a\":1 }");
        assert_eq!(strip_json_comments("[,1]"), "[,1]");
        assert_eq!(strip_json_comments("{\"a\":\",]\"}"), "{\"a\":\",]\"}");
    }

    #[test]
    fn an_unterminated_block_comment_is_an_error() {
        assert!(parse_jsonc("{ /* x").is_err());
    }

    #[test]
    fn parses_jsonc_values() {
        let value = parse_jsonc("\u{feff}{\n // c\n \"a\": [1,2,],\n}").unwrap();
        let object = value.as_object().unwrap();
        assert!(matches!(object.get("a"), Some(SettingsValue::Array(items)) if items.len() == 2));
        assert_eq!(parse_jsonc("1"), Ok(SettingsValue::Number(1.0)));
    }
}

/// `parseJsonc` answering the MCP config value type: the same parser, the
/// object entries in document order.
pub fn parse_jsonc_config(
    text: &str,
) -> Result<crate::lib::mcp_config_values::ConfigValue, String> {
    fn convert(
        value: crate::lib::codemode_settings::SettingsValue,
    ) -> crate::lib::mcp_config_values::ConfigValue {
        use crate::lib::codemode_settings::SettingsValue as S;
        use crate::lib::mcp_config_values::ConfigValue as C;
        match value {
            S::Undefined => C::Undefined,
            S::Null => C::Null,
            S::Bool(value) => C::Bool(value),
            S::Number(value) => C::Number(value),
            S::String(value) => C::String(value),
            S::Array(items) => C::Array(items.into_iter().map(convert).collect()),
            S::Object(entries) => {
                C::Object(entries.into_iter().map(|(k, v)| (k, convert(v))).collect())
            }
        }
    }
    parse_jsonc(text).map(convert)
}

#[cfg(test)]
mod jsonc_depth2_tests {
    use super::*;
    use crate::lib::mcp_config_values::ConfigValue;

    #[test]
    fn parse_jsonc_config_reads_comments_and_trailing_commas() {
        let value = parse_jsonc_config("{// c\n\"a\": [1, true, null,],}").unwrap();
        assert_eq!(
            value,
            ConfigValue::Object(vec![(
                "a".to_string(),
                ConfigValue::Array(vec![
                    ConfigValue::Number(1.0),
                    ConfigValue::Bool(true),
                    ConfigValue::Null,
                ]),
            )])
        );
        assert!(parse_jsonc_config("{bad").is_err());
    }
}

