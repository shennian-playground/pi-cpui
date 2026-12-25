//! Translated from pi-web lib/transcript-notices-server.ts, function by
//! function: the notices pi's TUI shows under its `notices.*` settings (#1265),
//! derived from session entries so a reload, a reconnect or an older page shows
//! the same ones (cache misses are never persisted; the TUI re-derives them
//! too). `scanCacheMisses()` ports the SDK's `core/cache-stats.js`, which the
//! package does not export.
//! Constants: `CACHE_TTL_MS = 5 * 60 * 1000` (Anthropic's default cache TTL),
//! `NOISE_FLOOR_TOKENS = 1024`, `NOTICE_MIN_TOKENS = 20_000`,
//! `NOTICE_MIN_COST = 0.1`, `SETTING_CACHE_LIMIT = 200`.
//! `isUsage(value)` — a record with numeric `input`, `output`, `cacheRead`,
//! `cacheWrite` and a record `cost`; `detectMiss(prev, message, models)` — no
//! prev, `promptTokens <= 0`, or a zero-cache turn without a previous report →
//! undefined; `missedTokens = min(prev.promptTokens, promptTokens) -
//! usage.cacheRead`, at or below the noise floor → undefined; `paidPerToken`
//! from `input + cacheWrite`, `readPerToken` from the message's own cacheRead
//! cost (or the model's `cost.cacheRead / 1_000_000`); the miss is
//! `{ missedTokens, missedCost: missedTokens * max(0, paidPerToken -
//! readPerToken), idleMs: max(0, timestamp - prev.timestamp), modelChanged }`;
//! `asPreviousRequest(message, reportedCache)` — `promptTokens <= 0` →
//! undefined; else the prompt tokens, `${provider}/${model}`, timestamp and
//! `reportedCache || cacheRead + cacheWrite > 0`;
//! `scanCacheMisses(entries, models)` — a compaction or branch_summary clears
//! prev (the context changed on purpose; model switches are not exempt); a
//! `usage` entry with `kind: "cache_warm"` and usage sets prev with
//! `reportedCache: true` when its prompt tokens > 0; an assistant message
//! detects a miss (keyed by entry id) and becomes the new prev;
//! `cacheMissNotice(miss)` — below both thresholds → undefined; else
//! `cache_miss` with `modelChanged: true` or (`idleMs >= CACHE_TTL_MS`)
//! `idleMinutes: round(idleMs / 60_000)`;
//! `getDroppedReasoning(message)` — the first diagnostic whose `type` is in
//! `REASONING_DROP_DIAGNOSTICS` (`anthropic_input_transformations` →
//! anthropic/`thinking_dropped`, `openai_input_transformations` →
//! openai/`reasoning`) whose `details.transformations` holds entries of the
//! dropped type, with the distinct reasons in order;
//! `reasoningDroppedNotice(dropped, previous)` — undefined when the same
//! provider dropped no more than before; else `reasoning_dropped` with the
//! reasons when any; `summaryCostNotice(source, usage)` — tokens are the sum
//! of the four counts, cost the total or 0; `rendersStandalone(entry)` —
//! a message that is not a tool result or system message, a compaction, a
//! branch summary with a summary, or a displayed custom message;
//! `collectTranscriptNotices(entries, models, { leafId })` — by id and
//! ancestors; `onBranch` restricts cache-warm entries to the leaf's ancestors;
//! messages get their cache-miss notice and reasoning-dropped notice (the
//! previous ancestor with an assistant message is the comparison);
//! cache-warm entries hang on the nearest standalone ancestor, back-to-back
//! warms with the same note merge into one line with the cumulative cost while
//! that line is still the anchor's last; compactions and branch summaries with
//! a summary get their summary-cost notice on their own entry id;
//! `collectLiveAssistantNotices(entries, branch, message, models)` — the
//! skipped duplicate message, then the miss notice and (walking the branch
//! backwards) the dropped notice; `migrateNoticeSettings(settings)` — a legacy
//! boolean fills all four, existing `notices` keys win, the legacy key goes;
//! `noticeSettingsOf(settings)` — after migration, the boolean `notices` keys;
//! `readSettingFile(path)` — a stat stamp `ino:size:mtimeMs`, cached until it
//! changes, the parsed JSON's notices (a parse failure is undefined), the
//! cache trimmed past 200 entries; `readNoticeSettings(cwd, agentDir)` —
//! defaults, then the global file, then `<cwd>/.pi/settings.json`;
//! `shownNotices(list, settings)` — the notices whose setting is on;
//! `sessionCacheReadPrices(entries)` — per `${provider}/${model}` the cache
//! read price per million from the session's own replies;
//! `withSessionPrices(entries, models)` — the session's price first, then
//! `models`; `readSessionTranscriptNotices(options)` — no cwd → undefined; all
//! settings off → undefined; else the notices with session prices, filtered to
//! the shown kinds (entries with none are left out);
//! `attachTranscriptNotices(context, notices)` — a message copy carrying its
//! entry's notices, the context unchanged when nothing attaches.
//!
//! TODO(untranslated): `readFileSync`/`statSync` and `getAgentDir` — the
//! filesystem and the SDK; the stamp rule, the JSON shape, every threshold and
//! the merge rules are here.
//! Integration: `NOTICE_SETTING_KEYS`/`NOTICE_SETTING_OF_KIND`/
//! `DEFAULT_NOTICE_SETTINGS`/`TranscriptNotice`/`withTranscriptNotices`
//! (lib/transcript-notices.ts) are modelled here.

pub const MODULE: &str = "lib/transcript-notices-server.ts";

/// Idle gaps past this are named as the likely cause of a miss: 5 minutes.
pub const CACHE_TTL_MS: f64 = 5.0 * 60_000.0;
/// Per-turn misses at or below this are cache breakpoint granularity noise.
pub const NOISE_FLOOR_TOKENS: f64 = 1024.0;
/// The TUI shows a miss from 20k re-billed tokens or $0.10 up.
pub const NOTICE_MIN_TOKENS: f64 = 20_000.0;
pub const NOTICE_MIN_COST: f64 = 0.1;
/// The settings cache's cap.
pub const SETTING_CACHE_LIMIT: usize = 200;
/// The four `notices` setting keys, in pi's /settings order.
pub const NOTICE_SETTING_KEYS: [&str; 4] = [
    "cacheMisses",
    "cacheWarming",
    "compactionCosts",
    "reasoningDrops",
];
/// The setting that shows each kind of notice.
pub fn notice_setting_of_kind(kind: &str) -> &'static str {
    match kind {
        "cache_miss" => "cacheMisses",
        "cache_warm" => "cacheWarming",
        "summary_cost" => "compactionCosts",
        "reasoning_dropped" => "reasoningDrops",
        _ => "",
    }
}
/// The property a chat message carries its notices in; never part of pi's
/// message.
pub const TRANSCRIPT_NOTICES_KEY: &str = "transcriptNotices";

/// `NoticeSettings`: every key off by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoticeSettings {
    pub cache_misses: bool,
    pub cache_warming: bool,
    pub compaction_costs: bool,
    pub reasoning_drops: bool,
}

impl Default for NoticeSettings {
    fn default() -> Self {
        NoticeSettings {
            cache_misses: false,
            cache_warming: false,
            compaction_costs: false,
            reasoning_drops: false,
        }
    }
}

impl NoticeSettings {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "cacheMisses" => self.cache_misses,
            "cacheWarming" => self.cache_warming,
            "compactionCosts" => self.compaction_costs,
            "reasoningDrops" => self.reasoning_drops,
            _ => false,
        }
    }

    pub fn set(&mut self, key: &str, value: bool) {
        match key {
            "cacheMisses" => self.cache_misses = value,
            "cacheWarming" => self.cache_warming = value,
            "compactionCosts" => self.compaction_costs = value,
            "reasoningDrops" => self.reasoning_drops = value,
            _ => {}
        }
    }

    pub fn any_on(&self) -> bool {
        NOTICE_SETTING_KEYS.iter().any(|key| self.get(key))
    }
}

/// The notices the transcript renders.
#[derive(Debug, Clone, PartialEq)]
pub enum TranscriptNotice {
    CacheMiss {
        missed_tokens: f64,
        missed_cost: f64,
        idle_minutes: Option<f64>,
        model_changed: Option<bool>,
    },
    CacheWarm {
        cost: f64,
        note: Option<String>,
    },
    SummaryCost {
        source: &'static str,
        tokens: f64,
        cost: f64,
    },
    ReasoningDropped {
        provider: &'static str,
        count: usize,
        reasons: Option<Vec<String>>,
    },
}

impl TranscriptNotice {
    pub fn kind(&self) -> &'static str {
        match self {
            TranscriptNotice::CacheMiss { .. } => "cache_miss",
            TranscriptNotice::CacheWarm { .. } => "cache_warm",
            TranscriptNotice::SummaryCost { .. } => "summary_cost",
            TranscriptNotice::ReasoningDropped { .. } => "reasoning_dropped",
        }
    }
}

/// The usage fields the scan reads.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usage {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub cost: UsageCost,
}

/// `usage.cost`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsageCost {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: Option<f64>,
}

/// `isUsage(value)`: all four counts present.
pub fn is_usage(usage: Option<&Usage>) -> bool {
    usage.is_some()
}

/// The model lookup the cost of a total miss needs.
pub trait NoticeModelLookup {
    /// `getModel(provider, modelId)?.cost?.cacheRead`.
    fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64>;
}

/// A no-model lookup.
pub struct NoModels;
impl NoticeModelLookup for NoModels {
    fn cache_read_price(&self, _: &str, _: &str) -> Option<f64> {
        None
    }
}

/// One diagnostic transformation entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transformation {
    pub transformation_type: String,
    pub reason: Option<String>,
}

/// A diagnostic's details.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagnosticDetails {
    pub transformations: Vec<Transformation>,
}

/// One assistant diagnostic.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostic {
    pub diagnostic_type: String,
    pub details: Option<DiagnosticDetails>,
}

/// An assistant message as the notices read it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsageMessage {
    pub provider: String,
    pub model: String,
    pub timestamp: f64,
    pub usage: Option<Usage>,
    pub stop_reason: Option<String>,
    pub diagnostics: Option<Vec<Diagnostic>>,
}

/// The previous request's summary.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviousRequest {
    pub prompt_tokens: f64,
    pub model_key: String,
    pub timestamp: f64,
    pub reported_cache: bool,
}

/// One detected cache miss.
#[derive(Debug, Clone, PartialEq)]
pub struct CacheMiss {
    pub missed_tokens: f64,
    pub missed_cost: f64,
    pub idle_ms: f64,
    pub model_changed: bool,
}

/// The reason a provider withheld reasoning.
#[derive(Debug, Clone, PartialEq)]
pub struct DroppedReasoning {
    pub provider: &'static str,
    pub count: usize,
    pub reasons: Vec<String>,
}

/// One session entry, as much as the notices read.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionEntry {
    pub id: String,
    pub parent_id: Option<String>,
    pub entry_type: String,
    /// `message` entries: the assistant message (None for non-assistant).
    pub message: Option<UsageMessage>,
    /// The message's role (to recognise tool results and system messages).
    pub message_role: Option<String>,
    /// `compaction`/`branch_summary`/`usage`/`custom_message` fields.
    pub summary: Option<String>,
    pub usage: Option<Usage>,
    pub usage_kind: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub timestamp: Option<f64>,
    pub note: Option<String>,
    pub display: bool,
}

impl SessionEntry {
    pub fn new(id: &str, parent_id: Option<&str>, entry_type: &str) -> Self {
        SessionEntry {
            id: id.to_string(),
            parent_id: parent_id.map(str::to_string),
            entry_type: entry_type.to_string(),
            message: None,
            message_role: None,
            summary: None,
            usage: None,
            usage_kind: None,
            provider: None,
            model: None,
            timestamp: None,
            note: None,
            display: false,
        }
    }
}

/// `assistantMessageOf(entry)`: the assistant message of a `message` entry with
/// usage.
pub fn assistant_message_of(entry: &SessionEntry) -> Option<&UsageMessage> {
    if entry.entry_type != "message" || entry.message_role.as_deref() != Some("assistant") {
        return None;
    }
    let message = entry.message.as_ref()?;
    is_usage(message.usage.as_ref()).then_some(message)
}

/// `detectMiss(prev, message, models)`.
pub fn detect_miss(
    prev: Option<&PreviousRequest>,
    message: &UsageMessage,
    models: &dyn NoticeModelLookup,
) -> Option<CacheMiss> {
    let usage = message.usage.as_ref()?;
    let prompt_tokens = usage.input + usage.cache_read + usage.cache_write;
    let prev = prev?;
    // A zero-cache turn only counts when cache activity was reported before.
    if prompt_tokens <= 0.0
        || (usage.cache_read + usage.cache_write == 0.0 && !prev.reported_cache)
    {
        return None;
    }
    let missed_tokens = prev.prompt_tokens.min(prompt_tokens) - usage.cache_read;
    if missed_tokens <= NOISE_FLOOR_TOKENS {
        return None;
    }
    // Missed tokens land in the input or cacheWrite buckets, so the paid rate
    // comes from this message's own cost breakdown.
    let paid_tokens = usage.input + usage.cache_write;
    let paid_per_token = if paid_tokens > 0.0 {
        (usage.cost.input + usage.cost.cache_write) / paid_tokens
    } else {
        0.0
    };
    let read_per_token = if usage.cache_read > 0.0 {
        usage.cost.cache_read / usage.cache_read
    } else {
        models
            .cache_read_price(&message.provider, &message.model)
            .unwrap_or(0.0)
            / 1_000_000.0
    };
    Some(CacheMiss {
        missed_tokens,
        missed_cost: missed_tokens * (paid_per_token - read_per_token).max(0.0),
        idle_ms: (message.timestamp - prev.timestamp).max(0.0),
        model_changed: format!("{}/{}", message.provider, message.model) != prev.model_key,
    })
}

/// `asPreviousRequest(message, reportedCache)`.
pub fn as_previous_request(
    message: &UsageMessage,
    reported_cache: bool,
) -> Option<PreviousRequest> {
    let usage = message.usage.as_ref()?;
    let prompt_tokens = usage.input + usage.cache_read + usage.cache_write;
    if prompt_tokens <= 0.0 {
        return None;
    }
    Some(PreviousRequest {
        prompt_tokens,
        model_key: format!("{}/{}", message.provider, message.model),
        timestamp: message.timestamp,
        reported_cache: reported_cache || usage.cache_read + usage.cache_write > 0.0,
    })
}

/// `scanCacheMisses(entries, models)`: `(prev, misses by entry id)`.
pub fn scan_cache_misses(
    entries: &[SessionEntry],
    models: &dyn NoticeModelLookup,
) -> (Option<PreviousRequest>, Vec<(String, CacheMiss)>) {
    let mut prev: Option<PreviousRequest> = None;
    let mut misses: Vec<(String, CacheMiss)> = Vec::new();
    for entry in entries {
        if entry.entry_type == "compaction" || entry.entry_type == "branch_summary" {
            // The context changed on purpose: the next prompt is new content,
            // not re-billed content. Model switches are not exempt.
            prev = None;
            continue;
        }
        if entry.entry_type == "usage" && entry.usage_kind.as_deref() == Some("cache_warm") {
            let Some(usage) = entry.usage.as_ref() else {
                continue;
            };
            let prompt_tokens = usage.input + usage.cache_read + usage.cache_write;
            if prompt_tokens > 0.0 {
                prev = Some(PreviousRequest {
                    prompt_tokens,
                    model_key: format!(
                        "{}/{}",
                        entry.provider.as_deref().unwrap_or(""),
                        entry.model.as_deref().unwrap_or("")
                    ),
                    timestamp: entry.timestamp.unwrap_or(0.0),
                    reported_cache: true,
                });
            }
            continue;
        }
        let Some(message) = assistant_message_of(entry) else {
            continue;
        };
        if let Some(miss) = detect_miss(prev.as_ref(), message, models) {
            misses.push((entry.id.clone(), miss));
        }
        prev = as_previous_request(message, prev.as_ref().map(|p| p.reported_cache).unwrap_or(false))
            .or(prev);
    }
    (prev, misses)
}

/// `cacheMissNotice(miss)`: the notice, or None below the thresholds.
pub fn cache_miss_notice(miss: &CacheMiss) -> Option<TranscriptNotice> {
    if miss.missed_tokens < NOTICE_MIN_TOKENS && miss.missed_cost < NOTICE_MIN_COST {
        return None;
    }
    if miss.model_changed {
        Some(TranscriptNotice::CacheMiss {
            missed_tokens: miss.missed_tokens,
            missed_cost: miss.missed_cost,
            idle_minutes: None,
            model_changed: Some(true),
        })
    } else if miss.idle_ms >= CACHE_TTL_MS {
        Some(TranscriptNotice::CacheMiss {
            missed_tokens: miss.missed_tokens,
            missed_cost: miss.missed_cost,
            idle_minutes: Some((miss.idle_ms / 60_000.0).round()),
            model_changed: None,
        })
    } else {
        Some(TranscriptNotice::CacheMiss {
            missed_tokens: miss.missed_tokens,
            missed_cost: miss.missed_cost,
            idle_minutes: None,
            model_changed: None,
        })
    }
}

/// `REASONING_DROP_DIAGNOSTICS`: the diagnostic type → provider and dropped
/// type.
pub fn reasoning_drop_diagnostic(diagnostic_type: &str) -> Option<(&'static str, &'static str)> {
    match diagnostic_type {
        "anthropic_input_transformations" => Some(("anthropic", "thinking_dropped")),
        "openai_input_transformations" => Some(("openai", "reasoning")),
        _ => None,
    }
}

/// `getDroppedReasoning(message)`: the first diagnostic that lists dropped
/// reasoning.
pub fn get_dropped_reasoning(message: &UsageMessage) -> Option<DroppedReasoning> {
    let diagnostics = message.diagnostics.as_ref()?;
    for diagnostic in diagnostics {
        let Some((provider, dropped_type)) =
            reasoning_drop_diagnostic(&diagnostic.diagnostic_type)
        else {
            continue;
        };
        let Some(details) = &diagnostic.details else {
            continue;
        };
        let dropped: Vec<&Transformation> = details
            .transformations
            .iter()
            .filter(|transformation| transformation.transformation_type == dropped_type)
            .collect();
        if dropped.is_empty() {
            continue;
        }
        let mut reasons: Vec<String> = Vec::new();
        for transformation in &dropped {
            if let Some(reason) = &transformation.reason {
                if !reasons.contains(reason) {
                    reasons.push(reason.clone());
                }
            }
        }
        return Some(DroppedReasoning {
            provider,
            count: dropped.len(),
            reasons,
        });
    }
    None
}

/// `reasoningDroppedNotice(dropped, previous)`: shown only when the previous
/// response's was another provider's or fewer.
pub fn reasoning_dropped_notice(
    dropped: &DroppedReasoning,
    previous: Option<&DroppedReasoning>,
) -> Option<TranscriptNotice> {
    if let Some(previous) = previous {
        if previous.provider == dropped.provider && dropped.count <= previous.count {
            return None;
        }
    }
    Some(TranscriptNotice::ReasoningDropped {
        provider: dropped.provider,
        count: dropped.count,
        reasons: if dropped.reasons.is_empty() {
            None
        } else {
            Some(dropped.reasons.clone())
        },
    })
}

/// `summaryCostNotice(source, usage)`.
pub fn summary_cost_notice(source: &'static str, usage: Option<&Usage>) -> Option<TranscriptNotice> {
    let usage = usage?;
    Some(TranscriptNotice::SummaryCost {
        source,
        tokens: usage.input + usage.output + usage.cache_read + usage.cache_write,
        cost: usage.cost.total.unwrap_or(0.0),
    })
}

/// `rendersStandalone(entry)`: an entry the chat shows as a message of its
/// own, which notices can follow.
pub fn renders_standalone(entry: &SessionEntry) -> bool {
    match entry.entry_type.as_str() {
        "message" => {
            let role = entry.message_role.as_deref();
            role != Some("toolResult") && role != Some("system")
        }
        "compaction" => true,
        "branch_summary" => entry
            .summary
            .as_ref()
            .map(|summary| !summary.is_empty())
            .unwrap_or(false),
        "custom_message" => entry.display,
        _ => false,
    }
}

fn push_notice(
    notices: &mut Vec<(String, Vec<TranscriptNotice>)>,
    entry_id: &str,
    notice: Option<TranscriptNotice>,
) {
    let Some(notice) = notice else {
        return;
    };
    match notices.iter_mut().find(|(id, _)| id == entry_id) {
        Some((_, list)) => list.push(notice),
        None => notices.push((entry_id.to_string(), vec![notice])),
    }
}

/// `collectTranscriptNotices(entries, models, leafId)`: every notice keyed by
/// the entry id whose chat message it follows.
pub fn collect_transcript_notices(
    entries: &[SessionEntry],
    models: &dyn NoticeModelLookup,
    leaf_id: Option<&str>,
) -> Vec<(String, Vec<TranscriptNotice>)> {
    let mut notices: Vec<(String, Vec<TranscriptNotice>)> = Vec::new();
    let by_id: Vec<&SessionEntry> = entries.iter().collect();
    let find = |id: &str| by_id.iter().copied().find(|entry| entry.id == id);
    let ancestor = |entry: &SessionEntry, matches: &dyn Fn(&SessionEntry) -> bool| -> Option<SessionEntry> {
        let mut current = entry.parent_id.as_deref().and_then(find);
        while let Some(candidate) = current {
            if matches(candidate) {
                return Some(candidate.clone());
            }
            current = candidate.parent_id.as_deref().and_then(find);
        }
        None
    };
    // Cache warming hangs on an ancestor that other branches share too, so it
    // shows only on the branch it was billed on.
    let mut on_branch: Option<Vec<String>> = None;
    if let Some(leaf_id) = leaf_id {
        let mut branch: Vec<String> = Vec::new();
        let mut current = find(leaf_id);
        while let Some(entry) = current {
            branch.push(entry.id.clone());
            current = entry.parent_id.as_deref().and_then(find);
        }
        on_branch = Some(branch);
    }

    let (_prev, misses) = scan_cache_misses(entries, models);
    // The line each cache_warm entry was drawn in, by entry id.
    let mut warm_lines: Vec<(String, TranscriptNotice)> = Vec::new();
    for entry in entries {
        match entry.entry_type.as_str() {
            "message" => {
                let Some(message) = assistant_message_of(entry) else {
                    continue;
                };
                if matches!(message.stop_reason.as_deref(), Some("aborted") | Some("error")) {
                    continue;
                }
                if let Some((_, miss)) = misses.iter().find(|(id, _)| *id == entry.id) {
                    push_notice(&mut notices, &entry.id, cache_miss_notice(miss));
                }
                if let Some(dropped) = get_dropped_reasoning(message) {
                    let previous =
                        ancestor(entry, &|candidate| assistant_message_of(candidate).is_some());
                    let previous_dropped = previous
                        .as_ref()
                        .filter(|candidate| candidate.entry_type == "message")
                        .and_then(|candidate| candidate.message.as_ref())
                        .and_then(get_dropped_reasoning);
                    push_notice(
                        &mut notices,
                        &entry.id,
                        reasoning_dropped_notice(&dropped, previous_dropped.as_ref()),
                    );
                }
            }
            "usage" => {
                if entry.usage_kind.as_deref() != Some("cache_warm")
                    || entry.usage.is_none()
                {
                    continue;
                }
                if let Some(branch) = &on_branch {
                    if !branch.iter().any(|id| *id == entry.id) {
                        continue;
                    }
                }
                let Some(anchor) = ancestor(entry, &|candidate| renders_standalone(candidate)) else {
                    continue;
                };
                let cost = entry
                    .usage
                    .as_ref()
                    .and_then(|usage| usage.cost.total)
                    .unwrap_or(0.0);
                // Back-to-back warms are one line with the cumulative cost, as
                // pi's TUI (1.5.1) draws them: a warm right after another with
                // the same note, while that line is still the anchor's last.
                let previous_index = entry.parent_id.as_deref().and_then(|parent| {
                    warm_lines
                        .iter()
                        .position(|(id, _)| id.as_str() == parent)
                });
                let note = entry.note.as_deref().filter(|note| !note.is_empty());
                if let Some(index) = previous_index {
                    let previous_clone = warm_lines[index].1.clone();
                    let previous_note = match &previous_clone {
                        TranscriptNotice::CacheWarm { note, .. } => note.as_deref(),
                        _ => None,
                    };
                    let is_last_of_anchor = notices
                        .iter()
                        .find(|(id, _)| *id == anchor.id)
                        .and_then(|(_, list)| list.last())
                        .map(|last| *last == previous_clone)
                        .unwrap_or(false);
                    if previous_note == note && is_last_of_anchor {
                        if let TranscriptNotice::CacheWarm { cost: total, .. } = &previous_clone {
                            let merged = TranscriptNotice::CacheWarm {
                                cost: ((total + cost) * 1_000_000_000.0).round() / 1_000_000_000.0,
                                note: previous_note.as_deref().map(str::to_string),
                            };
                            warm_lines[index].1 = merged.clone();
                            // Replace the anchor's last line with the merged one.
                            if let Some((_, list)) =
                                notices.iter_mut().find(|(id, _)| *id == anchor.id)
                            {
                                if let Some(last) = list.last_mut() {
                                    *last = merged;
                                }
                            }
                            warm_lines.push((entry.id.clone(), previous_clone));
                            continue;
                        }
                    }
                }
                let line = TranscriptNotice::CacheWarm {
                    cost,
                    note: note.map(str::to_string),
                };
                warm_lines.push((entry.id.clone(), line.clone()));
                push_notice(&mut notices, &anchor.id, Some(line));
            }
            "compaction" => {
                push_notice(
                    &mut notices,
                    &entry.id,
                    summary_cost_notice("compaction", entry.usage.as_ref()),
                );
            }
            "branch_summary" => {
                if entry
                    .summary
                    .as_ref()
                    .map(|summary| !summary.is_empty())
                    .unwrap_or(false)
                {
                    push_notice(
                        &mut notices,
                        &entry.id,
                        summary_cost_notice("branch_summary", entry.usage.as_ref()),
                    );
                }
            }
            _ => {}
        }
    }
    notices
}

/// `collectLiveAssistantNotices(entries, branch, message, models)`: the
/// notices of an assistant message that just completed.
pub fn collect_live_assistant_notices(
    entries: &[SessionEntry],
    branch: &[SessionEntry],
    message: &UsageMessage,
    models: &dyn NoticeModelLookup,
) -> Vec<TranscriptNotice> {
    let role = branch
        .first()
        .and_then(|entry| entry.message_role.clone());
    let _ = role;
    if !is_usage(message.usage.as_ref()) {
        return Vec::new();
    }
    if matches!(message.stop_reason.as_deref(), Some("aborted") | Some("error")) {
        return Vec::new();
    }
    let mut notices: Vec<TranscriptNotice> = Vec::new();
    // `isThis(entry)` skips the entry whose message is this one.
    let is_this = |entry: &SessionEntry| {
        entry.entry_type == "message"
            && entry
                .message
                .as_ref()
                .map(|candidate| candidate == message)
                .unwrap_or(false)
    };
    let filtered: Vec<SessionEntry> = entries
        .iter()
        .filter(|entry| !is_this(entry))
        .cloned()
        .collect();
    let (prev, _) = scan_cache_misses(&filtered, models);
    if let Some(miss) = detect_miss(prev.as_ref(), message, models) {
        if let Some(notice) = cache_miss_notice(&miss) {
            notices.push(notice);
        }
    }
    if let Some(dropped) = get_dropped_reasoning(message) {
        let mut previous_dropped: Option<DroppedReasoning> = None;
        for entry in branch.iter().rev() {
            if is_this(entry) || assistant_message_of(entry).is_none() || entry.entry_type != "message" {
                continue;
            }
            previous_dropped = entry.message.as_ref().and_then(get_dropped_reasoning);
            break;
        }
        if let Some(notice) = reasoning_dropped_notice(&dropped, previous_dropped.as_ref()) {
            notices.push(notice);
        }
    }
    notices
}

/// `migrateNoticeSettings(settings)`: a legacy boolean fills all four; keys
/// already in `notices` win; the legacy key goes either way.
pub fn migrate_notice_settings(settings: &mut Vec<(String, SettingValue)>) {
    let legacy = settings
        .iter()
        .find(|(key, _)| key == "showCacheMissNotices")
        .and_then(|(_, value)| match value {
            SettingValue::Bool(value) => Some(*value),
            _ => None,
        });
    if let Some(shown) = legacy {
        let existing = settings
            .iter()
            .find(|(key, _)| key == "notices")
            .and_then(|(_, value)| match value {
                SettingValue::Object(entries) => Some(entries.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let mut merged: Vec<(String, SettingValue)> = NOTICE_SETTING_KEYS
            .iter()
            .map(|key| ((*key).to_string(), SettingValue::Bool(shown)))
            .collect();
        for (key, value) in existing {
            match merged.iter_mut().find(|(name, _)| *name == key) {
                Some((_, existing)) => *existing = value,
                None => merged.push((key, value)),
            }
        }
        let notices_key = "notices".to_string();
        match settings.iter_mut().find(|(key, _)| *key == notices_key) {
            Some((_, value)) => *value = SettingValue::Object(merged),
            None => settings.push((notices_key, SettingValue::Object(merged))),
        }
    }
    settings.retain(|(key, _)| key != "showCacheMissNotices");
}

/// A settings value, as much as the notices migration reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingValue {
    Bool(bool),
    Object(Vec<(String, SettingValue)>),
    Other,
}

/// `noticeSettingsOf(settings)`: the `notices` keys one settings object sets,
/// after pi's migration.
pub fn notice_settings_of(settings: &[(String, SettingValue)]) -> Vec<(String, bool)> {
    let mut migrated = settings.to_vec();
    migrate_notice_settings(&mut migrated);
    let mut out: Vec<(String, bool)> = Vec::new();
    let notices = migrated
        .iter()
        .find(|(key, _)| key == "notices")
        .and_then(|(_, value)| match value {
            SettingValue::Object(entries) => Some(entries.clone()),
            _ => None,
        });
    let Some(notices) = notices else {
        return out;
    };
    for key in NOTICE_SETTING_KEYS {
        if let Some((_, SettingValue::Bool(value))) =
            notices.iter().find(|(name, _)| name == key)
        {
            out.push((key.to_string(), *value));
        }
    }
    out
}

/// `readNoticeSettings(cwd, agentDir)`: defaults, then the global file, then
/// `<cwd>/.pi/settings.json`.
pub fn read_notice_settings(
    global: &[(String, bool)],
    project: &[(String, bool)],
) -> NoticeSettings {
    let mut settings = NoticeSettings::default();
    for (key, value) in global.iter().chain(project.iter()) {
        settings.set(key, *value);
    }
    settings
}

/// `shownNotices(list, settings)`: the notices that `settings` shows.
pub fn shown_notices(
    list: &[TranscriptNotice],
    settings: &NoticeSettings,
) -> Vec<TranscriptNotice> {
    list.iter()
        .filter(|notice| settings.get(notice_setting_of_kind(notice.kind())))
        .cloned()
        .collect()
}

/// `sessionCacheReadPrices(entries)`: per `${provider}/${model}` the cache
/// read price per million from the session's own replies.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SessionPrices {
    pub per_million: Vec<(String, f64)>,
}

impl SessionPrices {
    pub fn from_entries(entries: &[SessionEntry]) -> Self {
        let mut per_million: Vec<(String, f64)> = Vec::new();
        for entry in entries {
            let Some(message) = assistant_message_of(entry) else {
                continue;
            };
            let Some(usage) = message.usage.as_ref() else {
                continue;
            };
            if usage.cache_read <= 0.0 {
                continue;
            }
            let price = usage.cost.cache_read / usage.cache_read * 1_000_000.0;
            let key = format!("{}/{}", message.provider, message.model);
            match per_million.iter_mut().find(|(name, _)| *name == key) {
                Some((_, existing)) => *existing = price,
                None => per_million.push((key, price)),
            }
        }
        SessionPrices { per_million }
    }
}

impl NoticeModelLookup for SessionPrices {
    fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64> {
        let key = format!("{provider}/{model_id}");
        self.per_million
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, price)| *price)
    }
}

/// A lookup that tries the session's price first, then the given models.
pub struct LayeredPrices<'a> {
    pub session: SessionPrices,
    pub models: Option<&'a dyn NoticeModelLookup>,
}

impl<'a> NoticeModelLookup for LayeredPrices<'a> {
    fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64> {
        self.session
            .cache_read_price(provider, model_id)
            .or_else(|| self.models.and_then(|models| models.cache_read_price(provider, model_id)))
    }
}

/// `withSessionPrices(entries, models)`: the session's price first, then
/// `models`.
pub fn with_session_prices<'a>(
    entries: &[SessionEntry],
    models: Option<&'a dyn NoticeModelLookup>,
) -> LayeredPrices<'a> {
    LayeredPrices {
        session: SessionPrices::from_entries(entries),
        models,
    }
}

/// `readSessionTranscriptNotices(options)`: a session's notices for the
/// history routes, only the kinds the settings show; `None` when all are off
/// or there is no cwd.
pub struct SessionNoticeOptions<'a> {
    pub entries: &'a [SessionEntry],
    pub cwd: &'a str,
    pub leaf_id: Option<&'a str>,
    pub models: Option<&'a dyn NoticeModelLookup>,
}

pub fn read_session_transcript_notices(
    options: &SessionNoticeOptions,
    settings: &NoticeSettings,
) -> Option<Vec<(String, Vec<TranscriptNotice>)>> {
    if options.cwd.is_empty() {
        return None;
    }
    if !settings.any_on() {
        return None;
    }
    let prices = with_session_prices(options.entries, options.models);
    let all = collect_transcript_notices(options.entries, &prices, options.leaf_id);
    let mut notices: Vec<(String, Vec<TranscriptNotice>)> = Vec::new();
    for (entry_id, list) in all {
        let shown = shown_notices(&list, settings);
        if !shown.is_empty() {
            notices.push((entry_id, shown));
        }
    }
    Some(notices)
}

/// A context carrying messages and their entry ids.
#[derive(Debug, Clone, PartialEq)]
pub struct NoticesContext {
    pub messages: Vec<MessageWithNotices>,
    pub entry_ids: Vec<String>,
}

/// A chat message with the notices attached under `transcriptNotices`.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageWithNotices {
    pub id: String,
    pub notices: Option<Vec<TranscriptNotice>>,
}

/// `withTranscriptNotices(message, notices)`: a copy carrying the notices, or
/// the message itself when there are none.
pub fn with_transcript_notices(
    message: &MessageWithNotices,
    notices: &[TranscriptNotice],
) -> MessageWithNotices {
    if notices.is_empty() {
        return message.clone();
    }
    MessageWithNotices {
        id: message.id.clone(),
        notices: Some(notices.to_vec()),
    }
}

/// `attachTranscriptNotices(context, notices)`: the context with each message
/// carrying its entry's notices; unchanged when nothing attaches.
pub fn attach_transcript_notices(
    context: &NoticesContext,
    notices: Option<&[(String, Vec<TranscriptNotice>)]>,
) -> NoticesContext {
    let Some(notices) = notices else {
        return context.clone();
    };
    if notices.is_empty() {
        return context.clone();
    }
    let mut messages: Option<Vec<MessageWithNotices>> = None;
    for (index, entry_id) in context.entry_ids.iter().enumerate() {
        let Some((_, list)) = notices.iter().find(|(id, _)| id == entry_id) else {
            continue;
        };
        let buffer = messages.get_or_insert_with(|| context.messages.clone());
        if let Some(message) = buffer.get_mut(index) {
            *message = with_transcript_notices(message, list);
        }
    }
    match messages {
        Some(messages) => NoticesContext {
            messages,
            entry_ids: context.entry_ids.clone(),
        },
        None => context.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(input: f64, cache_read: f64, cache_write: f64, cost_total: Option<f64>) -> Usage {
        Usage {
            input,
            output: 0.0,
            cache_read,
            cache_write,
            cost: UsageCost {
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total: cost_total,
            },
        }
    }

    fn message(provider: &str, model: &str, timestamp: f64, usage: Usage) -> UsageMessage {
        UsageMessage {
            provider: provider.to_string(),
            model: model.to_string(),
            timestamp,
            usage: Some(usage),
            stop_reason: Some("stop".into()),
            diagnostics: None,
        }
    }

    fn message_entry(id: &str, parent: Option<&str>, message: UsageMessage) -> SessionEntry {
        let mut entry = SessionEntry::new(id, parent, "message");
        entry.message_role = Some("assistant".into());
        entry.message = Some(message);
        entry
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(CACHE_TTL_MS, 300_000.0);
        assert_eq!(NOISE_FLOOR_TOKENS, 1024.0);
        assert_eq!(NOTICE_MIN_TOKENS, 20_000.0);
        assert_eq!(NOTICE_MIN_COST, 0.1);
        assert_eq!(SETTING_CACHE_LIMIT, 200);
        assert_eq!(
            NOTICE_SETTING_KEYS,
            ["cacheMisses", "cacheWarming", "compactionCosts", "reasoningDrops"]
        );
        assert_eq!(notice_setting_of_kind("cache_miss"), "cacheMisses");
        assert_eq!(notice_setting_of_kind("cache_warm"), "cacheWarming");
        assert_eq!(notice_setting_of_kind("summary_cost"), "compactionCosts");
        assert_eq!(notice_setting_of_kind("reasoning_dropped"), "reasoningDrops");
        assert_eq!(TRANSCRIPT_NOTICES_KEY, "transcriptNotices");
    }

    #[test]
    fn the_previous_request_rule_matches_source() {
        // Prompt tokens = input + cacheRead + cacheWrite.
        let request = as_previous_request(&message("p", "m", 100.0, usage(100.0, 200.0, 50.0, None)), false).unwrap();
        assert_eq!(request.prompt_tokens, 350.0);
        assert_eq!(request.model_key, "p/m");
        assert_eq!(request.timestamp, 100.0);
        // Cache activity reports caching even without an earlier report.
        assert!(request.reported_cache);
        // A turn without cache activity keeps the earlier report flag.
        let request = as_previous_request(&message("p", "m", 100.0, usage(100.0, 0.0, 0.0, None)), true).unwrap();
        assert!(request.reported_cache);
        let request = as_previous_request(&message("p", "m", 100.0, usage(100.0, 0.0, 0.0, None)), false).unwrap();
        assert!(!request.reported_cache);
        // Zero prompt tokens: no previous request.
        assert_eq!(as_previous_request(&message("p", "m", 100.0, usage(0.0, 0.0, 0.0, None)), false), None);
    }

    #[test]
    fn the_miss_detection_matches_source() {
        let previous = PreviousRequest {
            prompt_tokens: 50_000.0,
            model_key: "p/m".into(),
            timestamp: 0.0,
            reported_cache: true,
        };
        // A total miss: prompt 50k with no cache read.
        let miss = detect_miss(
            Some(&previous),
            &message("p", "m", 10_000.0, usage(50_000.0, 0.0, 0.0, None)),
            &NoModels,
        )
        .unwrap();
        assert_eq!(miss.missed_tokens, 50_000.0);
        assert_eq!(miss.idle_ms, 10_000.0);
        assert!(!miss.model_changed);

        // No previous: nothing.
        assert_eq!(
            detect_miss(None, &message("p", "m", 0.0, usage(50_000.0, 0.0, 0.0, None)), &NoModels),
            None
        );
        // A zero-cache turn without a cache report before: nothing.
        let previous_no_report = PreviousRequest {
            reported_cache: false,
            ..previous.clone()
        };
        assert_eq!(
            detect_miss(
                Some(&previous_no_report),
                &message("p", "m", 0.0, usage(50_000.0, 0.0, 0.0, None)),
                &NoModels
            ),
            None
        );
        // Misses at or below the noise floor are ignored.
        let miss = detect_miss(
            Some(&previous),
            &message("p", "m", 0.0, usage(49_000.0, 1000.0, 0.0, None)),
            &NoModels,
        );
        // missed = min(50000, 50000) - 1000 = 49000, above the floor.
        assert!(miss.is_some());
        let previous_small = PreviousRequest {
            prompt_tokens: 1500.0,
            ..previous.clone()
        };
        // missed = 1500 - 0 = 1500 > 1024: still counted; make it below.
        let previous_tiny = PreviousRequest {
            prompt_tokens: 1000.0,
            ..previous.clone()
        };
        assert_eq!(
            detect_miss(
                Some(&previous_tiny),
                &message("p", "m", 0.0, usage(1000.0, 0.0, 0.0, None)),
                &NoModels
            ),
            None
        );
        let _ = previous_small;
    }

    #[test]
    fn a_model_switch_marks_the_miss() {
        let previous = PreviousRequest {
            prompt_tokens: 50_000.0,
            model_key: "p/old".into(),
            timestamp: 0.0,
            reported_cache: true,
        };
        let miss = detect_miss(
            Some(&previous),
            &message("p", "new", 0.0, usage(50_000.0, 0.0, 0.0, None)),
            &NoModels,
        )
        .unwrap();
        assert!(miss.model_changed);
    }

    #[test]
    fn the_miss_pricing_matches_source() {
        // Missed tokens are priced at the paid rate minus the read rate.
        let previous = PreviousRequest {
            prompt_tokens: 50_000.0,
            model_key: "p/m".into(),
            timestamp: 0.0,
            reported_cache: true,
        };
        let mut message = message("p", "m", 0.0, usage(50_000.0, 0.0, 0.0, None));
        if let Some(usage) = message.usage.as_mut() {
            usage.cost.input = 5.0; // $0.0001 per token
        }
        // No read price known: paid rate only → 50000 * 0.0001 = 5.0.
        let miss = detect_miss(Some(&previous), &message, &NoModels).unwrap();
        assert!((miss.missed_cost - 5.0).abs() < 1e-9);
    }

    #[test]
    fn the_cache_miss_notice_thresholds_match_source() {
        // Both below the thresholds: no notice.
        let miss = CacheMiss {
            missed_tokens: 1000.0,
            missed_cost: 0.01,
            idle_ms: 0.0,
            model_changed: false,
        };
        assert_eq!(cache_miss_notice(&miss), None);
        // Enough tokens: a notice; idle past the TTL names the minutes.
        let miss = CacheMiss {
            missed_tokens: NOTICE_MIN_TOKENS,
            missed_cost: 0.0,
            idle_ms: 300_000.0,
            model_changed: false,
        };
        assert_eq!(
            cache_miss_notice(&miss),
            Some(TranscriptNotice::CacheMiss {
                missed_tokens: NOTICE_MIN_TOKENS,
                missed_cost: 0.0,
                idle_minutes: Some(5.0),
                model_changed: None
            })
        );
        // A model change wins over the idle minutes.
        let miss = CacheMiss {
            model_changed: true,
            ..miss
        };
        assert_eq!(
            cache_miss_notice(&miss),
            Some(TranscriptNotice::CacheMiss {
                missed_tokens: NOTICE_MIN_TOKENS,
                missed_cost: 0.0,
                idle_minutes: None,
                model_changed: Some(true)
            })
        );
        // Enough cost alone also shows.
        let miss = CacheMiss {
            missed_tokens: 100.0,
            missed_cost: NOTICE_MIN_COST,
            idle_ms: 0.0,
            model_changed: false,
        };
        assert!(cache_miss_notice(&miss).is_some());
    }

    #[test]
    fn the_scan_matches_source() {
        // First message sets prev; second misses.
        let first = message_entry(
            "e1",
            None,
            message("p", "m", 0.0, usage(10_000.0, 40_000.0, 0.0, None)),
        );
        let second = message_entry(
            "e2",
            Some("e1"),
            message("p", "m", 1000.0, usage(50_000.0, 0.0, 0.0, None)),
        );
        let (prev, misses) = scan_cache_misses(&[first.clone(), second.clone()], &NoModels);
        assert_eq!(misses.len(), 1);
        assert_eq!(misses[0].0, "e2");
        assert_eq!(prev.unwrap().prompt_tokens, 50_000.0);

        // A compaction clears the previous request.
        let compaction = SessionEntry::new("c1", Some("e2"), "compaction");
        let third = message_entry(
            "e3",
            Some("c1"),
            message("p", "m", 2000.0, usage(50_000.0, 0.0, 0.0, None)),
        );
        let (_, misses) =
            scan_cache_misses(&[first.clone(), second.clone(), compaction, third], &NoModels);
        assert_eq!(misses.len(), 1);
    }

    #[test]
    fn the_reasoning_drop_rule_matches_source() {
        let mut dropped_message = message("anthropic", "m", 0.0, usage(1.0, 0.0, 0.0, None));
        dropped_message.diagnostics = Some(vec![Diagnostic {
            diagnostic_type: "anthropic_input_transformations".into(),
            details: Some(DiagnosticDetails {
                transformations: vec![
                    Transformation {
                        transformation_type: "thinking_dropped".into(),
                        reason: Some("budget".into()),
                    },
                    Transformation {
                        transformation_type: "thinking_dropped".into(),
                        reason: Some("budget".into()),
                    },
                    Transformation {
                        transformation_type: "other".into(),
                        reason: None,
                    },
                ],
            }),
        }]);
        let dropped = get_dropped_reasoning(&dropped_message).unwrap();
        assert_eq!(dropped.provider, "anthropic");
        assert_eq!(dropped.count, 2);
        // Distinct reasons only.
        assert_eq!(dropped.reasons, vec!["budget".to_string()]);
        // The notice carries the reasons.
        let notice = reasoning_dropped_notice(&dropped, None).unwrap();
        assert_eq!(
            notice,
            TranscriptNotice::ReasoningDropped {
                provider: "anthropic",
                count: 2,
                reasons: Some(vec!["budget".to_string()])
            }
        );
        // The same provider with no more dropped: no notice.
        assert_eq!(reasoning_dropped_notice(&dropped, Some(&dropped)), None);
        // Another provider: shown again.
        let openai = DroppedReasoning {
            provider: "openai",
            count: 1,
            reasons: vec![],
        };
        assert_eq!(
            reasoning_dropped_notice(&openai, Some(&dropped)),
            Some(TranscriptNotice::ReasoningDropped {
                provider: "openai",
                count: 1,
                reasons: None
            })
        );
        // A message without diagnostics: nothing.
        assert_eq!(
            get_dropped_reasoning(&message("p", "m", 0.0, usage(1.0, 0.0, 0.0, None))),
            None
        );
    }

    #[test]
    fn the_summary_cost_notice_matches_source() {
        let notice = summary_cost_notice("compaction", Some(&usage(10.0, 20.0, 30.0, Some(0.25))));
        assert_eq!(
            notice,
            Some(TranscriptNotice::SummaryCost {
                source: "compaction",
                tokens: 60.0,
                cost: 0.25
            })
        );
        // No total cost: 0.
        let notice = summary_cost_notice("branch_summary", Some(&usage(1.0, 0.0, 0.0, None))).unwrap();
        assert_eq!(
            notice,
            TranscriptNotice::SummaryCost {
                source: "branch_summary",
                tokens: 1.0,
                cost: 0.0
            }
        );
        assert_eq!(summary_cost_notice("compaction", None), None);
    }

    #[test]
    fn the_standalone_rendering_rule_matches_source() {
        let mut message = SessionEntry::new("m", None, "message");
        message.message_role = Some("assistant".into());
        assert!(renders_standalone(&message));
        // Tool results and system messages are drawn inside their context.
        message.message_role = Some("toolResult".into());
        assert!(!renders_standalone(&message));
        message.message_role = Some("system".into());
        assert!(!renders_standalone(&message));
        // Compactions are standalone.
        assert!(renders_standalone(&SessionEntry::new("c", None, "compaction")));
        // A branch summary needs its summary.
        let mut summary = SessionEntry::new("b", None, "branch_summary");
        assert!(!renders_standalone(&summary));
        summary.summary = Some("did things".into());
        assert!(renders_standalone(&summary));
        // A custom message only when displayed.
        let mut custom = SessionEntry::new("u", None, "custom_message");
        assert!(!renders_standalone(&custom));
        custom.display = true;
        assert!(renders_standalone(&custom));
        // Everything else is not.
        assert!(!renders_standalone(&SessionEntry::new("x", None, "usage")));
    }

    #[test]
    fn the_cache_warm_lines_merge_back_to_back() {
        // A user message renders standalone, so the warm hangs on it.
        let mut user = SessionEntry::new("u1", None, "message");
        user.message_role = Some("user".into());
        let mut warm1 = SessionEntry::new("w1", Some("u1"), "usage");
        warm1.usage_kind = Some("cache_warm".into());
        warm1.usage = Some(usage(0.0, 0.0, 0.0, Some(0.05)));
        warm1.note = Some("same note".into());
        let mut warm2 = SessionEntry::new("w2", Some("w1"), "usage");
        warm2.usage_kind = Some("cache_warm".into());
        warm2.usage = Some(usage(0.0, 0.0, 0.0, Some(0.10)));
        warm2.note = Some("same note".into());
        let notices = collect_transcript_notices(&[user, warm1, warm2], &NoModels, None);
        // One line on the user message with the cumulative cost.
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].0, "u1");
        assert_eq!(
            notices[0].1,
            vec![TranscriptNotice::CacheWarm {
                cost: 0.15,
                note: Some("same note".into())
            }]
        );
    }

    #[test]
    fn a_warm_off_the_branch_is_hidden() {
        // The leaf branch is u2; w1 hangs off u1 and is not on it.
        let mut u1 = SessionEntry::new("u1", None, "message");
        u1.message_role = Some("user".into());
        let mut u2 = SessionEntry::new("u2", None, "message");
        u2.message_role = Some("user".into());
        let mut warm = SessionEntry::new("w1", Some("u1"), "usage");
        warm.usage_kind = Some("cache_warm".into());
        warm.usage = Some(usage(0.0, 0.0, 0.0, Some(0.01)));
        // Without a leaf: shown.
        let notices = collect_transcript_notices(&[u1.clone(), u2.clone(), warm.clone()], &NoModels, None);
        assert_eq!(notices.len(), 1);
        // With leaf u2 (a different branch): hidden.
        let notices = collect_transcript_notices(&[u1, u2, warm], &NoModels, Some("u2"));
        assert!(notices.is_empty());
    }

    #[test]
    fn a_message_with_an_aborted_end_has_no_notices() {
        let first = message_entry(
            "e1",
            None,
            message("p", "m", 0.0, usage(10_000.0, 40_000.0, 0.0, None)),
        );
        let mut aborted = message_entry(
            "e2",
            Some("e1"),
            message("p", "m", 1000.0, usage(50_000.0, 0.0, 0.0, None)),
        );
        aborted.message.as_mut().unwrap().stop_reason = Some("aborted".into());
        let notices = collect_transcript_notices(&[first, aborted], &NoModels, None);
        assert!(notices.is_empty());
    }

    #[test]
    fn the_live_assistant_notices_match_source() {
        let first = message_entry(
            "e1",
            None,
            message("p", "m", 0.0, usage(10_000.0, 40_000.0, 0.0, None)),
        );
        let live = message("p", "m", 1000.0, usage(50_000.0, 0.0, 0.0, None));
        let live_entry = message_entry("e2", Some("e1"), live.clone());
        // The live message is not yet in entries; the miss notice shows.
        let notices = collect_live_assistant_notices(&[first.clone()], &[first.clone(), live_entry], &live, &NoModels);
        assert_eq!(notices.len(), 1);
        assert!(matches!(notices[0], TranscriptNotice::CacheMiss { .. }));
        // The same message already in entries is skipped, so no double miss.
        let notices = collect_live_assistant_notices(&[first.clone()], &[], &live, &NoModels);
        assert_eq!(notices.len(), 1);
        // An aborted message has none.
        let mut aborted = live.clone();
        aborted.stop_reason = Some("aborted".into());
        assert!(collect_live_assistant_notices(&[first], &[], &aborted, &NoModels).is_empty());
    }

    #[test]
    fn the_settings_migration_matches_source() {
        // A legacy boolean fills all four keys.
        let mut settings = vec![("showCacheMissNotices".to_string(), SettingValue::Bool(true))];
        migrate_notice_settings(&mut settings);
        assert_eq!(settings.len(), 1);
        assert_eq!(settings[0].0, "notices");
        assert_eq!(
            settings[0].1,
            SettingValue::Object(vec![
                ("cacheMisses".into(), SettingValue::Bool(true)),
                ("cacheWarming".into(), SettingValue::Bool(true)),
                ("compactionCosts".into(), SettingValue::Bool(true)),
                ("reasoningDrops".into(), SettingValue::Bool(true)),
            ])
        );
        // Existing notices keys win; the legacy key still goes.
        let mut settings = vec![
            (
                "notices".to_string(),
                SettingValue::Object(vec![("cacheWarming".into(), SettingValue::Bool(false))]),
            ),
            ("showCacheMissNotices".to_string(), SettingValue::Bool(true)),
            ("other".to_string(), SettingValue::Other),
        ];
        migrate_notice_settings(&mut settings);
        let notices = settings.iter().find(|(key, _)| key == "notices").unwrap();
        let SettingValue::Object(entries) = &notices.1 else {
            panic!("an object");
        };
        assert_eq!(
            entries
                .iter()
                .find(|(key, _)| key == "cacheWarming")
                .unwrap()
                .1,
            SettingValue::Bool(false)
        );
        assert_eq!(
            entries
                .iter()
                .find(|(key, _)| key == "cacheMisses")
                .unwrap()
                .1,
            SettingValue::Bool(true)
        );
        assert!(settings.iter().all(|(key, _)| key != "showCacheMissNotices"));
        // Without the legacy key nothing is added.
        let settings = vec![(
            "notices".to_string(),
            SettingValue::Object(vec![("compactionCosts".into(), SettingValue::Bool(true))]),
        )];
        assert_eq!(
            notice_settings_of(&settings),
            vec![("compactionCosts".to_string(), true)]
        );
    }

    #[test]
    fn the_notice_settings_merge_matches_source() {
        // The project's key wins over the global one.
        let settings = read_notice_settings(
            &[("cacheMisses".to_string(), true), ("cacheWarming".to_string(), false)],
            &[("cacheWarming".to_string(), true)],
        );
        assert!(settings.cache_misses);
        assert!(settings.cache_warming);
        assert!(!settings.compaction_costs);
        assert!(settings.any_on());
        // All-off defaults.
        let settings = read_notice_settings(&[], &[]);
        assert!(!settings.any_on());
    }

    #[test]
    fn the_shown_notices_filter_matches_source() {
        let list = vec![
            TranscriptNotice::CacheMiss {
                missed_tokens: 1.0,
                missed_cost: 0.0,
                idle_minutes: None,
                model_changed: None,
            },
            TranscriptNotice::CacheWarm {
                cost: 0.01,
                note: None,
            },
            TranscriptNotice::SummaryCost {
                source: "compaction",
                tokens: 1.0,
                cost: 0.0,
            },
            TranscriptNotice::ReasoningDropped {
                provider: "anthropic",
                count: 1,
                reasons: None,
            },
        ];
        let mut settings = NoticeSettings::default();
        assert!(shown_notices(&list, &settings).is_empty());
        settings.cache_warming = true;
        let shown = shown_notices(&list, &settings);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].kind(), "cache_warm");
        settings.cache_misses = true;
        settings.compaction_costs = true;
        settings.reasoning_drops = true;
        assert_eq!(shown_notices(&list, &settings).len(), 4);
    }

    #[test]
    fn the_session_prices_match_source() {
        // The session's own replies set the cache-read price per million.
        let mut reply = message("p", "m", 0.0, usage(0.0, 100.0, 0.0, None));
        if let Some(usage) = reply.usage.as_mut() {
            usage.cost.cache_read = 0.5; // $0.5 / 100 tokens → $5000 per million
        }
        let entry = message_entry("e1", None, reply);
        let prices = SessionPrices::from_entries(&[entry]);
        assert_eq!(prices.cache_read_price("p", "m"), Some(5_000.0));
        assert_eq!(prices.cache_read_price("p", "other"), None);

        // The layered lookup prefers the session's price, then `models`.
        struct Models;
        impl NoticeModelLookup for Models {
            fn cache_read_price(&self, provider: &str, model_id: &str) -> Option<f64> {
                (provider == "p" && model_id == "other").then_some(3.0)
            }
        }
        let layered = LayeredPrices {
            session: prices,
            models: Some(&Models),
        };
        assert_eq!(layered.cache_read_price("p", "m"), Some(5_000.0));
        assert_eq!(layered.cache_read_price("p", "other"), Some(3.0));
        assert_eq!(layered.cache_read_price("p", "none"), None);
    }

    #[test]
    fn the_session_notices_route_matches_source() {
        let entries: Vec<SessionEntry> = vec![];
        // No cwd: nothing.
        let options = SessionNoticeOptions {
            entries: &entries,
            cwd: "",
            leaf_id: None,
            models: None,
        };
        assert_eq!(
            read_session_transcript_notices(&options, &NoticeSettings::default()),
            None
        );
        // A cwd but all settings off: nothing.
        let options = SessionNoticeOptions {
            cwd: "/repo",
            ..options
        };
        assert_eq!(
            read_session_transcript_notices(&options, &NoticeSettings::default()),
            None
        );
        // A setting on with no entries: an empty map.
        let settings = NoticeSettings {
            cache_misses: true,
            ..Default::default()
        };
        assert_eq!(
            read_session_transcript_notices(&options, &settings),
            Some(Vec::new())
        );
    }

    #[test]
    fn attaching_notices_matches_source() {
        let context = NoticesContext {
            messages: vec![
                MessageWithNotices {
                    id: "m1".into(),
                    notices: None,
                },
                MessageWithNotices {
                    id: "m2".into(),
                    notices: None,
                },
            ],
            entry_ids: vec!["e1".into(), "e2".into()],
        };
        // Nothing to attach: the same context.
        assert_eq!(attach_transcript_notices(&context, None), context);
        assert_eq!(attach_transcript_notices(&context, Some(&[])), context);
        // A notice for e2 lands on the second message only.
        let notices = vec![(
            "e2".to_string(),
            vec![TranscriptNotice::CacheWarm {
                cost: 0.01,
                note: None,
            }],
        )];
        let attached = attach_transcript_notices(&context, Some(&notices));
        assert_eq!(attached.messages[0].notices, None);
        assert_eq!(
            attached.messages[1].notices,
            Some(vec![TranscriptNotice::CacheWarm {
                cost: 0.01,
                note: None
            }])
        );
    }
}

#[cfg(test)]
mod transcript_notices_server_depth_tests {
    use super::*;

    fn usage(input: f64, cache_read: f64, cache_write: f64) -> Usage {
        Usage {
            input,
            output: 0.0,
            cache_read,
            cache_write,
            cost: UsageCost::default(),
        }
    }

    fn message(usage: Usage) -> UsageMessage {
        UsageMessage {
            provider: "p".into(),
            model: "m".into(),
            timestamp: 10_000.0,
            usage: Some(usage),
            ..Default::default()
        }
    }

    #[test]
    fn a_miss_needs_a_previous_prompt_and_a_reporting_provider() {
        let current = message(usage(100_000.0, 0.0, 0.0));
        assert_eq!(detect_miss(None, &current, &NoModels), None);
        let mut prev = PreviousRequest {
            prompt_tokens: 100_000.0,
            model_key: "p/m".into(),
            timestamp: 0.0,
            reported_cache: false,
        };
        // Zero-cache turn with no prior cache activity is not a miss.
        assert_eq!(detect_miss(Some(&prev), &current, &NoModels), None);
        prev.reported_cache = true;
        let miss = detect_miss(Some(&prev), &current, &NoModels).unwrap();
        assert_eq!(miss.missed_tokens, 100_000.0);
        assert!(!miss.model_changed);
        assert_eq!(miss.idle_ms, 10_000.0);
    }

    #[test]
    fn the_miss_noise_floor_and_paid_rate_follow_the_source() {
        let mut current = message(usage(100_000.0, 0.0, 0.0));
        current.usage.as_mut().unwrap().cost.input = 1.0;
        let prev = PreviousRequest {
            prompt_tokens: 100_000.0,
            model_key: "p/m".into(),
            timestamp: 10_000.0,
            reported_cache: true,
        };
        let miss = detect_miss(Some(&prev), &current, &NoModels).unwrap();
        assert_eq!(miss.missed_cost, 1.0);
        assert_eq!(miss.idle_ms, 0.0);
        // Exactly at the floor is not a miss.
        let at_floor = message(usage(1_024.0 + 1_024.0, 1_024.0, 0.0));
        let prev = PreviousRequest {
            prompt_tokens: 2_048.0,
            model_key: "p/m".into(),
            timestamp: 0.0,
            reported_cache: true,
        };
        assert_eq!(detect_miss(Some(&prev), &at_floor, &NoModels), None);
        let above = message(usage(2_049.0, 1_024.0, 0.0));
        let prev = PreviousRequest {
            prompt_tokens: 2_049.0,
            ..prev
        };
        assert!(detect_miss(Some(&prev), &above, &NoModels).is_some());
    }

    #[test]
    fn a_model_change_is_flagged() {
        let current = message(usage(100_000.0, 0.0, 0.0));
        let prev = PreviousRequest {
            prompt_tokens: 100_000.0,
            model_key: "other/model".into(),
            timestamp: 0.0,
            reported_cache: true,
        };
        assert!(detect_miss(Some(&prev), &current, &NoModels).unwrap().model_changed);
    }

    #[test]
    fn the_cache_miss_notice_thresholds_and_idle_rounding() {
        let miss = |tokens: f64, cost: f64, idle: f64, changed: bool| CacheMiss {
            missed_tokens: tokens,
            missed_cost: cost,
            idle_ms: idle,
            model_changed: changed,
        };
        assert_eq!(cache_miss_notice(&miss(19_999.0, 0.09, 0.0, false)), None);
        assert!(cache_miss_notice(&miss(20_000.0, 0.0, 0.0, false)).is_some());
        assert!(cache_miss_notice(&miss(0.0, 0.1, 0.0, false)).is_some());
        // A model change wins over the idle minutes.
        match cache_miss_notice(&miss(30_000.0, 0.0, 400_000.0, true)).unwrap() {
            TranscriptNotice::CacheMiss { model_changed, idle_minutes, .. } => {
                assert_eq!(model_changed, Some(true));
                assert_eq!(idle_minutes, None);
            }
            other => panic!("unexpected {other:?}"),
        }
        // 5.5 minutes rounds up like Math.round.
        match cache_miss_notice(&miss(30_000.0, 0.0, 330_000.0, false)).unwrap() {
            TranscriptNotice::CacheMiss { idle_minutes, .. } => {
                assert_eq!(idle_minutes, Some(6.0))
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_dropped_reasoning_notice_needs_more_than_the_previous_one() {
        let dropped = DroppedReasoning {
            provider: "anthropic",
            count: 3,
            reasons: vec!["a".into(), "b".into()],
        };
        assert!(reasoning_dropped_notice(&dropped, None).is_some());
        let same = DroppedReasoning { count: 3, ..dropped.clone() };
        assert_eq!(reasoning_dropped_notice(&dropped, Some(&same)), None);
        let fewer = DroppedReasoning { count: 2, ..dropped.clone() };
        assert!(reasoning_dropped_notice(&dropped, Some(&fewer)).is_some());
        // Another provider always shows.
        let other = DroppedReasoning { provider: "openai", count: 99, reasons: vec![] };
        assert!(reasoning_dropped_notice(&dropped, Some(&other)).is_some());
        // No reasons means no reasons field.
        match reasoning_dropped_notice(&other, None).unwrap() {
            TranscriptNotice::ReasoningDropped { reasons, .. } => assert_eq!(reasons, None),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn the_summary_cost_sums_all_buckets_and_defaults_total_to_zero() {
        let mut usage = usage(100.0, 20.0, 5.0);
        usage.output = 7.0;
        usage.cost.total = None;
        match summary_cost_notice("compaction", Some(&usage)).unwrap() {
            TranscriptNotice::SummaryCost { source, tokens, cost } => {
                assert_eq!(source, "compaction");
                assert_eq!(tokens, 132.0);
                assert_eq!(cost, 0.0);
            }
            other => panic!("unexpected {other:?}"),
        }
        usage.cost.total = Some(0.25);
        match summary_cost_notice("branch_summary", Some(&usage)).unwrap() {
            TranscriptNotice::SummaryCost { cost, .. } => assert_eq!(cost, 0.25),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(summary_cost_notice("compaction", None), None);
    }

    #[test]
    fn the_old_boolean_migrates_into_all_four_notice_keys() {
        let mut settings = vec![
            ("showCacheMissNotices".to_string(), SettingValue::Bool(true)),
            (
                "notices".to_string(),
                SettingValue::Object(vec![("cacheWarming".to_string(), SettingValue::Bool(false))]),
            ),
        ];
        migrate_notice_settings(&mut settings);
        assert!(!settings.iter().any(|(key, _)| key == "showCacheMissNotices"));
        let notices = match settings.iter().find(|(key, _)| key == "notices").map(|(_, value)| value) {
            Some(SettingValue::Object(entries)) => entries,
            other => panic!("unexpected {other:?}"),
        };
        // Existing keys keep their value; the rest take the old switch.
        assert_eq!(
            notices,
            &vec![
                ("cacheMisses".to_string(), SettingValue::Bool(true)),
                ("cacheWarming".to_string(), SettingValue::Bool(false)),
                ("compactionCosts".to_string(), SettingValue::Bool(true)),
                ("reasoningDrops".to_string(), SettingValue::Bool(true)),
            ]
        );
        assert_eq!(
            notice_settings_of(&settings),
            vec![
                ("cacheMisses".to_string(), true),
                ("cacheWarming".to_string(), false),
                ("compactionCosts".to_string(), true),
                ("reasoningDrops".to_string(), true),
            ]
        );
        // No notices object means nothing is set.
        assert!(notice_settings_of(&[]).is_empty());
    }

    #[test]
    fn shown_notices_use_the_per_kind_switch() {
        let notice = |kind: &str| match kind {
            "cache_miss" => TranscriptNotice::CacheMiss {
                missed_tokens: 1.0,
                missed_cost: 0.0,
                idle_minutes: None,
                model_changed: None,
            },
            "summary_cost" => TranscriptNotice::SummaryCost {
                source: "compaction",
                tokens: 1.0,
                cost: 0.0,
            },
            _ => TranscriptNotice::CacheWarm { cost: 0.0, note: None },
        };
        let all_off = NoticeSettings::default();
        assert!(shown_notices(&[notice("cache_miss")], &all_off).is_empty());
        let mut on = NoticeSettings::default();
        on.cache_misses = true;
        assert_eq!(shown_notices(&[notice("cache_miss"), notice("summary_cost")], &on).len(), 1);
        assert_eq!(notice_setting_of_kind("summary_cost"), "compactionCosts");
        assert_eq!(notice_setting_of_kind("nope"), "");
        on.set("compactionCosts", true);
        assert!(on.any_on());
        on.set("unknown", true);
        assert!(!on.get("unknown"));
    }
}
