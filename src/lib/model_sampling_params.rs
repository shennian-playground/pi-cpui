//! Translated from pi-web `lib/model-sampling-params.ts`: client/server helpers for a models.json
//! model's `samplingParams` (request body fields such as `temperature`, merged into every request) and
//! `samplingParamsByThinkingLevel` (the same, per pi thinking level, merged over them). Both are edited
//! as JSON text. pi's schema wants an object (and an object per level) and drops the whole models.json
//! on anything else, so text that is not one stays a string in the draft and Save refuses it.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_links::ParseJsonc;

pub const MODULE: &str = "lib/model-sampling-params.ts";

/// `JSON.stringify(value, null, 2)`, which the crate has no JSON writer for.
///
/// TODO(untranslated): `JSON.stringify()` is JavaScript's; the callback stands in for it.
pub type Stringify<'a> = &'a dyn Fn(&ConfigValue) -> String;

/// `SAMPLING_PARAMS_FIELDS`.
pub const SAMPLING_PARAMS_FIELDS: [&str; 2] = ["samplingParams", "samplingParamsByThinkingLevel"];

/// `SamplingParamsField`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingParamsField {
    SamplingParams,
    SamplingParamsByThinkingLevel,
}

impl SamplingParamsField {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SamplingParams => "samplingParams",
            Self::SamplingParamsByThinkingLevel => "samplingParamsByThinkingLevel",
        }
    }
}

/// `SAMPLING_PARAMS_APIS`: the APIs pi sends sampling params on; others ignore them.
pub const SAMPLING_PARAMS_APIS: [&str; 3] = [
    "openai-completions",
    "openai-responses",
    "azure-openai-responses",
];

/// Whether a model on this API (its own `api`, else its provider entry's) may get sampling params.
/// Unset means pi takes the API from the built-in provider of the same id (OpenRouter, Groq,
/// DeepSeek: `openai-completions`), which the panel cannot see, so the field shows.
pub fn sampling_params_apply(api: Option<&str>) -> bool {
    match api {
        Some(api) if !api.is_empty() => SAMPLING_PARAMS_APIS.contains(&api),
        _ => true,
    }
}

/// `THINKING_LEVELS`.
pub const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// The field's text: blank when unset, a draft string as typed, an object indented.
pub fn sampling_params_text(value: &ConfigValue, stringify: Stringify<'_>) -> String {
    match value {
        ConfigValue::Undefined => String::new(),
        ConfigValue::String(text) => text.clone(),
        other => stringify(other),
    }
}

/// Blank removes the key; an object is stored; anything else stays the typed text.
pub fn parse_sampling_params_text(text: &str, parse: ParseJsonc<'_>) -> ConfigValue {
    if text.trim().is_empty() {
        return ConfigValue::Undefined;
    }
    match parse(text) {
        Ok(value) if value.as_object().is_some() => value,
        _ => ConfigValue::String(text.to_string()),
    }
}

/// The text to show once the stored value changes: the typed text while it still reads as that value
/// (so typing is never reformatted), else the value itself (Clear, an undo, another model).
pub fn sync_sampling_params_text(
    text: &str,
    value: &ConfigValue,
    parse: ParseJsonc<'_>,
    stringify: Stringify<'_>,
) -> String {
    if sampling_params_text(&parse_sampling_params_text(text, parse), stringify)
        == sampling_params_text(value, stringify)
    {
        text.to_string()
    } else {
        sampling_params_text(value, stringify)
    }
}

/// Whether pi's schema accepts the value (unset counts).
pub fn valid_sampling_params(field: SamplingParamsField, value: &ConfigValue) -> bool {
    if matches!(value, ConfigValue::Undefined) {
        return true;
    }
    let Some(entries) = value.as_object() else {
        return false;
    };
    if field == SamplingParamsField::SamplingParams {
        return true;
    }
    THINKING_LEVELS.iter().all(|level| {
        let value = entries
            .iter()
            .find(|(key, _)| key == level)
            .map(|(_, value)| value);
        match value {
            None | Some(ConfigValue::Undefined) => true,
            Some(value) => value.as_object().is_some(),
        }
    })
}

/// `SamplingParamsError`: `model` is the entry's `provider/id`, so a refused save can name the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SamplingParamsError {
    pub model: String,
    pub field: SamplingParamsField,
}

impl SamplingParamsError {
    pub fn new(model: &str, field: SamplingParamsField) -> Self {
        Self {
            model: model.to_string(),
            field,
        }
    }

    pub fn message(&self) -> String {
        match self.field {
            SamplingParamsField::SamplingParams => {
                format!("samplingParams of {} must be a JSON object", self.model)
            }
            SamplingParamsField::SamplingParamsByThinkingLevel => format!(
                "samplingParamsByThinkingLevel of {} must be a JSON object of objects per thinking level",
                self.model
            ),
        }
    }
}

/// Throws for the first custom model whose sampling params pi would refuse.
pub fn check_sampling_params(config: &ConfigValue) -> Result<(), SamplingParamsError> {
    let Some(ConfigValue::Object(providers)) = config.get("providers") else {
        return Ok(());
    };
    for (provider_id, provider) in providers {
        if provider.as_object().is_none() {
            continue;
        }
        let Some(ConfigValue::Array(models)) = provider.get("models") else {
            continue;
        };
        for model in models {
            // The store drops models with a blank id before writing.
            if model.as_object().is_none() {
                continue;
            }
            if let Some(ConfigValue::String(id)) = model.get("id") {
                if id.trim().is_empty() {
                    continue;
                }
            }
            for field in SAMPLING_PARAMS_FIELDS {
                let field = match field {
                    "samplingParams" => SamplingParamsField::SamplingParams,
                    _ => SamplingParamsField::SamplingParamsByThinkingLevel,
                };
                let value = model.get(field.as_str()).unwrap_or(&ConfigValue::Undefined);
                if !valid_sampling_params(field, value) {
                    let id = match model.get("id") {
                        Some(ConfigValue::String(id)) => id.clone(),
                        _ => "?".to_string(),
                    };
                    return Err(SamplingParamsError::new(&format!("{provider_id}/{id}"), field));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `JSON.stringify(value, null, 2)` stand-in: objects one key per line, everything else flat.
    fn stringify(value: &ConfigValue) -> String {
        fn render(value: &ConfigValue, depth: usize) -> String {
            let pad = "  ".repeat(depth + 1);
            let close = "  ".repeat(depth);
            match value {
                ConfigValue::Undefined => "undefined".to_string(),
                ConfigValue::Null => "null".to_string(),
                ConfigValue::Bool(flag) => flag.to_string(),
                ConfigValue::Number(number) => format!("{number}"),
                ConfigValue::String(text) => format!("\"{text}\""),
                ConfigValue::Array(items) => {
                    if items.is_empty() {
                        return "[]".to_string();
                    }
                    let items: Vec<String> = items
                        .iter()
                        .map(|item| format!("{pad}{}", render(item, depth + 1)))
                        .collect();
                    format!("[\n{}\n{close}]", items.join(",\n"))
                }
                ConfigValue::Object(entries) => {
                    if entries.is_empty() {
                        return "{}".to_string();
                    }
                    let entries: Vec<String> = entries
                        .iter()
                        .map(|(key, value)| {
                            format!("{pad}\"{key}\": {}", render(value, depth + 1))
                        })
                        .collect();
                    format!("{{\n{}\n{close}}}", entries.join(",\n"))
                }
            }
        }
        render(value, 0)
    }

    /// A `parseJsonc` stand-in for the few documents the tests write.
    fn parse(text: &str) -> Result<ConfigValue, String> {
        let mut chars = text.trim().chars().peekable();
        parse_value(&mut chars)
    }

    fn parse_value(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<ConfigValue, String> {
        skip_space(chars);
        match chars.peek().copied() {
            Some('{') => {
                chars.next();
                let mut entries = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some('}') => {
                            chars.next();
                            return Ok(ConfigValue::Object(entries));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        Some('"') => {
                            let key = parse_string(chars)?;
                            skip_space(chars);
                            if chars.next() != Some(':') {
                                return Err("expected :".to_string());
                            }
                            entries.push((key, parse_value(chars)?));
                        }
                        _ => return Err("bad object".to_string()),
                    }
                }
            }
            Some('[') => {
                chars.next();
                let mut items = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some(']') => {
                            chars.next();
                            return Ok(ConfigValue::Array(items));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        _ => items.push(parse_value(chars)?),
                    }
                }
            }
            Some('"') => Ok(ConfigValue::String(parse_string(chars)?)),
            Some('t') => expect(chars, "true").map(|_| ConfigValue::Bool(true)),
            Some('f') => expect(chars, "false").map(|_| ConfigValue::Bool(false)),
            Some('n') => expect(chars, "null").map(|_| ConfigValue::Null),
            _ => {
                let mut number = String::new();
                while let Some(character) = chars.peek().copied() {
                    if character.is_ascii_digit() || "+-.eE".contains(character) {
                        number.push(character);
                        chars.next();
                    } else {
                        break;
                    }
                }
                number
                    .parse::<f64>()
                    .map(ConfigValue::Number)
                    .map_err(|_| "bad number".to_string())
            }
        }
    }

    fn skip_space(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while let Some(character) = chars.peek().copied() {
            if character.is_whitespace() {
                chars.next();
            } else {
                break;
            }
        }
    }

    fn expect(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, word: &str) -> Result<(), String> {
        for expected in word.chars() {
            if chars.next() != Some(expected) {
                return Err(format!("expected {word}"));
            }
        }
        Ok(())
    }

    fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<String, String> {
        if chars.next() != Some('"') {
            return Err("expected string".to_string());
        }
        let mut text = String::new();
        loop {
            match chars.next() {
                Some('"') => return Ok(text),
                Some('\\') => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(other) => text.push(other),
                    None => return Err("unterminated escape".to_string()),
                },
                Some(character) => text.push(character),
                None => return Err("unterminated string".to_string()),
            }
        }
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn the_field_shows_blank_as_typed_or_indented() {
        assert_eq!(sampling_params_text(&ConfigValue::Undefined, &stringify), "");
        assert_eq!(
            sampling_params_text(&s("{\"temperature\": 1"), &stringify),
            "{\"temperature\": 1",
            "a draft string is shown as typed"
        );
        assert_eq!(
            sampling_params_text(
                &object(vec![("temperature", ConfigValue::Number(1.0))]),
                &stringify
            ),
            "{\n  \"temperature\": 1\n}"
        );
    }

    #[test]
    fn only_an_object_is_stored_anything_else_stays_text() {
        assert_eq!(parse_sampling_params_text("  ", &parse), ConfigValue::Undefined);
        assert_eq!(parse_sampling_params_text("", &parse), ConfigValue::Undefined);
        assert_eq!(
            parse_sampling_params_text("{\"temperature\": 0.2}", &parse),
            object(vec![("temperature", ConfigValue::Number(0.2))])
        );
        assert_eq!(parse_sampling_params_text("[1, 2]", &parse), s("[1, 2]"));
        assert_eq!(parse_sampling_params_text("\"text\"", &parse), s("\"text\""));
        assert_eq!(parse_sampling_params_text("{broken", &parse), s("{broken"));
    }

    #[test]
    fn typing_is_never_reformatted() {
        // While the text still reads as the value, the text is shown.
        let text = "{\n  \"temperature\": 1\n}";
        let value = object(vec![("temperature", ConfigValue::Number(1.0))]);
        assert_eq!(sync_sampling_params_text(text, &value, &parse, &stringify), text);
        let typed = "{\"temperature\": 1}";
        assert_eq!(
            sync_sampling_params_text(typed, &value, &parse, &stringify),
            typed
        );
        // Another value: the value's own text.
        let other = object(vec![("temperature", ConfigValue::Number(2.0))]);
        assert_eq!(
            sync_sampling_params_text(typed, &other, &parse, &stringify),
            "{\n  \"temperature\": 2\n}"
        );
        // Cleared: blank.
        assert_eq!(sync_sampling_params_text(typed, &ConfigValue::Undefined, &parse, &stringify), "");
    }

    #[test]
    fn the_apis_that_take_sampling_params() {
        for api in ["openai-completions", "openai-responses", "azure-openai-responses"] {
            assert!(sampling_params_apply(Some(api)), "{api}");
        }
        assert!(!sampling_params_apply(Some("anthropic")));
        // Unset, or blank: the field shows.
        assert!(sampling_params_apply(None));
        assert!(sampling_params_apply(Some("")));
        assert_eq!(SAMPLING_PARAMS_APIS.len(), 3);
    }

    #[test]
    fn pi_accepts_an_object_and_an_object_per_thinking_level() {
        let field = SamplingParamsField::SamplingParams;
        assert!(valid_sampling_params(field, &ConfigValue::Undefined));
        assert!(valid_sampling_params(field, &object(vec![])));
        assert!(valid_sampling_params(field, &object(vec![("temperature", ConfigValue::Number(1.0))])));
        assert!(!valid_sampling_params(field, &s("{}")));
        assert!(!valid_sampling_params(field, &ConfigValue::Null));

        let field = SamplingParamsField::SamplingParamsByThinkingLevel;
        assert!(valid_sampling_params(field, &ConfigValue::Undefined));
        assert!(valid_sampling_params(
            field,
            &object(vec![
                ("low", object(vec![("temperature", ConfigValue::Number(0.2))])),
                ("high", object(vec![])),
                ("medium", ConfigValue::Undefined),
            ])
        ));
        assert!(!valid_sampling_params(
            field,
            &object(vec![("low", ConfigValue::Number(0.2))])
        ));
        // Only the thinking levels are checked: another key is pi's schema's business.
        assert!(valid_sampling_params(
            field,
            &object(vec![("turbo", ConfigValue::Number(0.2))])
        ));
    }

    #[test]
    fn a_refused_model_is_named_with_its_field() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![object(vec![
                        ("id", s("fast")),
                        ("samplingParams", s("{\"temperature\": 1")),
                    ])]),
                )]),
            )]),
        )]);
        let error = check_sampling_params(&config).unwrap_err();
        assert_eq!(error.model, "acme/fast");
        assert_eq!(error.field, SamplingParamsField::SamplingParams);
        assert_eq!(
            error.message(),
            "samplingParams of acme/fast must be a JSON object"
        );
        let by_level = SamplingParamsError::new("acme/fast", SamplingParamsField::SamplingParamsByThinkingLevel);
        assert_eq!(
            by_level.message(),
            "samplingParamsByThinkingLevel of acme/fast must be a JSON object of objects per thinking level"
        );
        assert_eq!(SamplingParamsField::SamplingParams.as_str(), "samplingParams");
        assert_eq!(SamplingParamsField::SamplingParamsByThinkingLevel.as_str(), SAMPLING_PARAMS_FIELDS[1]);
    }

    #[test]
    fn a_valid_model_and_a_blank_id_pass() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![
                        object(vec![
                            ("id", s("fast")),
                            ("samplingParams", object(vec![])),
                        ]),
                        // A blank id is dropped by the store.
                        object(vec![("id", s(" ")), ("samplingParams", s("nope"))]),
                    ]),
                )]),
            )]),
        )]);
        assert!(check_sampling_params(&config).is_ok());
        assert!(check_sampling_params(&s("nope")).is_ok());
    }
}
