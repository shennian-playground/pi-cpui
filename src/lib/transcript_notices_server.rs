//! Translated from pi-web lib/transcript-notices-server.ts.
//!
//! Derives pi's transcript notices (`notices.*` settings, #1265) from session
//! entries: cache misses are never persisted, the TUI re-derives them, so a
//! reload shows the same ones. `scanCacheMisses()` ports the SDK's
//! `core/cache-stats.js`, which the package does not export.
//!
//! Entries come in as `JsonValue` (one session-file line = one SessionEntry).

use crate::lib::tool_fields::JsonValue;

/// SettingsValue (global_settings_file parser) to JsonValue.
fn from_settings(value: &crate::lib::codemode_settings::SettingsValue) -> JsonValue {
    use crate::lib::codemode_settings::SettingsValue as S;
    match value {
        S::Undefined | S::Null => JsonValue::Null,
        S::Bool(b) => JsonValue::Bool(*b),
        S::Number(n) => JsonValue::Number(*n),
        S::String(t) => JsonValue::Text(t.clone()),
        S::Array(items) => JsonValue::Array(items.iter().map(from_settings).collect()),
        S::Object(map) => JsonValue::Object(map.iter().map(|(k, v)| (k.clone(), from_settings(v))).collect()),
    }
}

fn parse_json(text: &str) -> Option<JsonValue> {
    crate::lib::global_settings_file::parse_json_value(text).ok().map(|v| from_settings(&v))
}
use crate::lib::transcript_notices::{
    NoticeSettings, TranscriptNotice, DEFAULT_NOTICE_SETTINGS, NOTICE_SETTING_KEYS,
};

/// Idle gaps past this are named as the likely cause of a miss (Anthropic's
/// default cache TTL).
pub const CACHE_TTL_MS: f64 = 5.0 * 60.0 * 1000.0;
/// Per-turn misses at or below this are cache breakpoint granularity noise.
pub const NOISE_FLOOR_TOKENS: f64 = 1024.0;
/// The TUI shows a miss from 20k re-billed tokens or $0.10 up.
pub const NOTICE_MIN_TOKENS: f64 = 20_000.0;
pub const NOTICE_MIN_COST: f64 = 0.1;

/// The part of pi's ModelRuntime the cost of a total miss needs.
pub trait NoticeModelLookup {
    /// The model's cacheRead price (per million tokens) when known.
    fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64>;
}

/// A lookup with no models: total misses are priced from the message's own
/// paid rate only.
pub struct NoModels;
impl NoticeModelLookup for NoModels {
    fn cache_read_price(&self, _provider: &str, _model_id: &str) -> Option<f64> {
        None
    }
}

/// `CacheMiss`, keyed by entry id in `ScanResult::misses`.
#[derive(Clone, Debug, PartialEq)]
pub struct CacheMiss {
    pub missed_tokens: f64,
    pub missed_cost: f64,
    pub idle_ms: f64,
    pub model_changed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviousRequest {
    pub prompt_tokens: f64,
    pub model_key: String,
    pub timestamp: f64,
    pub reported_cache: bool,
}

pub struct ScanResult {
    pub prev: Option<PreviousRequest>,
    pub misses: std::collections::HashMap<String, CacheMiss>,
}

fn field<'a>(v: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match v {
        JsonValue::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

fn text_of(v: Option<&JsonValue>) -> String {
    match v {
        Some(JsonValue::Text(t)) => t.clone(),
        _ => String::new(),
    }
}

fn num_of(v: Option<&JsonValue>) -> Option<f64> {
    match v {
        Some(JsonValue::Number(n)) => Some(*n),
        _ => None,
    }
}

fn is_usage(v: Option<&JsonValue>) -> bool {
    let Some(JsonValue::Object(entries)) = v else { return false };
    let has = |key: &str| entries.iter().any(|(k, _)| k == key);
    has("input")
        && has("output")
        && has("cacheRead")
        && has("cacheWrite")
        && entries
            .iter()
            .find(|(k, _)| k == "cost")
            .map(|(_, c)| matches!(c, JsonValue::Object(_)))
            .unwrap_or(false)
}

/// An assistant message with a usage object (`assistantMessageOf`).
fn assistant_message_of(entry: &JsonValue) -> Option<&JsonValue> {
    if text_of(field(entry, "type")) != "message" {
        return None;
    }
    let message = field(entry, "message")?;
    if text_of(field(message, "role")) != "assistant" {
        return None;
    }
    if !is_usage(field(message, "usage")) {
        return None;
    }
    Some(message)
}

fn usage_num(message: &JsonValue, key: &str) -> f64 {
    num_of(field(field(message, "usage").unwrap_or(&JsonValue::Null), key)).unwrap_or(0.0)
}

fn usage_cost(message: &JsonValue, key: &str) -> f64 {
    num_of(field(field(field(message, "usage").unwrap_or(&JsonValue::Null), "cost").unwrap_or(&JsonValue::Null), key))
        .unwrap_or(0.0)
}

fn message_timestamp(message: &JsonValue) -> f64 {
    num_of(field(message, "timestamp")).unwrap_or(0.0)
}

fn detect_miss(
    prev: Option<&PreviousRequest>,
    message: &JsonValue,
    models: &dyn NoticeModelLookup,
) -> Option<CacheMiss> {
    let prompt_tokens = usage_num(message, "input") + usage_num(message, "cacheRead") + usage_num(message, "cacheWrite");
    let Some(prev) = prev else { return None };
    if prompt_tokens <= 0.0 {
        return None;
    }
    if usage_num(message, "cacheRead") + usage_num(message, "cacheWrite") == 0.0 && !prev.reported_cache {
        return None;
    }
    let missed_tokens = prev.prompt_tokens.min(prompt_tokens) - usage_num(message, "cacheRead");
    if missed_tokens <= NOISE_FLOOR_TOKENS {
        return None;
    }
    let paid_tokens = usage_num(message, "input") + usage_num(message, "cacheWrite");
    let paid_per_token = if paid_tokens > 0.0 {
        (usage_cost(message, "input") + usage_cost(message, "cacheWrite")) / paid_tokens
    } else {
        0.0
    };
    let read_per_token = if usage_num(message, "cacheRead") > 0.0 {
        usage_cost(message, "cacheRead") / usage_num(message, "cacheRead")
    } else {
        let provider = text_of(field(message, "provider"));
        let model = text_of(field(message, "model"));
        models.cache_read_price(&provider, &model).unwrap_or(0.0) / 1_000_000.0
    };
    Some(CacheMiss {
        missed_tokens,
        missed_cost: missed_tokens * (paid_per_token - read_per_token).max(0.0),
        idle_ms: (message_timestamp(message) - prev.timestamp).max(0.0),
        model_changed: format!("{}/{}", text_of(field(message, "provider")), text_of(field(message, "model"))) != prev.model_key,
    })
}

fn as_previous_request(message: &JsonValue, reported_cache: bool) -> Option<PreviousRequest> {
    let prompt_tokens = usage_num(message, "input") + usage_num(message, "cacheRead") + usage_num(message, "cacheWrite");
    if prompt_tokens <= 0.0 {
        return None;
    }
    Some(PreviousRequest {
        prompt_tokens,
        model_key: format!("{}/{}", text_of(field(message, "provider")), text_of(field(message, "model"))),
        timestamp: message_timestamp(message),
        reported_cache: reported_cache
            || (usage_num(message, "cacheRead") + usage_num(message, "cacheWrite") > 0.0),
    })
}

/// `scanCacheMisses`: every entry in file order (other branches included, as
/// the TUI reads it).
pub fn scan_cache_misses(entries: &[JsonValue], models: &dyn NoticeModelLookup) -> ScanResult {
    let mut prev: Option<PreviousRequest> = None;
    let mut misses: std::collections::HashMap<String, CacheMiss> = Default::default();
    for entry in entries {
        let ty = text_of(field(entry, "type"));
        if ty == "compaction" || ty == "branch_summary" {
            // The context changed on purpose: the next prompt is new content,
            // not re-billed content. Model switches are not exempt.
            prev = None;
            continue;
        }
        if ty == "usage" && text_of(field(entry, "kind")) == "cache_warm" {
            let usage = field(entry, "usage");
            if !is_usage(usage) {
                continue;
            }
            let u = usage.unwrap();
            let prompt_tokens = num_of(field(u, "input")).unwrap_or(0.0)
                + num_of(field(u, "cacheRead")).unwrap_or(0.0)
                + num_of(field(u, "cacheWrite")).unwrap_or(0.0);
            if prompt_tokens > 0.0 {
                prev = Some(PreviousRequest {
                    prompt_tokens,
                    model_key: format!("{}/{}", text_of(field(entry, "provider")), text_of(field(entry, "model"))),
                    timestamp: num_of(field(entry, "timestamp")).unwrap_or(0.0),
                    reported_cache: true,
                });
            }
            continue;
        }
        let Some(message) = assistant_message_of(entry) else { continue };
        if let Some(miss) = detect_miss(prev.as_ref(), message, models) {
            misses.insert(text_of(field(entry, "id")), miss);
        }
        if let Some(next) = as_previous_request(message, prev.as_ref().map(|p| p.reported_cache).unwrap_or(false)) {
            prev = Some(next);
        }
    }
    ScanResult { prev, misses }
}

fn cache_miss_notice(miss: &CacheMiss) -> Option<TranscriptNotice> {
    if miss.missed_tokens < NOTICE_MIN_TOKENS && miss.missed_cost < NOTICE_MIN_COST {
        return None;
    }
    Some(TranscriptNotice::CacheMiss {
        missed_tokens: miss.missed_tokens,
        missed_cost: miss.missed_cost,
        idle_minutes: if !miss.model_changed && miss.idle_ms >= CACHE_TTL_MS {
            Some((miss.idle_ms / 60_000.0 + 0.5).floor())
        } else {
            None
        },
        model_changed: if miss.model_changed { Some(true) } else { None },
    })
}

/// The reasoning a provider reported withheld from the request that produced
/// `message`, as the TUI's `getDroppedReasoning()` reads it: the first
/// diagnostic that lists any.
#[derive(Clone, Debug, PartialEq)]
pub struct DroppedReasoning {
    pub provider: String,
    pub count: f64,
    pub reasons: Vec<String>,
}

pub fn get_dropped_reasoning(message: &JsonValue) -> Option<DroppedReasoning> {
    let JsonValue::Array(diagnostics) = field(message, "diagnostics")? else { return None };
    for diagnostic in diagnostics {
        let Some(JsonValue::Object(_)) = Some(diagnostic) else { continue };
        let diagnostic_type = text_of(field(diagnostic, "type"));
        let (provider, dropped_type) = match diagnostic_type.as_str() {
            "anthropic_input_transformations" => ("anthropic", "thinking_dropped"),
            "openai_input_transformations" => ("openai", "reasoning"),
            _ => continue,
        };
        let Some(details) = field(diagnostic, "details") else { continue };
        let Some(JsonValue::Array(transformations)) = field(details, "transformations") else { continue };
        let dropped: Vec<&JsonValue> = transformations
            .iter()
            .filter(|t| matches!(t, JsonValue::Object(_)) && text_of(field(t, "type")) == dropped_type)
            .collect();
        if dropped.is_empty() {
            continue;
        }
        let mut reasons: Vec<String> = Vec::new();
        for t in &dropped {
            let reason = text_of(field(t, "reason"));
            if !reason.is_empty() && !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
        return Some(DroppedReasoning { provider: provider.to_string(), count: dropped.len() as f64, reasons });
    }
    None
}

/// Providers report a withheld block again on every later request that replays
/// it, so the TUI shows a drop only when the previous response's was another
/// provider's or fewer.
fn reasoning_dropped_notice(dropped: &DroppedReasoning, previous: Option<&DroppedReasoning>) -> Option<TranscriptNotice> {
    if let Some(prev) = previous {
        if prev.provider == dropped.provider && dropped.count <= prev.count {
            return None;
        }
    }
    Some(TranscriptNotice::ReasoningDropped {
        provider: dropped.provider.clone(),
        count: dropped.count,
        reasons: if dropped.reasons.is_empty() { None } else { Some(dropped.reasons.clone()) },
    })
}

fn summary_cost_notice(source: &str, usage: Option<&JsonValue>) -> Option<TranscriptNotice> {
    if !is_usage(usage) {
        return None;
    }
    let u = usage?;
    let tokens = num_of(field(u, "input")).unwrap_or(0.0)
        + num_of(field(u, "output")).unwrap_or(0.0)
        + num_of(field(u, "cacheRead")).unwrap_or(0.0)
        + num_of(field(u, "cacheWrite")).unwrap_or(0.0);
    let cost = num_of(field(field(u, "cost").unwrap_or(&JsonValue::Null), "total")).unwrap_or(0.0);
    Some(TranscriptNotice::SummaryCost { source: source.to_string(), tokens, cost })
}

/// An entry the chat shows as a message of its own, which notices can follow.
fn renders_standalone(entry: &JsonValue) -> bool {
    match text_of(field(entry, "type")).as_str() {
        "message" => {
            let role = field(entry, "message").map(|m| text_of(field(m, "role"))).unwrap_or_default();
            role != "toolResult" && role != "system"
        }
        "compaction" => true,
        "branch_summary" => !text_of(field(entry, "summary")).is_empty(),
        "custom_message" => matches!(field(entry, "display"), Some(JsonValue::Bool(true))),
        _ => false,
    }
}

fn push_notice(
    map: &mut std::collections::HashMap<String, Vec<TranscriptNotice>>,
    entry_id: &str,
    notice: Option<TranscriptNotice>,
) {
    let Some(notice) = notice else { return };
    map.entry(entry_id.to_string()).or_default().push(notice);
}

fn entry_id(entry: &JsonValue) -> String {
    text_of(field(entry, "id"))
}

/// Every notice of a session, keyed by the id of the entry whose chat message
/// it follows (`collectTranscriptNotices`).
pub fn collect_transcript_notices(
    entries: &[JsonValue],
    models: &dyn NoticeModelLookup,
    leaf_id: Option<&str>,
) -> std::collections::HashMap<String, Vec<TranscriptNotice>> {
    let mut notices: std::collections::HashMap<String, Vec<TranscriptNotice>> = Default::default();
    let mut by_id: std::collections::HashMap<String, &JsonValue> = Default::default();
    for entry in entries {
        by_id.insert(entry_id(entry), entry);
    }
    let ancestor = |entry: &JsonValue, received: &dyn Fn(&JsonValue) -> bool| -> Option<String> {
        let mut current = by_id.get(&text_of(field(entry, "parentId"))).copied();
        while let Some(candidate) = current {
            if received(candidate) {
                return Some(entry_id(candidate));
            }
            current = by_id.get(&text_of(field(candidate, "parentId"))).copied();
        }
        None
    };
    let on_branch: Option<std::collections::HashSet<String>> = leaf_id.map(|leaf| {
        let mut set = std::collections::HashSet::new();
        let mut current = by_id.get(leaf).copied();
        while let Some(node) = current {
            set.insert(entry_id(node));
            current = by_id.get(&text_of(field(node, "parentId"))).copied();
        }
        set
    });

    let scan = scan_cache_misses(entries, models);
    let mut warm_lines: std::collections::HashMap<String, TranscriptNotice> = Default::default();
    for entry in entries {
        match text_of(field(entry, "type")).as_str() {
            "message" => {
                let Some(message) = assistant_message_of(entry) else { continue };
                let stop_reason = text_of(field(message, "stopReason"));
                if stop_reason == "aborted" || stop_reason == "error" {
                    continue;
                }
                let id = entry_id(entry);
                if let Some(miss) = scan.misses.get(&id) {
                    push_notice(&mut notices, &id, cache_miss_notice(miss));
                }
                if let Some(dropped) = get_dropped_reasoning(message) {
                    let previous = ancestor(entry, &|candidate| assistant_message_of(candidate).is_some());
                    let previous_dropped = previous
                        .as_deref()
                        .and_then(|id| by_id.get(id))
                        .and_then(|e| field(e, "message"))
                        .and_then(get_dropped_reasoning);
                    push_notice(&mut notices, &id, reasoning_dropped_notice(&dropped, previous_dropped.as_ref()));
                }
            }
            "usage" => {
                if text_of(field(entry, "kind")) != "cache_warm" {
                    continue;
                }
                let Some(usage) = field(entry, "usage").filter(|u| is_usage(Some(u))) else { continue };
                let id = entry_id(entry);
                if let Some(branch) = &on_branch {
                    if !branch.contains(&id) {
                        continue;
                    }
                }
                let Some(anchor) = ancestor(entry, &|candidate| renders_standalone(candidate)) else { continue };
                let cost = num_of(field(field(usage, "cost").unwrap_or(&JsonValue::Null), "total")).unwrap_or(0.0);
                let note = text_of(field(entry, "note"));
                let note_opt = if note.is_empty() { None } else { Some(note) };
                // Back-to-back warms are one line with the cumulative cost.
                let parent_id = text_of(field(entry, "parentId"));
                let merged = warm_lines.get(&parent_id).cloned().and_then(|previous| {
                    let same_note = match (&previous, &note_opt) {
                        (TranscriptNotice::CacheWarm { note: n, .. }, opt) => n == opt,
                        _ => false,
                    };
                    let last_is_prev = notices
                        .get(&anchor)
                        .and_then(|list| list.last())
                        .map(|last| last == &previous)
                        .unwrap_or(false);
                    if same_note && last_is_prev {
                        if let TranscriptNotice::CacheWarm { cost: prev_cost, note } = previous {
                            let merged_line = TranscriptNotice::CacheWarm { cost: prev_cost + cost, note };
                            // Replace the anchor's last line with the cumulative one.
                            if let Some(list) = notices.get_mut(&anchor) {
                                if let Some(last) = list.last_mut() {
                                    *last = merged_line.clone();
                                }
                            }
                            Some(merged_line)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
                if let Some(line) = merged {
                    warm_lines.insert(id, line);
                    continue;
                }
                let line = TranscriptNotice::CacheWarm { cost, note: note_opt };
                warm_lines.insert(id, line.clone());
                push_notice(&mut notices, &anchor, Some(line));
            }
            "compaction" => {
                let id = entry_id(entry);
                let notice = summary_cost_notice("compaction", field(entry, "usage"));
                push_notice(&mut notices, &id, notice);
            }
            "branch_summary" => {
                if !text_of(field(entry, "summary")).is_empty() {
                    let id = entry_id(entry);
                    let notice = summary_cost_notice("branch_summary", field(entry, "usage"));
                    push_notice(&mut notices, &id, notice);
                }
            }
            _ => {}
        }
    }
    notices
}

/// The cache-read price of a model as the session's own replies paid it
/// (`sessionCacheReadPrices`): taken from the file alone, so every read of the
/// session prices it the same.
pub struct SessionPrices {
    per_million: std::collections::HashMap<String, f64>,
}

impl SessionPrices {
    pub fn new(entries: &[JsonValue]) -> Self {
        let mut per_million = std::collections::HashMap::new();
        for entry in entries {
            let Some(message) = assistant_message_of(entry) else { continue };
            let cache_read = usage_num(message, "cacheRead");
            if cache_read <= 0.0 {
                continue;
            }
            let Some(cost_read) = num_of(field(
                field(field(message, "usage").unwrap_or(&JsonValue::Null), "cost").unwrap_or(&JsonValue::Null),
                "cacheRead",
            )) else {
                continue;
            };
            per_million.insert(
                format!("{}/{}", text_of(field(message, "provider")), text_of(field(message, "model"))),
                cost_read / cache_read * 1_000_000.0,
            );
        }
        SessionPrices { per_million }
    }
}

impl NoticeModelLookup for SessionPrices {
    fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64> {
        self.per_million.get(&format!("{provider}/{model_id}")).copied()
    }
}

/// One settings file's `notices`, after pi's `showCacheMissNotices` migration
/// (`noticeSettingsOf`). Missing keys stay as the defaults.
fn notice_settings_of(settings: &JsonValue) -> NoticeSettings {
    let mut out = DEFAULT_NOTICE_SETTINGS;
    let Some(JsonValue::Object(_)) = Some(settings) else { return out };
    // migrateNoticeSettings: legacy boolean fills all four; keys already set
    // in `notices` win.
    let mut notices = field(settings, "notices").cloned();
    if let Some(JsonValue::Bool(shown)) = field(settings, "showCacheMissNotices") {
        let mut entries = match notices.take() {
            Some(JsonValue::Object(entries)) => entries,
            _ => Vec::new(),
        };
        for key in NOTICE_SETTING_KEYS {
            if !entries.iter().any(|(k, _)| k == key) {
                entries.push((key.to_string(), JsonValue::Bool(*shown)));
            }
        }
        notices = Some(JsonValue::Object(entries));
    }
    let Some(JsonValue::Object(entries)) = notices else { return out };
    for key in NOTICE_SETTING_KEYS {
        if let Some((_, JsonValue::Bool(on))) = entries.iter().find(|(k, _)| k == key) {
            match key {
                "cacheMisses" => out.cache_misses = *on,
                "cacheWarming" => out.cache_warming = *on,
                "compactionCosts" => out.compaction_costs = *on,
                "reasoningDrops" => out.reasoning_drops = *on,
                _ => {}
            }
        }
    }
    out
}

/// pi's `getNotices()` for a folder: each key from the project settings over
/// the global ones, off by default (`readNoticeSettings`).
pub fn read_notice_settings(cwd: &str, agent_dir: &str) -> NoticeSettings {
    merge_notice_files(cwd, agent_dir, DEFAULT_NOTICE_SETTINGS)
}

fn read_file_notice_keys(path: &str) -> Vec<(String, bool)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let text = text.trim_start_matches('\u{feff}');
    let Some(v) = parse_json(text) else { return Vec::new() };
    let mut notices = field(&v, "notices").cloned();
    if let Some(JsonValue::Bool(shown)) = field(&v, "showCacheMissNotices") {
        let mut entries = match notices.take() {
            Some(JsonValue::Object(entries)) => entries,
            _ => Vec::new(),
        };
        for key in NOTICE_SETTING_KEYS {
            if !entries.iter().any(|(k, _)| k == key) {
                entries.push((key.to_string(), JsonValue::Bool(*shown)));
            }
        }
        notices = Some(JsonValue::Object(entries));
    }
    let Some(JsonValue::Object(entries)) = notices else { return Vec::new() };
    let mut out = Vec::new();
    for key in NOTICE_SETTING_KEYS {
        if let Some((_, JsonValue::Bool(on))) = entries.iter().find(|(k, _)| k == key) {
            out.push((key.to_string(), *on));
        }
    }
    out
}

fn merge_notice_files(cwd: &str, agent_dir: &str, default: NoticeSettings) -> NoticeSettings {
    let mut keys: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    for (k, on) in read_file_notice_keys(&format!("{agent_dir}/settings.json")) {
        keys.insert(k, on);
    }
    if !cwd.is_empty() {
        for (k, on) in read_file_notice_keys(&format!("{cwd}/.pi/settings.json")) {
            keys.insert(k, on);
        }
    }
    let get = |key: &str, d: bool| keys.get(key).copied().unwrap_or(d);
    let _ = notice_settings_of; // kept for the client-side parse parity
    NoticeSettings {
        cache_misses: get("cacheMisses", default.cache_misses),
        cache_warming: get("cacheWarming", default.cache_warming),
        compaction_costs: get("compactionCosts", default.compaction_costs),
        reasoning_drops: get("reasoningDrops", default.reasoning_drops),
    }
}

/// The notices of `list` that `settings` shows (`shownNotices`).
pub fn shown_notices(list: &[TranscriptNotice], settings: NoticeSettings) -> Vec<TranscriptNotice> {
    list.iter()
        .filter(|notice| crate::lib::transcript_notices::notice_enabled(settings, notice.kind()))
        .cloned()
        .collect()
}

/// Whether any notice kind is on for this folder (`notices.*` settings); the
/// caller can skip reading the session entries entirely while all are off.
pub fn notices_enabled(cwd: &str, agent_dir: &str) -> bool {
    if cwd.is_empty() { return false; }
    let s = read_notice_settings(cwd, agent_dir);
    s.cache_misses || s.cache_warming || s.compaction_costs || s.reasoning_drops
}

/// A session's notices for the history routes, only the kinds pi's `notices`
/// settings show; None while all are off (`readSessionTranscriptNotices`).
pub fn read_session_transcript_notices(
    entries: &[JsonValue],
    cwd: &str,
    leaf_id: Option<&str>,
    agent_dir: &str,
) -> Option<std::collections::HashMap<String, Vec<TranscriptNotice>>> {
    if cwd.is_empty() {
        return None;
    }
    let settings = read_notice_settings(cwd, agent_dir);
    if !settings.cache_misses && !settings.cache_warming && !settings.compaction_costs && !settings.reasoning_drops {
        return None;
    }
    let prices = SessionPrices::new(entries);
    let all = collect_transcript_notices(entries, &prices, leaf_id);
    let mut notices: std::collections::HashMap<String, Vec<TranscriptNotice>> = Default::default();
    for (entry_id, list) in all {
        let shown = shown_notices(&list, settings);
        if !shown.is_empty() {
            notices.insert(entry_id, shown);
        }
    }
    Some(notices)
}

/// Parse a session file's lines into entries (`JsonValue`), skipping blanks
/// and bad lines (the server's SessionManager.open reads the same way).
pub fn entries_from_session_file(path: &str) -> Vec<JsonValue> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| parse_json(l))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assistant_entry(id: &str, parent: Option<&str>, input: f64, cache_read: f64, cache_write: f64, ts: f64) -> JsonValue {
        let usage = JsonValue::Object(vec![
            ("input".into(), JsonValue::Number(input)),
            ("output".into(), JsonValue::Number(10.0)),
            ("cacheRead".into(), JsonValue::Number(cache_read)),
            ("cacheWrite".into(), JsonValue::Number(cache_write)),
            ("cost".into(), JsonValue::Object(vec![
                ("input".into(), JsonValue::Number(input * 3e-6)),
                ("output".into(), JsonValue::Number(0.0)),
                ("cacheRead".into(), JsonValue::Number(cache_read * 3e-7)),
                ("cacheWrite".into(), JsonValue::Number(cache_write * 3.75e-6)),
                ("total".into(), JsonValue::Number(0.0)),
            ])),
        ]);
        JsonValue::Object(vec![
            ("type".into(), JsonValue::Text("message".into())),
            ("id".into(), JsonValue::Text(id.into())),
            ("parentId".into(), parent.map(|p| JsonValue::Text(p.into())).unwrap_or(JsonValue::Null)),
            ("timestamp".into(), JsonValue::Number(ts)),
            ("message".into(), JsonValue::Object(vec![
                ("role".into(), JsonValue::Text("assistant".into())),
                ("provider".into(), JsonValue::Text("anthropic".into())),
                ("model".into(), JsonValue::Text("claude".into())),
                ("usage".into(), usage),
                ("stopReason".into(), JsonValue::Text("stop".into())),
                ("timestamp".into(), JsonValue::Number(ts)),
                ("content".into(), JsonValue::Array(vec![])),
            ])),
        ])
    }

    #[test]
    fn compaction_usage_becomes_a_summary_cost_notice() {
        let entry = JsonValue::Object(vec![
            ("type".into(), JsonValue::Text("compaction".into())),
            ("id".into(), JsonValue::Text("c1".into())),
            ("parentId".into(), JsonValue::Null),
            ("summary".into(), JsonValue::Text("so far".into())),
            ("tokensBefore".into(), JsonValue::Number(241_129.0)),
            ("usage".into(), JsonValue::Object(vec![
                ("input".into(), JsonValue::Number(171_640.0)),
                ("output".into(), JsonValue::Number(7_142.0)),
                ("cacheRead".into(), JsonValue::Number(0.0)),
                ("cacheWrite".into(), JsonValue::Number(0.0)),
                ("cost".into(), JsonValue::Object(vec![
                    ("total".into(), JsonValue::Number(0.0)),
                ])),
            ])),
        ]);
        let notices = collect_transcript_notices(&[entry], &NoModels, None);
        assert_eq!(
            notices.get("c1").cloned().unwrap_or_default(),
            vec![TranscriptNotice::SummaryCost {
                source: "compaction".to_string(),
                tokens: 178_782.0,
                cost: 0.0,
            }]
        );
    }

    #[test]
    fn cache_miss_detected_after_drop() {
        // First reply warms 50k prompt tokens; second re-bills the same 50k
        // with no cache read: a >20k miss.
        let entries = vec![
            assistant_entry("a1", None, 0.0, 50_000.0, 0.0, 1000.0),
            assistant_entry("a2", Some("a1"), 50_000.0, 0.0, 0.0, 1001.0),
        ];
        let scan = scan_cache_misses(&entries, &NoModels);
        assert!(scan.misses.contains_key("a2"), "miss on second reply");
        let miss = &scan.misses["a2"];
        assert_eq!(miss.missed_tokens, 50_000.0);
        let notices = collect_transcript_notices(&entries, &NoModels, None);
        assert!(notices.get("a2").map(|l| l.iter().any(|n| n.kind() == "cache_miss")).unwrap_or(false));
    }

    #[test]
    fn no_miss_when_cache_read_hits() {
        let entries = vec![
            assistant_entry("a1", None, 0.0, 50_000.0, 0.0, 1000.0),
            assistant_entry("a2", Some("a1"), 0.0, 50_000.0, 0.0, 1001.0),
        ];
        let scan = scan_cache_misses(&entries, &NoModels);
        assert!(scan.misses.is_empty());
    }

    #[test]
    fn reasoning_dropped_reads_first_diagnostic() {
        let msg = JsonValue::Object(vec![(
            "diagnostics".into(),
            JsonValue::Array(vec![JsonValue::Object(vec![
                ("type".into(), JsonValue::Text("anthropic_input_transformations".into())),
                ("details".into(), JsonValue::Object(vec![(
                    "transformations".into(),
                    JsonValue::Array(vec![JsonValue::Object(vec![
                        ("type".into(), JsonValue::Text("thinking_dropped".into())),
                        ("reason".into(), JsonValue::Text("too long".into())),
                    ])]),
                )])),
            ])]),
        )]);
        let dropped = get_dropped_reasoning(&msg).expect("dropped");
        assert_eq!(dropped.provider, "anthropic");
        assert_eq!(dropped.count, 1.0);
        assert_eq!(dropped.reasons, vec!["too long".to_string()]);
        assert_eq!(get_dropped_reasoning(&JsonValue::Object(vec![])), None);
    }

    #[test]
    fn notice_settings_merge_project_over_global() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-notices-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".pi")).unwrap();
        std::fs::write(dir.join("settings.json"), r#"{"notices":{"cacheMisses":true}}"#).unwrap();
        std::fs::write(dir.join(".pi/settings.json"), r#"{"notices":{"cacheWarming":true}}"#).unwrap();
        let settings = read_notice_settings(&dir.to_string_lossy(), &dir.to_string_lossy());
        assert!(settings.cache_misses);
        assert!(settings.cache_warming);
        assert!(!settings.compaction_costs);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
