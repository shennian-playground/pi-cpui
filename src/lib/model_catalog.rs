//! Translated from pi-web `lib/model-catalog.ts`: models.dev's catalog, flattened, and the preset and
//! price the Models panel recommends for a model the user is adding.

use crate::lib::enabled_models_runtime::compare_model_names;
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::model_discovery::parse_url;

pub const MODULE: &str = "lib/model-catalog.ts";

/// `CONSENSUS_MIN_SHARE`.
pub const CONSENSUS_MIN_SHARE: f64 = 0.6;

/// `CONSENSUS_MIN_SUPPORT`.
pub const CONSENSUS_MIN_SUPPORT: usize = 5;

/// `KNOWN_PROVIDER_HOSTS`: the hosts a provider's own API lives on.
pub const KNOWN_PROVIDER_HOSTS: [(&str, &[&str]); 4] = [
    ("anthropic", &["api.anthropic.com"]),
    ("google", &["generativelanguage.googleapis.com"]),
    ("openai", &["api.openai.com"]),
    ("openrouter", &["openrouter.ai"]),
];

/// `SUPPORTED_INPUT_MODALITIES`: pi's models.json accepts `text` and `image`.
pub const SUPPORTED_INPUT_MODALITIES: [&str; 2] = ["text", "image"];

/// `ModelCatalogCost`: a price per million tokens, as models.dev writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelCatalogCost {
    pub input: Option<f64>,
    pub output: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

/// `CompleteModelCatalogCost`: every part of a cost group, zeros filled in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompleteModelCatalogCost {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

/// `ModelCatalogEntry`: one model of one provider.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelCatalogEntry {
    /// `providerId/id`.
    pub key: String,
    pub provider_id: String,
    pub provider_name: String,
    pub provider_base_url: Option<String>,
    pub id: String,
    pub name: String,
    pub reasoning: Option<bool>,
    pub input: Option<Vec<String>>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: ModelCatalogCost,
}

/// `ModelCatalogPreset`: what the panel fills in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelCatalogPreset {
    pub name: Option<String>,
    pub reasoning: Option<bool>,
    pub input: Option<Vec<String>>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: Option<CompleteModelCatalogCost>,
}

/// `ModelCatalogMatchMethod`: how the metadata was matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelCatalogMatchMethod {
    Provider,
    BaseUrl,
    Consensus,
    None,
}

impl ModelCatalogMatchMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::BaseUrl => "base-url",
            Self::Consensus => "consensus",
            Self::None => "none",
        }
    }
}

/// The reasons a price recommendation is not reliable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelCatalogPriceRefusal {
    NoExactMatch,
    NoValidPrice,
    InsufficientSupport,
    Conflict,
}

impl ModelCatalogPriceRefusal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoExactMatch => "no-exact-match",
            Self::NoValidPrice => "no-valid-price",
            Self::InsufficientSupport => "insufficient-support",
            Self::Conflict => "conflict",
        }
    }
}

/// `ModelCatalogPriceRecommendation`.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelCatalogPriceRecommendation {
    Reliable {
        method: ModelCatalogMatchMethod,
        cost: CompleteModelCatalogCost,
        provider_id: Option<String>,
        provider_name: Option<String>,
        support: usize,
        total: usize,
    },
    Unreliable {
        reason: ModelCatalogPriceRefusal,
        support: usize,
        total: usize,
    },
}

/// `ModelCatalogRecommendation`.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelCatalogRecommendation {
    pub exact_matches: usize,
    pub metadata_method: ModelCatalogMatchMethod,
    pub matched_provider_id: Option<String>,
    pub matched_provider_name: Option<String>,
    pub preset: ModelCatalogPreset,
    pub price: ModelCatalogPriceRecommendation,
}

/// `cleanString()`.
fn clean_string(value: Option<&ConfigValue>) -> Option<String> {
    match value {
        Some(ConfigValue::String(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
        _ => None,
    }
}

/// `optionalNonNegativeNumber()`.
fn optional_non_negative_number(value: Option<&ConfigValue>) -> Option<f64> {
    match value {
        Some(ConfigValue::Number(number)) if number.is_finite() && *number >= 0.0 => Some(*number),
        _ => None,
    }
}

/// `optionalPositiveNumber()`.
fn optional_positive_number(value: Option<&ConfigValue>) -> Option<f64> {
    match value {
        Some(ConfigValue::Number(number)) if number.is_finite() && *number > 0.0 => Some(*number),
        _ => None,
    }
}

/// `readCost()`.
fn read_cost(value: Option<&ConfigValue>) -> ModelCatalogCost {
    let Some(value) = value.filter(|value| value.as_object().is_some()) else {
        return ModelCatalogCost::default();
    };
    ModelCatalogCost {
        input: optional_non_negative_number(value.get("input")),
        output: optional_non_negative_number(value.get("output")),
        cache_read: optional_non_negative_number(value.get("cache_read")),
        cache_write: optional_non_negative_number(value.get("cache_write")),
    }
}

/// `readInputModalities()`: `modalities.input`, in the order it is listed, keeping the modalities pi
/// knows.
fn read_input_modalities(value: Option<&ConfigValue>) -> Option<Vec<String>> {
    let Some(value) = value.filter(|value| value.as_object().is_some()) else {
        return None;
    };
    let Some(ConfigValue::Array(list)) = value.get("input") else {
        return None;
    };
    let mut input: Vec<String> = Vec::new();
    for entry in list {
        let ConfigValue::String(text) = entry else {
            continue;
        };
        let entry = text.trim().to_lowercase();
        if SUPPORTED_INPUT_MODALITIES.contains(&entry.as_str()) && !input.contains(&entry) {
            input.push(entry);
        }
    }
    if input.is_empty() {
        None
    } else {
        Some(input)
    }
}

/// `normalizeProvider()`: lowercase, then only `[a-z0-9]`.
pub fn normalize_provider(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() && character.is_ascii())
        .collect()
}

/// `normalizeModelId()`: lowercase, without a `models/` prefix.
pub fn normalize_model_id(value: &str) -> String {
    let trimmed = value.trim().to_lowercase();
    match trimmed.strip_prefix("models/") {
        Some(rest) => rest.to_string(),
        None => trimmed,
    }
}

/// `hostname()`: the host of a URL, lowercase, without a trailing dot.
pub fn hostname(value: Option<&str>) -> Option<String> {
    let value = value?;
    if value.is_empty() {
        return None;
    }
    let url = parse_url(value)?;
    let authority = url.base.split("://").nth(1)?;
    // A `user:password@host:port` authority: the host comes after the `@`, without the port.
    let host = match authority.rfind('@') {
        Some(index) => &authority[index + 1..],
        None => authority,
    };
    let host = match host.rfind(':') {
        Some(index) if !host.ends_with(']') => &host[..index],
        _ => host,
    };
    let host = host.trim_end_matches('.').to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

/// `hostMatches()`: the host itself, or one of its subdomains.
fn host_matches(actual: &str, expected: &str) -> bool {
    actual == expected || actual.ends_with(&format!(".{expected}"))
}

/// `providerMatches()`: the entry is the hinted provider.
fn provider_matches(entry: &ModelCatalogEntry, provider_hint: &str) -> bool {
    let normalized_hint = normalize_provider(provider_hint);
    if normalized_hint.is_empty() {
        return false;
    }
    normalize_provider(&entry.provider_id) == normalized_hint
        || normalize_provider(&entry.provider_name) == normalized_hint
}

/// `baseUrlMatches()`: the base URL is the provider's own host, or one of the known hosts of its id.
fn base_url_matches(entry: &ModelCatalogEntry, base_url: &str) -> bool {
    let Some(actual_host) = hostname(Some(base_url)) else {
        return false;
    };
    let provider = normalize_provider(&entry.provider_id);
    let known_hosts: Vec<&str> = KNOWN_PROVIDER_HOSTS
        .iter()
        .find(|(id, _)| *id == provider)
        .map(|(_, hosts)| hosts.to_vec())
        .unwrap_or_default();
    let provider_host = hostname(entry.provider_base_url.as_deref());
    let mut candidates: Vec<String> = known_hosts.iter().map(|host| (*host).to_string()).collect();
    if let Some(provider_host) = provider_host {
        candidates.push(provider_host);
    }
    candidates
        .iter()
        .any(|candidate| host_matches(&actual_host, candidate))
}

/// `exactModelMatches()`: the query is the model's id, or its `provider/id`.
fn exact_model_matches(entry: &ModelCatalogEntry, query: &str) -> bool {
    let normalized_query = normalize_model_id(query);
    if normalized_query.is_empty() {
        return false;
    }
    let normalized_id = normalize_model_id(&entry.id);
    let normalized_full_id = format!("{}/{}", entry.provider_id.to_lowercase(), normalized_id);
    normalized_id == normalized_query || normalized_full_id == normalized_query
}

/// `validPrice()`: a price needs both the input and the output price.
fn valid_price(entry: &ModelCatalogEntry) -> Option<(f64, f64)> {
    match (entry.cost.input, entry.cost.output) {
        (Some(input), Some(output)) => Some((input, output)),
        _ => None,
    }
}

/// `modeValue()`: the most frequent value, when it holds a large enough share and has no tie.
fn mode_value<T: Clone>(
    values: &[T],
    total: usize,
    key_for: &dyn Fn(&T) -> String,
) -> Option<T> {
    if values.is_empty() || total == 0 {
        return None;
    }
    let mut groups: Vec<(String, T, usize)> = Vec::new();
    for value in values {
        let key = key_for(value);
        match groups.iter_mut().find(|(name, _, _)| *name == key) {
            Some(slot) => slot.2 += 1,
            None => groups.push((key, value.clone(), 1)),
        }
    }
    // `Array.prototype.sort` is stable: a tie keeps the first value's place.
    groups.sort_by(|a, b| b.2.cmp(&a.2));
    let Some(winner) = groups.first() else {
        return None;
    };
    if (winner.2 as f64) / (total as f64) < CONSENSUS_MIN_SHARE {
        return None;
    }
    if groups.get(1).is_some_and(|second| second.2 == winner.2) {
        return None;
    }
    Some(winner.1.clone())
}

/// `modeNumber()`.
fn mode_number(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut groups: Vec<(f64, usize)> = Vec::new();
    for value in values {
        match groups.iter_mut().find(|(name, _)| name == value) {
            Some(slot) => slot.1 += 1,
            None => groups.push((*value, 1)),
        }
    }
    groups.sort_by(|a, b| b.1.cmp(&a.1));
    let winner = groups.first()?;
    if groups.get(1).is_some_and(|second| second.1 == winner.1) {
        return None;
    }
    Some(winner.0)
}

/// `String(value)` for the grouping keys: a JS number as it prints.
fn js_number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `metadataFromEntry()`.
fn metadata_from_entry(entry: &ModelCatalogEntry) -> ModelCatalogPreset {
    ModelCatalogPreset {
        name: Some(entry.name.clone()),
        reasoning: entry.reasoning,
        input: entry.input.clone(),
        context_window: entry.context_window,
        max_tokens: entry.max_tokens,
        cost: None,
    }
}

/// `consensusMetadata()`: each field the value most of the matching entries agree on.
fn consensus_metadata(entries: &[ModelCatalogEntry]) -> ModelCatalogPreset {
    let total = entries.len();
    let names: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
    let reasoning: Vec<bool> = entries.iter().filter_map(|entry| entry.reasoning).collect();
    let input: Vec<Vec<String>> = entries.iter().filter_map(|entry| entry.input.clone()).collect();
    let context_windows: Vec<f64> = entries.iter().filter_map(|entry| entry.context_window).collect();
    let max_tokens: Vec<f64> = entries.iter().filter_map(|entry| entry.max_tokens).collect();
    ModelCatalogPreset {
        name: mode_value(&names, total, &|value: &String| value.to_lowercase()),
        reasoning: mode_value(&reasoning, total, &|value: &bool| value.to_string()),
        input: mode_value(&input, total, &|value: &Vec<String>| {
            let mut sorted = value.clone();
            sorted.sort();
            sorted.join(",")
        }),
        context_window: mode_value(&context_windows, total, &|value: &f64| js_number_text(*value)),
        max_tokens: mode_value(&max_tokens, total, &|value: &f64| js_number_text(*value)),
        cost: None,
    }
}

/// `priceFromEntry()`: one provider's own price.
fn price_from_entry(
    entry: &ModelCatalogEntry,
    (input, output): (f64, f64),
    method: ModelCatalogMatchMethod,
) -> ModelCatalogPriceRecommendation {
    ModelCatalogPriceRecommendation::Reliable {
        method,
        cost: CompleteModelCatalogCost {
            input,
            output,
            cache_read: entry.cost.cache_read.unwrap_or(0.0),
            cache_write: entry.cost.cache_write.unwrap_or(0.0),
        },
        provider_id: Some(entry.provider_id.clone()),
        provider_name: Some(entry.provider_name.clone()),
        support: 1,
        total: 1,
    }
}

/// `consensusPrice()`: the price most of the matching entries agree on.
fn consensus_price(entries: &[ModelCatalogEntry]) -> ModelCatalogPriceRecommendation {
    let priced: Vec<&ModelCatalogEntry> = entries.iter().filter(|entry| valid_price(entry).is_some()).collect();
    if priced.is_empty() {
        return ModelCatalogPriceRecommendation::Unreliable {
            reason: ModelCatalogPriceRefusal::NoValidPrice,
            support: 0,
            total: 0,
        };
    }
    if priced.len() == 1 {
        return ModelCatalogPriceRecommendation::Unreliable {
            reason: ModelCatalogPriceRefusal::InsufficientSupport,
            support: 1,
            total: 1,
        };
    }
    let mut groups: Vec<(String, Vec<&ModelCatalogEntry>)> = Vec::new();
    for entry in &priced {
        let (input, output) = valid_price(entry).expect("priced entries have both prices");
        // `JSON.stringify([input, output])`.
        let key = format!("[{},{}]", js_number_text(input), js_number_text(output));
        match groups.iter_mut().find(|(name, _)| *name == key) {
            Some(slot) => slot.1.push(entry),
            None => groups.push((key, vec![entry])),
        }
    }
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    let Some(winner) = groups.first() else {
        return ModelCatalogPriceRecommendation::Unreliable {
            reason: ModelCatalogPriceRefusal::NoValidPrice,
            support: 0,
            total: priced.len(),
        };
    };
    let has_consensus = (winner.1.len() as f64) / (priced.len() as f64) >= CONSENSUS_MIN_SHARE
        || winner.1.len() >= CONSENSUS_MIN_SUPPORT;
    if groups.get(1).is_some_and(|second| second.1.len() == winner.1.len()) || !has_consensus {
        return ModelCatalogPriceRecommendation::Unreliable {
            reason: ModelCatalogPriceRefusal::Conflict,
            support: winner.1.len(),
            total: priced.len(),
        };
    }
    let cache_reads: Vec<f64> = winner.1.iter().map(|entry| entry.cost.cache_read.unwrap_or(0.0)).collect();
    let cache_writes: Vec<f64> = winner.1.iter().map(|entry| entry.cost.cache_write.unwrap_or(0.0)).collect();
    let cache_read = mode_number(&cache_reads).unwrap_or(0.0);
    let cache_write = mode_number(&cache_writes).unwrap_or(0.0);
    let (input, output) = valid_price(winner.1[0]).expect("priced entries have both prices");
    ModelCatalogPriceRecommendation::Reliable {
        method: ModelCatalogMatchMethod::Consensus,
        cost: CompleteModelCatalogCost {
            input,
            output,
            cache_read,
            cache_write,
        },
        provider_id: None,
        provider_name: None,
        support: winner.1.len(),
        total: priced.len(),
    }
}

/// `flattenModelsDevCatalog()`: models.dev's `Record<providerId, { name, api, models }>` as entries.
pub fn flatten_models_dev_catalog(value: &ConfigValue) -> Vec<ModelCatalogEntry> {
    let Some(providers) = value.as_object() else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for (provider_id, raw_provider) in providers {
        if raw_provider.as_object().is_none() {
            continue;
        }
        let Some(raw_models) = raw_provider.get("models").filter(|models| models.as_object().is_some()) else {
            continue;
        };
        let provider_name = clean_string(raw_provider.get("name")).unwrap_or_else(|| provider_id.clone());
        let provider_base_url = clean_string(raw_provider.get("api"));
        for (fallback_id, raw_model) in raw_models.entries() {
            if raw_model.as_object().is_none() {
                continue;
            }
            let Some(id) = clean_string(raw_model.get("id")).or_else(|| {
                if fallback_id.is_empty() {
                    None
                } else {
                    Some(fallback_id.clone())
                }
            }) else {
                continue;
            };
            let name = clean_string(raw_model.get("name")).unwrap_or_else(|| id.clone());
            let mut entry = ModelCatalogEntry {
                key: format!("{provider_id}/{id}"),
                provider_id: provider_id.clone(),
                provider_name: provider_name.clone(),
                provider_base_url: None,
                id,
                name,
                reasoning: None,
                input: None,
                context_window: None,
                max_tokens: None,
                cost: read_cost(raw_model.get("cost")),
            };
            if let Some(provider_base_url) = &provider_base_url {
                entry.provider_base_url = Some(provider_base_url.clone());
            }
            if let Some(ConfigValue::Bool(reasoning)) = raw_model.get("reasoning") {
                entry.reasoning = Some(*reasoning);
            }
            if let Some(input) = read_input_modalities(raw_model.get("modalities")) {
                entry.input = Some(input);
            }
            if let Some(limit) = raw_model.get("limit").filter(|limit| limit.as_object().is_some()) {
                if let Some(context_window) = optional_positive_number(limit.get("context")) {
                    entry.context_window = Some(context_window);
                }
                if let Some(max_tokens) = optional_positive_number(limit.get("output")) {
                    entry.max_tokens = Some(max_tokens);
                }
            }
            entries.push(entry);
        }
    }
    entries
}

/// `recommendModelCatalogPreset()`: the preset and price for a model the user is adding.
pub fn recommend_model_catalog_preset(
    entries: &[ModelCatalogEntry],
    query: &str,
    provider_hint: &str,
    base_url: &str,
) -> ModelCatalogRecommendation {
    let exact_entries: Vec<&ModelCatalogEntry> = entries
        .iter()
        .filter(|entry| exact_model_matches(entry, query))
        .collect();
    if exact_entries.is_empty() {
        return ModelCatalogRecommendation {
            exact_matches: 0,
            metadata_method: ModelCatalogMatchMethod::None,
            matched_provider_id: None,
            matched_provider_name: None,
            preset: ModelCatalogPreset::default(),
            price: ModelCatalogPriceRecommendation::Unreliable {
                reason: ModelCatalogPriceRefusal::NoExactMatch,
                support: 0,
                total: 0,
            },
        };
    }
    let provider_entries: Vec<&ModelCatalogEntry> = exact_entries
        .iter()
        .copied()
        .filter(|entry| provider_matches(entry, provider_hint))
        .collect();
    let base_url_entries: Vec<&ModelCatalogEntry> = exact_entries
        .iter()
        .copied()
        .filter(|entry| base_url_matches(entry, base_url))
        .collect();
    let metadata_entry = provider_entries.first().or_else(|| base_url_entries.first());
    let metadata_method = if !provider_entries.is_empty() {
        ModelCatalogMatchMethod::Provider
    } else if !base_url_entries.is_empty() {
        ModelCatalogMatchMethod::BaseUrl
    } else {
        ModelCatalogMatchMethod::Consensus
    };
    let exact_owned: Vec<ModelCatalogEntry> = exact_entries.iter().map(|entry| (*entry).clone()).collect();
    let mut preset = match metadata_entry {
        Some(entry) => metadata_from_entry(entry),
        None => consensus_metadata(&exact_owned),
    };
    let provider_price = provider_entries.iter().find_map(|entry| valid_price(entry).map(|price| (*entry, price)));
    let base_url_price = base_url_entries.iter().find_map(|entry| valid_price(entry).map(|price| (*entry, price)));
    let price = match (provider_price, base_url_price) {
        (Some((entry, price)), _) => price_from_entry(entry, price, ModelCatalogMatchMethod::Provider),
        (None, Some((entry, price))) => price_from_entry(entry, price, ModelCatalogMatchMethod::BaseUrl),
        (None, None) => consensus_price(&exact_owned),
    };
    if let ModelCatalogPriceRecommendation::Reliable { cost, .. } = &price {
        preset.cost = Some(cost.clone());
    }
    ModelCatalogRecommendation {
        exact_matches: exact_entries.len(),
        metadata_method,
        matched_provider_id: metadata_entry.map(|entry| entry.provider_id.clone()),
        matched_provider_name: metadata_entry.map(|entry| entry.provider_name.clone()),
        preset,
        price,
    }
}

/// `matchRank()`: how well an entry answers the query, lower being better.
fn match_rank(entry: &ModelCatalogEntry, query: &str, provider_hint: &str) -> f64 {
    let id = entry.id.to_lowercase();
    let name = entry.name.to_lowercase();
    let provider_id = entry.provider_id.to_lowercase();
    let provider_name = entry.provider_name.to_lowercase();
    let full_id = format!("{provider_id}/{id}");

    let mut rank = 20.0;
    if query.is_empty() {
        rank = 10.0;
    } else if id == query || full_id == query {
        rank = 0.0;
    } else if name == query {
        rank = 1.0;
    } else if id.starts_with(query) || name.starts_with(query) {
        rank = 2.0;
    } else if full_id.starts_with(query) || provider_id == query || provider_name == query {
        rank = 3.0;
    } else if id.contains(query) || name.contains(query) {
        rank = 4.0;
    } else if full_id.contains(query) || provider_name.contains(query) {
        rank = 5.0;
    }

    if rank < 20.0 && !provider_hint.is_empty() && (provider_id == provider_hint || provider_name == provider_hint) {
        rank -= 0.5;
    }
    rank
}

/// `localeCompare(..., { sensitivity: "base" })`: case-insensitive, no numeric handling.
fn compare_base(left: &str, right: &str) -> std::cmp::Ordering {
    left.to_lowercase().cmp(&right.to_lowercase())
}

/// `searchModelCatalog()`: the catalog's matches for the panel's search box.
pub fn search_model_catalog(
    entries: &[ModelCatalogEntry],
    query: &str,
    provider_hint: &str,
    limit: f64,
) -> Vec<ModelCatalogEntry> {
    let normalized_query = query.trim().to_lowercase();
    let normalized_provider = provider_hint.trim().to_lowercase();
    // `Math.max(1, Math.min(100, Math.floor(limit) || 50))`.
    let floor = if limit.is_finite() { limit.floor() } else { 0.0 };
    let floor = if floor == 0.0 { 50.0 } else { floor };
    let capped_limit = 100.0_f64.min(floor).max(1.0) as usize;
    let mut ranked: Vec<(f64, &ModelCatalogEntry)> = entries
        .iter()
        .map(|entry| (match_rank(entry, &normalized_query, &normalized_provider), entry))
        .filter(|(rank, _)| normalized_query.is_empty() || *rank < 20.0)
        .collect();
    ranked.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| compare_base(&a.1.provider_name, &b.1.provider_name))
            .then_with(|| compare_model_names(&a.1.name, &b.1.name))
            .then_with(|| compare_model_names(&a.1.id, &b.1.id))
    });
    ranked
        .into_iter()
        .take(capped_limit)
        .map(|(_, entry)| entry.clone())
        .collect()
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

    fn entry(provider_id: &str, id: &str) -> ModelCatalogEntry {
        ModelCatalogEntry {
            key: format!("{provider_id}/{id}"),
            provider_id: provider_id.to_string(),
            provider_name: provider_id.to_string(),
            id: id.to_string(),
            name: id.to_string(),
            ..ModelCatalogEntry::default()
        }
    }

    #[test]
    fn the_catalog_is_flattened_out_of_models_dev() {
        let value = object(vec![(
            "anthropic",
            object(vec![
                ("name", s("Anthropic")),
                ("api", s("https://api.anthropic.com")),
                (
                    "models",
                    object(vec![(
                        "claude-opus-5-5",
                        object(vec![
                            ("id", s("claude-opus-5-5")),
                            ("name", s("Claude Opus 5.5")),
                            ("reasoning", ConfigValue::Bool(true)),
                            (
                                "modalities",
                                object(vec![("input", array(vec![s("text"), s("IMAGE"), s("audio")]))]),
                            ),
                            ("limit", object(vec![("context", n(200_000.0)), ("output", n(64_000.0))])),
                            (
                                "cost",
                                object(vec![
                                    ("input", n(15.0)),
                                    ("output", n(75.0)),
                                    ("cache_read", n(1.5)),
                                    ("cache_write", n(18.75)),
                                ]),
                            ),
                        ]),
                    )]),
                ),
            ]),
        )]);
        let entries = flatten_models_dev_catalog(&value);
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert_eq!(entry.key, "anthropic/claude-opus-5-5");
        assert_eq!(entry.provider_name, "Anthropic");
        assert_eq!(entry.provider_base_url.as_deref(), Some("https://api.anthropic.com"));
        assert_eq!(entry.name, "Claude Opus 5.5");
        assert_eq!(entry.reasoning, Some(true));
        assert_eq!(entry.input, Some(vec!["text".to_string(), "image".to_string()]));
        assert_eq!(entry.context_window, Some(200_000.0));
        assert_eq!(entry.max_tokens, Some(64_000.0));
        assert_eq!(
            entry.cost,
            ModelCatalogCost {
                input: Some(15.0),
                output: Some(75.0),
                cache_read: Some(1.5),
                cache_write: Some(18.75),
            }
        );
    }

    #[test]
    fn a_model_without_an_id_uses_its_key_and_its_provider_name() {
        let value = object(vec![(
            "acme",
            object(vec![(
                "models",
                object(vec![("acme-fast", object(vec![]))]),
            )]),
        )]);
        let entries = flatten_models_dev_catalog(&value);
        assert_eq!(entries[0].id, "acme-fast");
        assert_eq!(entries[0].name, "acme-fast");
        assert_eq!(entries[0].provider_name, "acme");
        assert_eq!(entries[0].provider_base_url, None);
        assert_eq!(entries[0].reasoning, None);
        // Anything that is not a provider with models says nothing.
        assert!(flatten_models_dev_catalog(&s("nope")).is_empty());
        assert!(flatten_models_dev_catalog(&object(vec![("acme", s("nope"))])).is_empty());
        assert!(flatten_models_dev_catalog(&object(vec![(
            "acme",
            object(vec![("models", s("nope"))])
        )]))
        .is_empty());
    }

    #[test]
    fn a_price_needs_both_input_and_output() {
        let mut entry = entry("acme", "fast");
        entry.cost.input = Some(1.0);
        assert_eq!(valid_price(&entry), None);
        entry.cost.output = Some(2.0);
        assert_eq!(valid_price(&entry), Some((1.0, 2.0)));
    }

    #[test]
    fn a_known_model_takes_the_providers_metadata_and_price() {
        let mut anthropic = entry("anthropic", "claude-opus-5-5");
        anthropic.name = "Claude Opus 5.5".to_string();
        anthropic.reasoning = Some(true);
        anthropic.context_window = Some(200_000.0);
        anthropic.cost = ModelCatalogCost {
            input: Some(15.0),
            output: Some(75.0),
            cache_read: Some(1.5),
            cache_write: Some(18.75),
        };
        let recommendation =
            recommend_model_catalog_preset(&[anthropic], "claude-opus-5-5", "anthropic", "");
        assert_eq!(recommendation.exact_matches, 1);
        assert_eq!(recommendation.metadata_method, ModelCatalogMatchMethod::Provider);
        assert_eq!(recommendation.matched_provider_id.as_deref(), Some("anthropic"));
        assert_eq!(recommendation.preset.name.as_deref(), Some("Claude Opus 5.5"));
        assert_eq!(recommendation.preset.context_window, Some(200_000.0));
        assert_eq!(
            recommendation.preset.cost,
            Some(CompleteModelCatalogCost {
                input: 15.0,
                output: 75.0,
                cache_read: 1.5,
                cache_write: 18.75,
            })
        );
        match &recommendation.price {
            ModelCatalogPriceRecommendation::Reliable {
                method,
                provider_name,
                support,
                total,
                ..
            } => {
                assert_eq!(*method, ModelCatalogMatchMethod::Provider);
                assert_eq!(provider_name.as_deref(), Some("anthropic"));
                assert_eq!((*support, *total), (1, 1));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_model_the_catalog_does_not_know_is_refused() {
        let recommendation = recommend_model_catalog_preset(&[], "gone", "", "");
        assert_eq!(recommendation.exact_matches, 0);
        assert_eq!(recommendation.metadata_method, ModelCatalogMatchMethod::None);
        assert_eq!(recommendation.preset, ModelCatalogPreset::default());
        match recommendation.price {
            ModelCatalogPriceRecommendation::Unreliable { reason, support, total } => {
                assert_eq!(reason, ModelCatalogPriceRefusal::NoExactMatch);
                assert_eq!(reason.as_str(), "no-exact-match");
                assert_eq!((support, total), (0, 0));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_base_url_match_is_the_second_choice() {
        let mut openai = entry("openai", "gpt-6.2-sol");
        openai.provider_name = "OpenAI".to_string();
        openai.cost = ModelCatalogCost {
            input: Some(1.0),
            output: Some(2.0),
            ..ModelCatalogCost::default()
        };
        // No provider hint, but the base URL is OpenAI's own host.
        let recommendation =
            recommend_model_catalog_preset(&[openai], "gpt-6.2-sol", "", "https://api.openai.com/v1");
        assert_eq!(recommendation.metadata_method, ModelCatalogMatchMethod::BaseUrl);
        assert_eq!(recommendation.preset.name.as_deref(), Some("gpt-6.2-sol"));
        assert!(matches!(
            recommendation.price,
            ModelCatalogPriceRecommendation::Reliable {
                method: ModelCatalogMatchMethod::BaseUrl,
                ..
            }
        ));
        // A subdomain of the known host matches too.
        let mut openai = entry("openai", "gpt-6.2-sol");
        openai.cost = ModelCatalogCost {
            input: Some(1.0),
            output: Some(2.0),
            ..ModelCatalogCost::default()
        };
        assert_eq!(
            recommend_model_catalog_preset(&[openai], "gpt-6.2-sol", "", "https://eu.api.openai.com").metadata_method,
            ModelCatalogMatchMethod::BaseUrl
        );
    }

    #[test]
    fn the_full_id_is_the_query_too_and_its_provider_wins() {
        let mut anthropic = entry("anthropic", "claude-opus-5-5");
        anthropic.name = "Claude Opus 5.5".to_string();
        let mut gateway = entry("my-gateway", "claude-opus-5-5");
        gateway.name = "Gateway Claude".to_string();
        let recommendation =
            recommend_model_catalog_preset(&[gateway.clone(), anthropic], "anthropic/claude-opus-5-5", "", "");
        assert_eq!(recommendation.exact_matches, 1, "only anthropic's full id matches");
        let recommendation =
            recommend_model_catalog_preset(&[gateway.clone()], "my-gateway/claude-opus-5-5", "", "");
        assert_eq!(recommendation.exact_matches, 1);
        // No hint and no base URL: the preset comes from the consensus, which names no provider.
        assert_eq!(recommendation.metadata_method, ModelCatalogMatchMethod::Consensus);
        assert_eq!(recommendation.matched_provider_id, None);
        assert_eq!(recommendation.preset.name.as_deref(), Some("Gateway Claude"));
        // With the hint it is the provider's entry.
        let recommendation =
            recommend_model_catalog_preset(&[gateway], "claude-opus-5-5", "My Gateway", "");
        assert_eq!(recommendation.matched_provider_id.as_deref(), Some("my-gateway"));
    }

    #[test]
    fn the_metadata_consensus_needs_a_clear_majority() {
        // Four of five entries agree on the name: a consensus.
        let mut entries: Vec<ModelCatalogEntry> = (0..4)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.name = "Shared Model".to_string();
                entry.context_window = Some(128_000.0);
                entry
            })
            .collect();
        let mut odd = entry("p4", "shared");
        odd.name = "Other Model".to_string();
        entries.push(odd);
        let recommendation = recommend_model_catalog_preset(&entries, "shared", "", "");
        assert_eq!(recommendation.metadata_method, ModelCatalogMatchMethod::Consensus);
        assert_eq!(recommendation.matched_provider_id, None);
        assert_eq!(recommendation.preset.name.as_deref(), Some("Shared Model"));
        assert_eq!(recommendation.preset.context_window, Some(128_000.0));
        // A split 3/3 has no majority, and neither has a tie.
        let mut entries: Vec<ModelCatalogEntry> = (0..3)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.name = "Shared Model".to_string();
                entry
            })
            .collect();
        for index in 3..6 {
            let mut entry = entry(&format!("p{index}"), "shared");
            entry.name = "Other Model".to_string();
            entries.push(entry);
        }
        let recommendation = recommend_model_catalog_preset(&entries, "shared", "", "");
        assert_eq!(recommendation.preset.name, None, "a tie maps nothing");
    }

    #[test]
    fn a_consensus_price_needs_agreement() {
        // Five of five agree: reliable, with the cache prices as the mode.
        let entries: Vec<ModelCatalogEntry> = (0..5)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.cost = ModelCatalogCost {
                    input: Some(1.0),
                    output: Some(2.0),
                    cache_read: Some(if index == 4 { 0.5 } else { 0.1 }),
                    cache_write: Some(0.2),
                };
                entry
            })
            .collect();
        let recommendation = recommend_model_catalog_preset(&entries, "shared", "", "");
        match &recommendation.price {
            ModelCatalogPriceRecommendation::Reliable {
                method,
                cost,
                support,
                total,
                provider_id,
                ..
            } => {
                assert_eq!(*method, ModelCatalogMatchMethod::Consensus);
                assert_eq!(*support, 5);
                assert_eq!(*total, 5);
                assert_eq!(cost.input, 1.0);
                assert_eq!(cost.output, 2.0);
                assert_eq!(cost.cache_read, 0.1);
                assert_eq!(cost.cache_write, 0.2);
                assert_eq!(provider_id, &None);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(recommendation.preset.cost.as_ref().map(|cost| cost.input), Some(1.0));
    }

    #[test]
    fn an_unreliable_consensus_price_says_why() {
        // One priced entry is not enough support.
        let mut single = entry("p0", "shared");
        single.cost = ModelCatalogCost {
            input: Some(1.0),
            output: Some(2.0),
            ..ModelCatalogCost::default()
        };
        match recommend_model_catalog_preset(&[single], "shared", "", "").price {
            ModelCatalogPriceRecommendation::Unreliable { reason, support, total } => {
                assert_eq!(reason, ModelCatalogPriceRefusal::InsufficientSupport);
                assert_eq!(reason.as_str(), "insufficient-support");
                assert_eq!((support, total), (1, 1));
            }
            other => panic!("{other:?}"),
        }
        // A 3/3 split is a conflict.
        let entries: Vec<ModelCatalogEntry> = (0..6)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.cost = ModelCatalogCost {
                    input: Some(if index < 3 { 1.0 } else { 3.0 }),
                    output: Some(2.0),
                    ..ModelCatalogCost::default()
                };
                entry
            })
            .collect();
        match recommend_model_catalog_preset(&entries, "shared", "", "").price {
            ModelCatalogPriceRecommendation::Unreliable { reason, support, total } => {
                assert_eq!(reason, ModelCatalogPriceRefusal::Conflict);
                assert_eq!(reason.as_str(), "conflict");
                assert_eq!((support, total), (3, 6));
            }
            other => panic!("{other:?}"),
        }
        // No price at all.
        let entries = vec![entry("p0", "shared"), entry("p1", "shared")];
        match recommend_model_catalog_preset(&entries, "shared", "", "").price {
            ModelCatalogPriceRecommendation::Unreliable { reason, support, total } => {
                assert_eq!(reason, ModelCatalogPriceRefusal::NoValidPrice);
                assert_eq!((support, total), (0, 0));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_share_of_sixty_percent_is_enough_and_five_entries_always_are() {
        // 3 of 5 is 60%: reliable.
        let entries: Vec<ModelCatalogEntry> = (0..5)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.cost = ModelCatalogCost {
                    input: Some(if index < 3 { 1.0 } else { 3.0 }),
                    output: Some(2.0),
                    ..ModelCatalogCost::default()
                };
                entry
            })
            .collect();
        assert!(matches!(
            recommend_model_catalog_preset(&entries, "shared", "", "").price,
            ModelCatalogPriceRecommendation::Reliable { .. }
        ));
        // Two of four is 50%: not reliable.
        let entries: Vec<ModelCatalogEntry> = (0..4)
            .map(|index| {
                let mut entry = entry(&format!("p{index}"), "shared");
                entry.cost = ModelCatalogCost {
                    input: Some(if index < 2 { 1.0 } else { 3.0 }),
                    output: Some(2.0),
                    ..ModelCatalogCost::default()
                };
                entry
            })
            .collect();
        assert!(matches!(
            recommend_model_catalog_preset(&entries, "shared", "", "").price,
            ModelCatalogPriceRecommendation::Unreliable { .. }
        ));
    }

    #[test]
    fn the_search_ranks_exact_names_first() {
        let mut entries = vec![entry("acme", "fast"), entry("acme", "fastest")];
        entries[0].name = "Fast".to_string();
        entries[1].name = "Fastest".to_string();
        let mut other = entry("other", "x-fast");
        other.name = "Something Fast".to_string();
        entries.push(other);
        let results = search_model_catalog(&entries, "fast", "", 50.0);
        let ids: Vec<&str> = results.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, vec!["fast", "fastest", "x-fast"], "exact, prefix, then contains");
        // A blank query lists everything, in provider order.
        assert_eq!(search_model_catalog(&entries, "", "", 50.0).len(), 3);
        // The limit is capped.
        let results = search_model_catalog(&entries, "", "", 2.0);
        assert_eq!(results.len(), 2);
        assert_eq!(search_model_catalog(&entries, "", "", 0.0).len(), 3, "0 means 50");
        assert_eq!(search_model_catalog(&entries, "", "", 1000.0).len(), 3);
        assert_eq!(search_model_catalog(&entries, "", "", 1.0).len(), 1);
        // A provider hint lifts its entries by half a rank.
        let mut gateway = entry("my-gateway", "claude-opus-5-5");
        gateway.name = "Claude".to_string();
        let results = search_model_catalog(&[entry("anthropic", "claude-opus-5-5"), gateway], "claude-opus-5-5", "my-gateway", 50.0);
        assert_eq!(results[0].provider_id, "my-gateway");
    }

    #[test]
    fn the_normalizers_fold_ids_and_providers() {
        assert_eq!(normalize_provider(" My-Gateway.io "), "mygatewayio");
        assert_eq!(normalize_provider(""), "");
        assert_eq!(normalize_model_id(" models/Gemini-4 "), "gemini-4");
        assert_eq!(normalize_model_id("Gemini-4"), "gemini-4");
        assert_eq!(hostname(Some("https://API.OpenAI.com./v1")), Some("api.openai.com".to_string()));
        assert_eq!(hostname(Some("https://user:pass@acme.invalid:8443/v1")), Some("acme.invalid".to_string()));
        assert_eq!(hostname(Some("not a url")), None);
        assert_eq!(hostname(None), None);
        assert_eq!(hostname(Some("")), None);
        assert!(host_matches("api.openai.com", "api.openai.com"));
        assert!(host_matches("eu.api.openai.com", "api.openai.com"));
        assert!(!host_matches("notapi.openai.com", "api.openai.com"));
        assert_eq!(CONSENSUS_MIN_SHARE, 0.6);
        assert_eq!(CONSENSUS_MIN_SUPPORT, 5);
        assert_eq!(KNOWN_PROVIDER_HOSTS.len(), 4);
        assert_eq!(ModelCatalogMatchMethod::BaseUrl.as_str(), "base-url");
        assert_eq!(ModelCatalogMatchMethod::None.as_str(), "none");
    }
}
