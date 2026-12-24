//! Translated from pi-web `lib/model-discovery.ts`: reading a provider's model list and building the
//! URL that lists it.

use crate::lib::enabled_models_runtime::compare_model_names;
use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-discovery.ts";

/// `EFFORT_LEVELS`: the levels an upstream effort list may name (pi's own, without `off`).
pub const EFFORT_LEVELS: [&str; 6] = ["minimal", "low", "medium", "high", "xhigh", "max"];

/// `CONTEXT_WINDOW_FIELDS`. Only fields whose meaning does not vary between gateways. `max_tokens` is
/// left out: LiteLLM, for one, fills it with either the input or output limit. So is `pricing`: Vercel
/// AI Gateway quotes `input` per token, Chutes quotes `prompt` per million.
pub const CONTEXT_WINDOW_FIELDS: [&str; 7] = [
    "context_length",
    "contextLength",
    "context_window",
    "contextWindow",
    "max_model_len",
    "max_input_tokens",
    "inputTokenLimit",
];

/// `MAX_TOKENS_FIELDS`.
pub const MAX_TOKENS_FIELDS: [&str; 4] = [
    "max_output_tokens",
    "maxOutputTokens",
    "max_completion_tokens",
    "outputTokenLimit",
];

/// `REASONING_FIELDS`.
pub const REASONING_FIELDS: [&str; 4] = [
    "supports_reasoning",
    "supportsReasoning",
    "reasoning",
    "thinking",
];

/// Every spelling of the effort list; the first one that is an array wins.
pub const EFFORT_LIST_FIELDS: [&str; 3] =
    ["supported_efforts", "supportedEfforts", "reasoning_levels"];

/// `effort.supported_levels` nests it beside the gateway's default level (#1791).
pub const EFFORT_OBJECT_LIST_FIELDS: [&str; 2] = ["supported_levels", "supportedLevels"];

/// `INPUT_MODALITIES`: pi's models.json accepts `text` and `image`; a gateway may advertise more.
pub const INPUT_MODALITIES: [&str; 2] = ["text", "image"];

/// `DiscoveredModel`: one model an upstream list published, as models.json fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoveredModel {
    pub id: String,
    pub name: Option<String>,
    /// Capabilities the upstream list publishes, as models.json fields (#856).
    pub reasoning: bool,
    /// `thinkingLevelMap`: a level pi's map marks unsupported is `None` (JSON `null`).
    pub thinking_level_map: Vec<(String, Option<String>)>,
    pub input: Option<Vec<String>>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
}

fn is_object(value: &ConfigValue) -> bool {
    value.as_object().is_some()
}

fn get<'a>(value: &'a ConfigValue, key: &str) -> Option<&'a ConfigValue> {
    value.get(key)
}

/// `cleanString()`.
fn clean_string(value: Option<&ConfigValue>) -> Option<String> {
    match value {
        Some(ConfigValue::String(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
        _ => None,
    }
}

/// A positive integer, from a number or from text of digits only.
fn positive_integer(value: &ConfigValue) -> Option<f64> {
    let parsed = match value {
        ConfigValue::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() || !trimmed.chars().all(|character| character.is_ascii_digit()) {
                return None;
            }
            trimmed.parse::<f64>().ok()?
        }
        ConfigValue::Number(number) => *number,
        _ => return None,
    };
    // `Number.isSafeInteger(number) && number > 0`.
    if parsed.fract() == 0.0 && parsed > 0.0 && parsed <= 9_007_199_254_740_991.0 {
        Some(parsed)
    } else {
        None
    }
}

/// `firstPositiveInteger()`: the first field that holds a positive whole number.
fn first_positive_integer(value: &ConfigValue, fields: &[&str]) -> Option<f64> {
    fields
        .iter()
        .find_map(|field| get(value, field).and_then(positive_integer))
}

/// The first candidate that is an array.
fn first_array(candidates: &[Option<&ConfigValue>]) -> Option<Vec<ConfigValue>> {
    candidates.iter().find_map(|candidate| match candidate {
        Some(ConfigValue::Array(items)) => Some(items.clone()),
        _ => None,
    })
}

/// `inputListFromValue()`: `modalities.input` (models.dev and pi's own metadata),
/// `input_modalities` (bare, or under OpenRouter's `architecture`) or a bare `input` array names what
/// the model takes.
fn input_list_from_value(value: &ConfigValue) -> Option<Vec<ConfigValue>> {
    let modalities = get(value, "modalities");
    let architecture = get(value, "architecture");
    first_array(&[
        modalities
            .filter(|modalities| is_object(modalities))
            .and_then(|modalities| get(modalities, "input")),
        get(value, "input_modalities"),
        architecture
            .filter(|architecture| is_object(architecture))
            .and_then(|architecture| get(architecture, "input_modalities")),
        get(value, "input"),
    ])
}

/// `inputFromValue()`: only the modalities pi knows survive; a list naming none of them says nothing,
/// and `["image"]` is kept as advertised — guessing `text` back in would override what the gateway said.
fn input_from_value(value: &ConfigValue) -> Option<Vec<String>> {
    let list = input_list_from_value(value)?;
    let mut input: Vec<String> = Vec::new();
    for entry in list {
        let ConfigValue::String(text) = entry else {
            continue;
        };
        // `entry.trim().toLocaleLowerCase()`.
        //
        // TODO(untranslated): `String.prototype.toLocaleLowerCase()` maps by the runtime's default
        // locale (Turkish `I` → `ı`, Lithuanian dots); `to_lowercase()` maps by Unicode's default
        // case folding. The modalities it compares are the ASCII `text` / `image`, which no locale
        // maps into them from anything else, so both read the same list.
        let entry = text.trim().to_lowercase();
        if INPUT_MODALITIES.contains(&entry.as_str()) && !input.contains(&entry) {
            input.push(entry);
        }
    }
    if input.is_empty() {
        None
    } else {
        Some(input)
    }
}

/// An advertised effort list names pi's own levels, which pi sends as the effort when
/// `thinkingLevelMap` has no entry. Every level it leaves out is marked unsupported (null), and
/// `xhigh` / `max` need an entry to be offered at all. `off` stays unmapped even when the list names
/// `none`: the list names an effort string, not whether pi should treat that string as disabled
/// thinking. A list naming none of pi's levels maps nothing.
fn thinking_level_map_from_efforts(value: &ConfigValue) -> Option<Vec<(String, Option<String>)>> {
    let effort = get(value, "effort");
    let mut candidates: Vec<Option<&ConfigValue>> = EFFORT_LIST_FIELDS
        .iter()
        .map(|field| get(value, field))
        .collect();
    if let Some(effort) = effort.filter(|effort| is_object(effort)) {
        for field in EFFORT_OBJECT_LIST_FIELDS {
            candidates.push(get(effort, field));
        }
    }
    let list = first_array(&candidates)?;
    let advertised: Vec<String> = list
        .into_iter()
        .filter_map(|entry| match entry {
            ConfigValue::String(text) => Some(text),
            _ => None,
        })
        .collect();
    if !EFFORT_LEVELS
        .iter()
        .any(|level| advertised.iter().any(|entry| entry == level))
    {
        return None;
    }
    let mut map = Vec::new();
    for level in EFFORT_LEVELS {
        if !advertised.iter().any(|entry| entry == level) {
            map.push((level.to_string(), None));
        } else if level == "xhigh" || level == "max" {
            map.push((level.to_string(), Some(level.to_string())));
        }
    }
    Some(map)
}

/// `capabilitiesFromValue()`.
fn capabilities_from_value(value: &ConfigValue) -> DiscoveredModel {
    let reasoning = REASONING_FIELDS
        .iter()
        .any(|field| matches!(get(value, field), Some(ConfigValue::Bool(true))));
    let thinking_level_map = if reasoning {
        thinking_level_map_from_efforts(value)
    } else {
        None
    };
    DiscoveredModel {
        id: String::new(),
        name: None,
        reasoning,
        thinking_level_map: thinking_level_map.unwrap_or_default(),
        input: input_from_value(value),
        context_window: first_positive_integer(value, &CONTEXT_WINDOW_FIELDS),
        max_tokens: first_positive_integer(value, &MAX_TOKENS_FIELDS),
    }
}

/// `modelFromValue()`: one entry of the list, or `None` for an entry naming no model.
fn model_from_value(value: &ConfigValue) -> Option<DiscoveredModel> {
    if let ConfigValue::String(text) = value {
        let id = text.trim();
        return if id.is_empty() {
            None
        } else {
            Some(DiscoveredModel {
                id: id.to_string(),
                ..DiscoveredModel::default()
            })
        };
    }
    if !is_object(value) {
        return None;
    }
    let raw_id = clean_string(get(value, "id"))
        .or_else(|| clean_string(get(value, "model")))
        .or_else(|| clean_string(get(value, "name")))?;
    let id = match raw_id.strip_prefix("models/") {
        Some(rest) => rest.to_string(),
        None => raw_id,
    };
    if id.is_empty() {
        return None;
    }
    let id_or_model =
        clean_string(get(value, "id")).is_some() || clean_string(get(value, "model")).is_some();
    let name = clean_string(get(value, "display_name"))
        .or_else(|| clean_string(get(value, "displayName")))
        .or_else(|| {
            if id_or_model {
                clean_string(get(value, "name"))
            } else {
                None
            }
        })
        .filter(|name| *name != id);
    let mut model = capabilities_from_value(value);
    model.id = id;
    model.name = name;
    Some(model)
}

/// `listFromResponse()`: the array of models, from the shapes gateways answer with.
fn list_from_response(value: &ConfigValue) -> Vec<ConfigValue> {
    if let ConfigValue::Array(items) = value {
        return items.clone();
    }
    if !is_object(value) {
        return Vec::new();
    }
    for key in ["data", "models", "results", "items"] {
        match get(value, key) {
            Some(ConfigValue::Array(items)) => return items.clone(),
            Some(record) if is_object(record) => {
                return record
                    .entries()
                    .into_iter()
                    .map(|(_, value)| value)
                    .collect()
            }
            _ => continue,
        }
    }
    Vec::new()
}

/// `parseDiscoveredModels()`: the list's models, one per id, ordered by name.
pub fn parse_discovered_models(value: &ConfigValue) -> Vec<DiscoveredModel> {
    let mut seen: Vec<String> = Vec::new();
    let mut models = Vec::new();
    for item in list_from_response(value) {
        let Some(model) = model_from_value(&item) else {
            continue;
        };
        if seen.contains(&model.id) {
            continue;
        }
        seen.push(model.id.clone());
        models.push(model);
    }
    // `localeCompare(b, undefined, { numeric: true, sensitivity: "base" })`.
    models.sort_by(|a, b| {
        let left = a.name.clone().unwrap_or_else(|| a.id.clone());
        let right = b.name.clone().unwrap_or_else(|| b.id.clone());
        compare_model_names(&left, &right)
    });
    models
}

/// A URL split the way `new URL()` splits it: the base the path is resolved against, the path, and the
/// query in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelsListUrl {
    /// `scheme://authority`, e.g. `https://api.anthropic.com`.
    pub base: String,
    pub path: String,
    pub query: Vec<(String, String)>,
}

impl ModelsListUrl {
    /// `url.toString()`.
    pub fn to_string(&self) -> String {
        let mut text = format!("{}{}", self.base, self.path);
        if !self.query.is_empty() {
            let query: Vec<String> = self
                .query
                .iter()
                .map(|(key, value)| {
                    if value.is_empty() {
                        key.clone()
                    } else {
                        format!("{key}={value}")
                    }
                })
                .collect();
            text.push('?');
            text.push_str(&query.join("&"));
        }
        text
    }

    /// `url.searchParams.has(key)`.
    pub fn has(&self, key: &str) -> bool {
        self.query.iter().any(|(name, _)| name == key)
    }

    /// `url.searchParams.set(key, value)`: replaces a key in place, else appends.
    pub fn set(&mut self, key: &str, value: &str) {
        match self.query.iter_mut().find(|(name, _)| name == key) {
            Some(slot) => slot.1 = value.to_string(),
            None => self.query.push((key.to_string(), value.to_string())),
        }
    }
}

/// `new URL(text)`: the scheme, authority, path and query of an absolute URL.
pub fn parse_url(text: &str) -> Option<ModelsListUrl> {
    let text = text.trim();
    let scheme_end = text.find("://")?;
    let scheme = &text[..scheme_end];
    if scheme.is_empty() || !scheme.chars().next()?.is_ascii_alphabetic() {
        return None;
    }
    let rest = &text[scheme_end + 3..];
    let (authority, rest) = match rest.find(['/', '?', '#']) {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    if authority.is_empty() {
        return None;
    }
    let rest = match rest.find('#') {
        Some(index) => &rest[..index],
        None => rest,
    };
    let (path, query) = match rest.find('?') {
        Some(index) => (&rest[..index], &rest[index + 1..]),
        None => (rest, ""),
    };
    let path = if path.is_empty() {
        "/".to_string()
    } else {
        path.to_string()
    };
    let query = query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.find('=') {
            Some(index) => (pair[..index].to_string(), pair[index + 1..].to_string()),
            None => (pair.to_string(), String::new()),
        })
        .collect();
    Some(ModelsListUrl {
        base: format!("{scheme}://{authority}"),
        path,
        query,
    })
}

/// `path.endsWith(suffix)` ignoring ASCII case.
fn ends_with_ignoring_case(text: &str, suffix: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.ends_with(&suffix.to_ascii_lowercase())
}

/// `/\/v\d+(?:beta)?$/i`: `v`, digits, then optionally `beta`, to the end of the part.
fn matches_anthropic_version(part: &[char]) -> bool {
    let mut index = 0;
    match part.first() {
        Some('v') | Some('V') => index += 1,
        _ => return false,
    }
    let start = index;
    while index < part.len() && part[index].is_ascii_digit() {
        index += 1;
    }
    if index == start {
        return false;
    }
    if index + 4 <= part.len()
        && part[index..index + 4]
            .iter()
            .collect::<String>()
            .eq_ignore_ascii_case("beta")
    {
        index += 4;
    }
    index == part.len()
}

/// `/\/v\d+(?:beta)?$/i`, anchored at the end.
fn ends_with_version(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();
    (0..characters.len()).any(|start| {
        characters[start] == '/' && matches_anthropic_version(&characters[start + 1..])
    })
}

/// `/\/v\d+(?:(?:alpha|beta)\d*)?$/i`: `v`, digits, then optionally `alpha` or `beta` and digits.
fn matches_google_version(part: &[char]) -> bool {
    let mut index = 0;
    match part.first() {
        Some('v') | Some('V') => index += 1,
        _ => return false,
    }
    let start = index;
    while index < part.len() && part[index].is_ascii_digit() {
        index += 1;
    }
    if index == start {
        return false;
    }
    for suffix in ["alpha", "beta"] {
        let length = suffix.len();
        if index + length <= part.len()
            && part[index..index + length]
                .iter()
                .collect::<String>()
                .eq_ignore_ascii_case(suffix)
        {
            index += length;
            while index < part.len() && part[index].is_ascii_digit() {
                index += 1;
            }
            break;
        }
    }
    index == part.len()
}

/// `GOOGLE_API_VERSION_SEGMENT`, anchored at the end: a Google base URL's own API version (`/v1`,
/// `/v1beta`, `/v1alpha`, `/v1beta1`). pi sends Google requests under the base URL as given
/// (apiVersion ""), so the model list is there too. Anthropic's SDK adds `/v1` to its base URL itself.
fn ends_with_google_version(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();
    (0..characters.len())
        .any(|start| characters[start] == '/' && matches_google_version(&characters[start + 1..]))
}

/// `text.replace(/\/+/g, "/")`.
fn collapse_slashes(text: &str) -> String {
    let mut result = String::new();
    let mut previous_slash = false;
    for character in text.chars() {
        if character == '/' {
            if previous_slash {
                continue;
            }
            previous_slash = true;
        } else {
            previous_slash = false;
        }
        result.push(character);
    }
    result
}

/// `buildModelsListUrl()`: the URL that lists a provider's models, with the API's own version path and
/// page size.
pub fn build_models_list_url(base_url: &str, api: &str) -> Option<ModelsListUrl> {
    let mut url = parse_url(base_url)?;
    let trimmed_path = url.path.trim_end_matches('/').to_string();
    if !ends_with_ignoring_case(&trimmed_path, "/models") {
        let mut path = trimmed_path;
        if api == "anthropic-messages" && !ends_with_version(&path) {
            path.push_str("/v1");
        }
        if api == "google-generative-ai" && !ends_with_google_version(&path) {
            path.push_str("/v1beta");
        }
        url.path = collapse_slashes(&format!("{path}/models"));
    }
    if api == "anthropic-messages" && !url.has("limit") {
        url.set("limit", "1000");
    }
    if api == "google-generative-ai" && !url.has("pageSize") {
        url.set("pageSize", "1000");
    }
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn array(items: Vec<ConfigValue>) -> ConfigValue {
        ConfigValue::Array(items)
    }

    #[test]
    fn a_list_of_names_and_objects_is_read_into_models() {
        let response = array(vec![
            s("gpt-6.2"),
            object(vec![
                ("id", s("claude-opus-5-5")),
                ("display_name", s("Claude Opus 5.5")),
            ]),
            object(vec![("id", s("gpt-6.2"))]),
            object(vec![("name", s("only-a-name"))]),
            object(vec![("description", s("no id here"))]),
        ]);
        let models = parse_discovered_models(&response);
        let ids: Vec<&str> = models.iter().map(|model| model.id.as_str()).collect();
        assert_eq!(ids, vec!["claude-opus-5-5", "gpt-6.2", "only-a-name"]);
        assert_eq!(models[0].name.as_deref(), Some("Claude Opus 5.5"));
        assert_eq!(models[1].name, None, "a name equal to the id is dropped");
        assert_eq!(models[2].name, None, "the id came from `name`");
    }

    #[test]
    fn a_models_prefix_is_dropped_from_the_id() {
        let models = parse_discovered_models(&array(vec![object(vec![(
            "id",
            s("models/gemini-4-argon"),
        )])]));
        assert_eq!(models[0].id, "gemini-4-argon");
    }

    #[test]
    fn a_response_in_one_of_the_wrapped_shapes_is_read() {
        let wrapped = |key: &str, value: ConfigValue| object(vec![(key, value)]);
        for response in [
            wrapped("data", array(vec![object(vec![("id", s("a"))])])),
            wrapped("models", array(vec![object(vec![("id", s("a"))])])),
            wrapped("results", array(vec![object(vec![("id", s("a"))])])),
            wrapped("items", array(vec![object(vec![("id", s("a"))])])),
            // A record of models, keyed by name.
            wrapped(
                "models",
                object(vec![("ignored", object(vec![("id", s("a"))]))]),
            ),
        ] {
            let models = parse_discovered_models(&response);
            assert_eq!(models.len(), 1, "{response:?}");
            assert_eq!(models[0].id, "a");
        }
        assert!(parse_discovered_models(&s("nope")).is_empty());
        assert!(parse_discovered_models(&object(vec![])).is_empty());
    }

    #[test]
    fn the_models_are_ordered_by_name_ignoring_case_and_by_number() {
        let models = parse_discovered_models(&array(vec![
            object(vec![("id", s("m-10")), ("display_name", s("Model 10"))]),
            object(vec![("id", s("m-2")), ("display_name", s("model 2"))]),
            object(vec![("id", s("a-model")), ("display_name", s("Alpha"))]),
        ]));
        let names: Vec<&str> = models
            .iter()
            .map(|model| model.name.as_deref().unwrap_or(&model.id))
            .collect();
        assert_eq!(names, vec!["Alpha", "model 2", "Model 10"]);
    }

    #[test]
    fn the_capabilities_are_read_from_the_fields_pi_knows() {
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("acme-fast")),
            ("supports_reasoning", ConfigValue::Bool(true)),
            ("context_length", s("200000")),
            ("max_output_tokens", n(64_000.0)),
            (
                "input_modalities",
                array(vec![s("text"), s("IMAGE"), s("audio")]),
            ),
        ])]));
        let model = &models[0];
        assert!(model.reasoning);
        assert_eq!(model.context_window, Some(200_000.0));
        assert_eq!(model.max_tokens, Some(64_000.0));
        assert_eq!(
            model.input,
            Some(vec!["text".to_string(), "image".to_string()]),
            "only the modalities pi knows survive"
        );
        // `["image"]` alone is kept as advertised.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("vision-only")),
            ("input", array(vec![s("image")])),
        ])]));
        assert_eq!(models[0].input, Some(vec!["image".to_string()]));
        // A list naming none of them says nothing.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("audio-only")),
            ("input", array(vec![s("audio")])),
        ])]));
        assert_eq!(models[0].input, None);
    }

    #[test]
    fn a_nested_modality_list_is_found() {
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("a")),
            (
                "architecture",
                object(vec![("input_modalities", array(vec![s("text")]))]),
            ),
        ])]));
        assert_eq!(models[0].input, Some(vec!["text".to_string()]));
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("b")),
            (
                "modalities",
                object(vec![("input", array(vec![s("image")]))]),
            ),
        ])]));
        assert_eq!(models[0].input, Some(vec!["image".to_string()]));
    }

    #[test]
    fn only_a_positive_whole_number_counts() {
        for (value, expected) in [
            (s("200000"), Some(200_000.0)),
            (s(" 200000 "), Some(200_000.0)),
            (s("2e5"), None),
            (s(""), None),
            (n(200_000.0), Some(200_000.0)),
            (n(0.0), None),
            (n(1.5), None),
            (ConfigValue::Bool(true), None),
        ] {
            let models = parse_discovered_models(&array(vec![object(vec![
                ("id", s("a")),
                ("context_window", value.clone()),
            ])]));
            assert_eq!(models[0].context_window, expected, "{value:?}");
        }
        // The first field that holds one wins, in the source's field order.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("a")),
            ("context_window", s("not a number")),
            ("contextWindow", n(128_000.0)),
        ])]));
        assert_eq!(models[0].context_window, Some(128_000.0));
    }

    #[test]
    fn an_advertised_effort_list_maps_the_levels_it_leaves_out() {
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("a")),
            ("reasoning", ConfigValue::Bool(true)),
            (
                "supported_efforts",
                array(vec![s("low"), s("medium"), s("high")]),
            ),
        ])]));
        assert_eq!(
            models[0].thinking_level_map,
            vec![
                ("minimal".to_string(), None),
                ("xhigh".to_string(), None),
                ("max".to_string(), None),
            ],
            "an unsupported level is null, and xhigh/max need an entry"
        );
        // A list with `xhigh` and `max` names them.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("b")),
            ("supports_reasoning", ConfigValue::Bool(true)),
            (
                "supported_efforts",
                array(vec![
                    s("minimal"),
                    s("low"),
                    s("medium"),
                    s("high"),
                    s("xhigh"),
                    s("max"),
                ]),
            ),
        ])]));
        assert_eq!(
            models[0].thinking_level_map,
            vec![
                ("xhigh".to_string(), Some("xhigh".to_string())),
                ("max".to_string(), Some("max".to_string())),
            ]
        );
        // `off` stays unmapped even when the list names `none`.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("c")),
            ("reasoning", ConfigValue::Bool(true)),
            ("supported_efforts", array(vec![s("none"), s("low")])),
        ])]));
        assert_eq!(
            models[0].thinking_level_map,
            vec![
                ("minimal".to_string(), None),
                ("medium".to_string(), None),
                ("high".to_string(), None),
                ("xhigh".to_string(), None),
                ("max".to_string(), None),
            ]
        );
    }

    #[test]
    fn a_nested_effort_list_and_a_list_of_nothing_are_handled() {
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("a")),
            ("thinking", ConfigValue::Bool(true)),
            (
                "effort",
                object(vec![("supported_levels", array(vec![s("high")]))]),
            ),
        ])]));
        assert_eq!(
            models[0].thinking_level_map[0],
            ("minimal".to_string(), None)
        );
        assert_eq!(models[0].thinking_level_map.len(), 5);
        // No level of pi's: nothing is mapped.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("b")),
            ("reasoning", ConfigValue::Bool(true)),
            ("supported_efforts", array(vec![s("none"), s("turbo")])),
        ])]));
        assert!(models[0].thinking_level_map.is_empty());
        // Without reasoning the map is not read at all.
        let models = parse_discovered_models(&array(vec![object(vec![
            ("id", s("c")),
            ("supported_efforts", array(vec![s("high")])),
        ])]));
        assert!(models[0].thinking_level_map.is_empty());
    }

    #[test]
    fn a_model_list_url_carries_the_apis_version_and_page_size() {
        let url = build_models_list_url("https://api.anthropic.com", "anthropic-messages").unwrap();
        assert_eq!(
            url.to_string(),
            "https://api.anthropic.com/v1/models?limit=1000"
        );
        let url = build_models_list_url(
            "https://generativelanguage.googleapis.com",
            "google-generative-ai",
        )
        .unwrap();
        assert_eq!(
            url.to_string(),
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1000"
        );
        // An OpenAI-compatible gateway gets neither.
        let url =
            build_models_list_url("https://gateway.invalid/v1", "openai-completions").unwrap();
        assert_eq!(url.to_string(), "https://gateway.invalid/v1/models");
        let url = build_models_list_url("https://gateway.invalid", "openai-completions").unwrap();
        assert_eq!(url.to_string(), "https://gateway.invalid/models");
    }

    #[test]
    fn a_base_url_that_already_names_its_version_or_models_is_kept() {
        let url =
            build_models_list_url("https://api.anthropic.com/v1/", "anthropic-messages").unwrap();
        assert_eq!(url.path, "/v1/models");
        let url = build_models_list_url("https://api.anthropic.com/v1beta", "anthropic-messages")
            .unwrap();
        assert_eq!(url.path, "/v1beta/models");
        let url = build_models_list_url(
            "https://generativelanguage.googleapis.com/v1beta",
            "google-generative-ai",
        )
        .unwrap();
        assert_eq!(url.path, "/v1beta/models");
        let url = build_models_list_url("https://gateway.invalid/v1alpha1", "google-generative-ai")
            .unwrap();
        assert_eq!(url.path, "/v1alpha1/models");
        // Already a model list: only the page size is added.
        let url =
            build_models_list_url("https://api.anthropic.com/v1/models/", "anthropic-messages")
                .unwrap();
        assert_eq!(
            url.to_string(),
            "https://api.anthropic.com/v1/models/?limit=1000"
        );
        // A page size the base URL already sets is kept.
        let url = build_models_list_url(
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=50",
            "google-generative-ai",
        )
        .unwrap();
        assert_eq!(
            url.to_string(),
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=50"
        );
    }

    #[test]
    fn a_base_url_that_is_not_a_url_has_no_model_list() {
        assert_eq!(
            build_models_list_url("not a url", "openai-completions"),
            None
        );
        assert_eq!(
            build_models_list_url("https://", "openai-completions"),
            None
        );
        assert_eq!(
            parse_url("https://acme.invalid"),
            Some(ModelsListUrl {
                base: "https://acme.invalid".to_string(),
                path: "/".to_string(),
                query: Vec::new(),
            })
        );
    }
}

#[cfg(test)]
mod model_discovery_depth_tests {
    //! `inputFromValue()`, `thinkingLevelMapFromEfforts()`, `firstPositiveInteger()`,
    //! `modelFromValue()` and `buildModelsListUrl()` from the source's bodies.
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn array(items: Vec<ConfigValue>) -> ConfigValue {
        ConfigValue::Array(items)
    }

    fn capabilities(value: ConfigValue) -> DiscoveredModel {
        capabilities_from_value(&value)
    }

    #[test]
    fn only_the_modalities_pi_knows_survive_in_order() {
        // `Array.from(new Set(...))`: first occurrence wins, trimmed and lowercased.
        let model = capabilities(object(vec![(
            "modalities",
            object(vec![(
                "input",
                array(vec![s(" TEXT "), s("audio"), s("Image"), s("image")]),
            )]),
        )]));
        assert_eq!(
            model.input,
            Some(vec!["text".to_string(), "image".to_string()])
        );
        // `["image"]` is kept as advertised: guessing `text` back in would override the gateway.
        let model = capabilities(object(vec![("input", array(vec![s("image")]))]));
        assert_eq!(model.input, Some(vec!["image".to_string()]));
        // A list naming none of them says nothing.
        let model = capabilities(object(vec![("input", array(vec![s("audio"), n(1.0)]))]));
        assert_eq!(model.input, None);
        // The other shapes: bare `input_modalities`, OpenRouter's `architecture`, a bare `input`.
        let model = capabilities(object(vec![("input_modalities", array(vec![s("text")]))]));
        assert_eq!(model.input, Some(vec!["text".to_string()]));
        let model = capabilities(object(vec![(
            "architecture",
            object(vec![("input_modalities", array(vec![s("text")]))]),
        )]));
        assert_eq!(model.input, Some(vec!["text".to_string()]));
        // The first candidate that is an array wins, even when it is the wrong shape.
        let model = capabilities(object(vec![
            ("modalities", object(vec![("input", s("text"))])),
            ("input", array(vec![s("text")])),
        ]));
        assert_eq!(model.input, Some(vec!["text".to_string()]));
    }

    #[test]
    fn an_effort_list_maps_pis_levels() {
        let model = capabilities(object(vec![
            ("supports_reasoning", ConfigValue::Bool(true)),
            (
                "supported_efforts",
                array(vec![s("low"), s("high"), s("xhigh"), s("max"), s("none")]),
            ),
        ]));
        // `xhigh` / `max` are offered only when the list names them; every other level the list
        // leaves out is marked unsupported (`null`); `off` stays unmapped.
        assert_eq!(
            model.thinking_level_map,
            vec![
                ("minimal".to_string(), None),
                ("medium".to_string(), None),
                ("xhigh".to_string(), Some("xhigh".to_string())),
                ("max".to_string(), Some("max".to_string())),
            ]
        );
        // `effort.supported_levels` nests the list beside the gateway's default level.
        let model = capabilities(object(vec![
            ("reasoning", ConfigValue::Bool(true)),
            (
                "effort",
                object(vec![("supported_levels", array(vec![s("minimal")]))]),
            ),
        ]));
        assert_eq!(
            model.thinking_level_map,
            vec![
                ("low".to_string(), None),
                ("medium".to_string(), None),
                ("high".to_string(), None),
                ("xhigh".to_string(), None),
                ("max".to_string(), None),
            ]
        );
        // No reasoning: the list is not read at all.
        let model = capabilities(object(vec![("supported_efforts", array(vec![s("low")]))]));
        assert!(model.thinking_level_map.is_empty());
        assert!(!model.reasoning);
        // A list naming none of pi's levels maps nothing.
        let model = capabilities(object(vec![
            ("supports_reasoning", ConfigValue::Bool(true)),
            ("supported_efforts", array(vec![s("turbo")])),
        ]));
        assert!(model.thinking_level_map.is_empty());
        assert!(model.reasoning);
    }

    #[test]
    fn the_window_and_the_output_limit_are_the_first_positive_whole_number() {
        let model = capabilities(object(vec![
            ("context_length", s("128000")),
            ("contextWindow", n(200_000.0)),
            ("max_output_tokens", n(8_192.0)),
        ]));
        assert_eq!(model.context_window, Some(128_000.0));
        assert_eq!(model.max_tokens, Some(8_192.0));
        // Text of digits only; `abc` falls through to the next field.
        let model = capabilities(object(vec![
            ("context_length", s("abc")),
            ("context_window", s("  4096 ")),
        ]));
        assert_eq!(model.context_window, Some(4_096.0));
        // Zero and a number JSON cannot keep exactly are no answer.
        let model = capabilities(object(vec![
            ("context_length", n(0.0)),
            ("context_window", n(9_007_199_254_740_993.0)),
            ("max_model_len", n(1.5)),
        ]));
        assert_eq!(model.context_window, None);
        assert_eq!(model.max_tokens, None);
    }

    #[test]
    fn an_entry_names_its_model_or_it_is_skipped() {
        // A bare string is an id; a blank one is no model.
        assert!(model_from_value(&s("   ")).is_none());
        assert_eq!(model_from_value(&s(" gpt-6 ")).unwrap().id, "gpt-6");
        // `id`, else `model`, else `name`; a `models/` prefix goes.
        assert_eq!(
            model_from_value(&object(vec![("model", s("models/gemini"))]))
                .unwrap()
                .id,
            "gemini"
        );
        assert_eq!(
            model_from_value(&object(vec![("name", s("only-a-name"))]))
                .unwrap()
                .id,
            "only-a-name"
        );
        // A name that repeats the id is dropped; `displayName` wins over `name`.
        let model = model_from_value(&object(vec![("id", s("x")), ("name", s("x"))])).unwrap();
        assert_eq!(model.name, None);
        let model = model_from_value(&object(vec![
            ("id", s("x")),
            ("displayName", s("X Model")),
            ("name", s("other")),
        ]))
        .unwrap();
        assert_eq!(model.name.as_deref(), Some("X Model"));
        // An object with no id at all is skipped.
        assert!(model_from_value(&object(vec![("description", s("nothing"))])).is_none());
    }

    #[test]
    fn the_list_url_carries_the_apis_version_and_page_size() {
        let url = build_models_list_url("https://api.anthropic.com", "anthropic-messages").unwrap();
        assert_eq!(
            url.to_string(),
            "https://api.anthropic.com/v1/models?limit=1000"
        );
        // A base URL that already names its version keeps it.
        let url = build_models_list_url("https://api.anthropic.com/v1beta", "anthropic-messages")
            .unwrap();
        assert_eq!(
            url.to_string(),
            "https://api.anthropic.com/v1beta/models?limit=1000"
        );
        // A base URL that already lists models is not given another path.
        let url =
            build_models_list_url("https://api.anthropic.com/v2/models", "anthropic-messages")
                .unwrap();
        assert_eq!(
            url.to_string(),
            "https://api.anthropic.com/v2/models?limit=1000"
        );
        let url = build_models_list_url(
            "https://generativelanguage.googleapis.com",
            "google-generative-ai",
        )
        .unwrap();
        assert_eq!(
            url.to_string(),
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1000"
        );
        let url = build_models_list_url("https://x/v1alpha", "google-generative-ai").unwrap();
        assert_eq!(url.to_string(), "https://x/v1alpha/models?pageSize=1000");
        // Another API gets no version and no page size.
        let url = build_models_list_url("https://api.openai.com/v1", "openai-completions").unwrap();
        assert_eq!(url.to_string(), "https://api.openai.com/v1/models");
        // A page size already in the query is left alone, in place.
        let url = build_models_list_url("https://x/v1?limit=5&api-version=1", "anthropic-messages")
            .unwrap();
        assert_eq!(url.to_string(), "https://x/v1/models?limit=5&api-version=1");
        // Trailing slashes collapse.
        let url = build_models_list_url("https://x//", "openai-completions").unwrap();
        assert_eq!(url.to_string(), "https://x/models");
        // What is not a URL has no list URL.
        assert!(build_models_list_url("api.anthropic.com", "anthropic-messages").is_none());
    }
}
