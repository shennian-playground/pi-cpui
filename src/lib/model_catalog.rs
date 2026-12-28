//! Translation of pi-web lib/model-catalog.ts (MIT, agegr/pi-web):
//! models.dev flatten + provider/base-url/consensus recommendation.

use std::collections::HashMap;

pub const CONSENSUS_MIN_SHARE: f64 = 0.6;
pub const CONSENSUS_MIN_SUPPORT: usize = 5;

#[derive(Clone, Debug, Default)]
pub struct CatalogCost {
    pub input: Option<f64>,
    pub output: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct CatalogEntry {
    pub provider_id: String,
    pub provider_name: String,
    pub provider_base_url: Option<String>,
    pub id: String,
    pub name: String,
    pub reasoning: Option<bool>,
    pub input: Option<Vec<String>>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: CatalogCost,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogPreset {
    pub name: Option<String>,
    pub reasoning: Option<bool>,
    pub input: Option<Vec<String>>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: Option<[f64; 4]>, // input, output, cacheRead, cacheWrite
}

#[derive(Clone, Debug)]
pub enum PriceRec {
    Reliable { method: &'static str, cost: [f64; 4], support: usize, total: usize },
    Unreliable { reason: &'static str, support: usize, total: usize },
}

pub struct Recommendation {
    pub exact_matches: usize,
    pub metadata_method: &'static str,
    pub matched_provider: Option<String>,
    pub preset: CatalogPreset,
    pub price: PriceRec,
}

fn clean_string(v: Option<&serde_json::Value>) -> Option<String> {
    v.and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}
fn nonneg(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64()).filter(|n| n.is_finite() && *n >= 0.0)
}
fn positive(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64()).filter(|n| n.is_finite() && *n > 0.0)
}

pub fn flatten_models_dev(value: &serde_json::Value) -> Vec<CatalogEntry> {
    let mut entries = Vec::new();
    let Some(providers) = value.as_object() else { return entries };
    for (provider_id, raw_provider) in providers {
        let Some(models) = raw_provider.get("models").and_then(|m| m.as_object()) else { continue };
        let provider_name = clean_string(raw_provider.get("name")).unwrap_or_else(|| provider_id.clone());
        let provider_base_url = clean_string(raw_provider.get("api"));
        for (fallback_id, raw_model) in models {
            let Some(id) = clean_string(raw_model.get("id")).or_else(|| Some(fallback_id.clone())) else { continue };
            if id.is_empty() { continue; }
            let name = clean_string(raw_model.get("name")).unwrap_or_else(|| id.clone());
            let cost_v = raw_model.get("cost");
            let cost = CatalogCost {
                input: nonneg(cost_v.and_then(|c| c.get("input"))),
                output: nonneg(cost_v.and_then(|c| c.get("output"))),
                cache_read: nonneg(cost_v.and_then(|c| c.get("cache_read"))),
                cache_write: nonneg(cost_v.and_then(|c| c.get("cache_write"))),
            };
            let input = raw_model.get("modalities").and_then(|m| m.get("input"))
                .and_then(|i| i.as_array()).map(|arr| {
                    let mut out: Vec<String> = Vec::new();
                    for e in arr.iter().filter_map(|x| x.as_str()) {
                        let t = e.trim().to_lowercase();
                        if (t == "text" || t == "image") && !out.contains(&t) { out.push(t); }
                    }
                    out
                }).filter(|v| !v.is_empty());
            let limit = raw_model.get("limit");
            entries.push(CatalogEntry {
                provider_id: provider_id.clone(),
                provider_name: provider_name.clone(),
                provider_base_url: provider_base_url.clone(),
                id, name,
                reasoning: raw_model.get("reasoning").and_then(|x| x.as_bool()),
                input,
                context_window: positive(limit.and_then(|l| l.get("context"))),
                max_tokens: positive(limit.and_then(|l| l.get("output"))),
                cost,
            });
        }
    }
    entries
}

fn normalize_provider(v: &str) -> String {
    v.trim().to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}
fn normalize_model_id(v: &str) -> String {
    let t = v.trim().to_lowercase();
    t.strip_prefix("models/").unwrap_or(&t).to_string()
}
fn hostname(v: &str) -> Option<String> {
    let rest = v.split("://").nth(1)?;
    let host = rest.split(['/', ':', '?', '#']).next()?.to_lowercase();
    let host = host.strip_suffix('.').unwrap_or(&host).to_string();
    if host.is_empty() { None } else { Some(host) }
}
fn host_matches(actual: &str, expected: &str) -> bool {
    actual == expected || actual.ends_with(&format!(".{expected}"))
}
fn provider_matches(e: &CatalogEntry, hint: &str) -> bool {
    let h = normalize_provider(hint);
    !h.is_empty() && (normalize_provider(&e.provider_id) == h || normalize_provider(&e.provider_name) == h)
}
fn base_url_matches(e: &CatalogEntry, base_url: &str) -> bool {
    let Some(actual) = hostname(base_url) else { return false };
    let known: &[&str] = match normalize_provider(&e.provider_id).as_str() {
        "anthropic" => &["api.anthropic.com"],
        "google" => &["generativelanguage.googleapis.com"],
        "openai" => &["api.openai.com"],
        "openrouter" => &["openrouter.ai"],
        _ => &[],
    };
    let provider_host = e.provider_base_url.as_deref().and_then(hostname);
    known.iter().map(|s| s.to_string()).chain(provider_host)
        .any(|c| host_matches(&actual, &c))
}
fn exact_matches(e: &CatalogEntry, query: &str) -> bool {
    let q = normalize_model_id(query);
    if q.is_empty() { return false; }
    let id = normalize_model_id(&e.id);
    id == q || format!("{}/{}", e.provider_id.to_lowercase(), id) == q
}
fn valid_price(e: &CatalogEntry) -> bool {
    e.cost.input.is_some() && e.cost.output.is_some()
}

fn mode_value<T: Clone>(values: &[T], total: usize, key: impl Fn(&T) -> String) -> Option<T> {
    if values.is_empty() || total == 0 { return None; }
    let mut groups: Vec<(String, T, usize)> = Vec::new();
    for v in values {
        let k = key(v);
        if let Some(g) = groups.iter_mut().find(|g| g.0 == k) { g.2 += 1; }
        else { groups.push((k, v.clone(), 1)); }
    }
    groups.sort_by(|a, b| b.2.cmp(&a.2));
    let winner = &groups[0];
    if (winner.2 as f64) / (total as f64) < CONSENSUS_MIN_SHARE { return None; }
    if groups.get(1).map(|g| g.2) == Some(winner.2) { return None; }
    Some(winner.1.clone())
}
fn mode_number(values: &[f64]) -> Option<f64> {
    if values.is_empty() { return None; }
    let mut counts: HashMap<u64, (f64, usize)> = HashMap::new();
    for v in values {
        let e = counts.entry(v.to_bits()).or_insert((*v, 0));
        e.1 += 1;
    }
    let mut ranked: Vec<(f64, usize)> = counts.into_values().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    if ranked.get(1).map(|g| g.1) == ranked.first().map(|g| g.1) { return None; }
    ranked.first().map(|g| g.0)
}

fn metadata_from(e: &CatalogEntry) -> CatalogPreset {
    CatalogPreset {
        name: Some(e.name.clone()),
        reasoning: e.reasoning,
        input: e.input.clone(),
        context_window: e.context_window,
        max_tokens: e.max_tokens,
        cost: None,
    }
}
fn consensus_metadata(entries: &[&CatalogEntry]) -> CatalogPreset {
    let total = entries.len();
    CatalogPreset {
        name: mode_value(&entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>(), total, |v| v.to_lowercase()),
        reasoning: mode_value(&entries.iter().filter_map(|e| e.reasoning).collect::<Vec<_>>(), total, |v| v.to_string()),
        input: mode_value(&entries.iter().filter_map(|e| e.input.clone()).collect::<Vec<_>>(), total, |v| {
            let mut s = v.clone(); s.sort(); s.join(",")
        }),
        context_window: mode_value(&entries.iter().filter_map(|e| e.context_window).collect::<Vec<_>>(), total, |v| v.to_string()),
        max_tokens: mode_value(&entries.iter().filter_map(|e| e.max_tokens).collect::<Vec<_>>(), total, |v| v.to_string()),
        cost: None,
    }
}
fn price_from(e: &CatalogEntry, method: &'static str) -> PriceRec {
    PriceRec::Reliable {
        method,
        cost: [e.cost.input.unwrap_or(0.0), e.cost.output.unwrap_or(0.0),
               e.cost.cache_read.unwrap_or(0.0), e.cost.cache_write.unwrap_or(0.0)],
        support: 1, total: 1,
    }
}
fn consensus_price(entries: &[&CatalogEntry]) -> PriceRec {
    let priced: Vec<&&CatalogEntry> = entries.iter().filter(|e| valid_price(e)).collect();
    if priced.is_empty() {
        return PriceRec::Unreliable { reason: "no-valid-price", support: 0, total: 0 };
    }
    if priced.len() == 1 {
        return PriceRec::Unreliable { reason: "insufficient-support", support: 1, total: 1 };
    }
    let mut groups: Vec<((u64, u64), Vec<&&CatalogEntry>)> = Vec::new();
    for e in &priced {
        let key = (e.cost.input.unwrap_or(0.0).to_bits(), e.cost.output.unwrap_or(0.0).to_bits());
        if let Some(g) = groups.iter_mut().find(|g| g.0 == key) { g.1.push(e); }
        else { groups.push((key, vec![e])); }
    }
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    let winner = &groups[0].1;
    let has_consensus = (winner.len() as f64) / (priced.len() as f64) >= CONSENSUS_MIN_SHARE
        || winner.len() >= CONSENSUS_MIN_SUPPORT;
    if groups.get(1).map(|g| g.1.len()) == Some(winner.len()) || !has_consensus {
        return PriceRec::Unreliable { reason: "conflict", support: winner.len(), total: priced.len() };
    }
    let cache_read = mode_number(&winner.iter().map(|e| e.cost.cache_read.unwrap_or(0.0)).collect::<Vec<_>>()).unwrap_or(0.0);
    let cache_write = mode_number(&winner.iter().map(|e| e.cost.cache_write.unwrap_or(0.0)).collect::<Vec<_>>()).unwrap_or(0.0);
    PriceRec::Reliable {
        method: "consensus",
        cost: [winner[0].cost.input.unwrap_or(0.0), winner[0].cost.output.unwrap_or(0.0), cache_read, cache_write],
        support: winner.len(), total: priced.len(),
    }
}

pub fn recommend(entries: &[CatalogEntry], query: &str, provider_hint: &str, base_url: &str) -> Recommendation {
    let exact: Vec<&CatalogEntry> = entries.iter().filter(|e| exact_matches(e, query)).collect();
    if exact.is_empty() {
        return Recommendation {
            exact_matches: 0, metadata_method: "none", matched_provider: None,
            preset: CatalogPreset::default(),
            price: PriceRec::Unreliable { reason: "no-exact-match", support: 0, total: 0 },
        };
    }
    let provider_entries: Vec<&&CatalogEntry> = exact.iter().filter(|e| provider_matches(e, provider_hint)).collect();
    let base_entries: Vec<&&CatalogEntry> = exact.iter().filter(|e| base_url_matches(e, base_url)).collect();
    let metadata_entry = provider_entries.first().or_else(|| base_entries.first());
    let metadata_method = if !provider_entries.is_empty() { "provider" }
        else if !base_entries.is_empty() { "base-url" } else { "consensus" };
    let mut preset = match metadata_entry {
        Some(e) => metadata_from(e),
        None => consensus_metadata(&exact),
    };
    let price = if let Some(e) = provider_entries.iter().find(|e| valid_price(e)) {
        price_from(e, "provider")
    } else if let Some(e) = base_entries.iter().find(|e| valid_price(e)) {
        price_from(e, "base-url")
    } else {
        consensus_price(&exact)
    };
    if let PriceRec::Reliable { cost, .. } = &price {
        preset.cost = Some(*cost);
    }
    Recommendation {
        exact_matches: exact.len(),
        metadata_method,
        matched_provider: metadata_entry.map(|e| e.provider_name.clone()),
        preset, price,
    }
}
