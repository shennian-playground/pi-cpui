//! Translated from pi-web `lib/provider-usage.ts`: the quota each usage endpoint reports, read into
//! one report per provider for the usage panel.
//!
//! Query formats follow @narumitw/pi-usage (MIT, Copyright (c) 2026 narumiruna), but this module
//! deliberately has no runtime dependency on that extension.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::model_discovery::parse_url;

pub use crate::lib::provider_usage_ids::{is_provider_usage_id, PROVIDER_USAGE_IDS};

pub const MODULE: &str = "lib/provider-usage.ts";

/// `ENDPOINTS`: the usage endpoint of each provider.
pub const ENDPOINTS: [(&str, &str); 10] = [
    ("openai-codex", "https://chatgpt.com/backend-api/wham/usage"),
    ("deepseek", "https://api.deepseek.com/user/balance"),
    ("openrouter", "https://openrouter.ai/api/v1/key"),
    ("moonshotai", "https://api.moonshot.ai/v1/users/me/balance"),
    (
        "moonshotai-cn",
        "https://api.moonshot.cn/v1/users/me/balance",
    ),
    ("minimax", "https://api.minimax.io"),
    ("minimax-cn", "https://api.minimaxi.com"),
    (
        "vercel-ai-gateway",
        "https://ai-gateway.vercel.sh/v1/credits",
    ),
    ("opencode-go", "https://opencode.ai/zen/go/v1/usage"),
    ("kimi-coding", "https://api.kimi.com/coding/v1/usages"),
];

/// `PROVIDER_NAMES`: how each provider is shown.
pub const PROVIDER_NAMES: [(&str, &str); 10] = [
    ("openai-codex", "OpenAI Codex"),
    ("deepseek", "DeepSeek"),
    ("openrouter", "OpenRouter"),
    ("moonshotai", "Moonshot AI"),
    ("moonshotai-cn", "Moonshot AI CN"),
    ("minimax", "MiniMax"),
    ("minimax-cn", "MiniMax CN"),
    ("vercel-ai-gateway", "Vercel AI Gateway"),
    ("opencode-go", "OpenCode Go"),
    ("kimi-coding", "Kimi For Coding"),
];

/// `CURRENCY`: the currency each provider's balances are in.
pub const CURRENCY: [(&str, &str); 4] = [
    ("moonshotai", "USD"),
    ("moonshotai-cn", "CNY"),
    ("minimax", "USD"),
    ("minimax-cn", "CNY"),
];

/// `KIMI_TIME_UNIT_SECONDS`: the seconds each of Kimi's time units stands for.
pub const KIMI_TIME_UNIT_SECONDS: [(&str, f64); 4] = [
    ("TIME_UNIT_SECOND", 1.0),
    ("TIME_UNIT_MINUTE", 60.0),
    ("TIME_UNIT_HOUR", 3_600.0),
    ("TIME_UNIT_DAY", 86_400.0),
];

/// The most a usage response may be.
pub const USAGE_RESPONSE_MAX_BYTES: usize = 65_536;

/// `fetchJson()`'s timeout.
pub const USAGE_FETCH_TIMEOUT_MS: u64 = 15_000;

/// `UsageUnit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageUnit {
    Percent,
    Currency,
    Count,
}

impl UsageUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Percent => "percent",
            Self::Currency => "currency",
            Self::Count => "count",
        }
    }
}

/// `UsageBucket`: one quota window or balance.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageBucket {
    pub id: String,
    pub label: String,
    pub group_label: Option<String>,
    pub used: Option<f64>,
    pub remaining: Option<f64>,
    pub limit: Option<f64>,
    pub unit: UsageUnit,
    pub currency: Option<String>,
    pub window_minutes: Option<f64>,
    pub resets_at: Option<f64>,
    pub period: Option<String>,
}

impl Default for UsageUnit {
    fn default() -> Self {
        Self::Count
    }
}

/// `UsageMetric`'s `value`: a number, or text such as `Unlimited`.
#[derive(Clone, Debug, PartialEq)]
pub enum UsageMetricValue {
    Number(f64),
    Text(String),
}

/// `UsageMetric`.
#[derive(Clone, Debug, PartialEq)]
pub struct UsageMetric {
    pub id: String,
    pub label: String,
    pub value: UsageMetricValue,
    pub unit: Option<UsageUnit>,
    pub currency: Option<String>,
}

/// `UsageReport`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageReport {
    pub provider_id: String,
    pub provider_name: String,
    pub captured_at: f64,
    pub buckets: Vec<UsageBucket>,
    pub metrics: Vec<UsageMetric>,
    pub notes: Option<Vec<String>>,
}

/// `ProviderUsageResult`.
#[derive(Clone, Debug, PartialEq)]
pub enum ProviderUsageResult {
    Ready {
        provider_id: String,
        report: UsageReport,
    },
    AuthUnavailable {
        provider_id: String,
        message: String,
    },
    QueryFailed {
        provider_id: String,
        message: String,
    },
}

impl ProviderUsageResult {
    pub fn provider_id(&self) -> &str {
        match self {
            Self::Ready { provider_id, .. }
            | Self::AuthUnavailable { provider_id, .. }
            | Self::QueryFailed { provider_id, .. } => provider_id,
        }
    }

    pub fn status(&self) -> &'static str {
        match self {
            Self::Ready { .. } => "ready",
            Self::AuthUnavailable { .. } => "auth-unavailable",
            Self::QueryFailed { .. } => "query-failed",
        }
    }

    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Ready { .. } => None,
            Self::AuthUnavailable { message, .. } | Self::QueryFailed { message, .. } => {
                Some(message)
            }
        }
    }
}

/// `ENDPOINTS[providerId]`.
pub fn endpoint_of(provider_id: &str) -> Option<&'static str> {
    ENDPOINTS
        .iter()
        .find(|(id, _)| *id == provider_id)
        .map(|(_, endpoint)| *endpoint)
}

/// `PROVIDER_NAMES[providerId]`.
pub fn provider_name_of(provider_id: &str) -> &str {
    PROVIDER_NAMES
        .iter()
        .find(|(id, _)| *id == provider_id)
        .map(|(_, name)| *name)
        .unwrap_or(provider_id)
}

/// `CURRENCY[providerId]`.
fn currency_of(provider_id: &str) -> Option<String> {
    CURRENCY
        .iter()
        .find(|(id, _)| *id == provider_id)
        .map(|(_, currency)| (*currency).to_string())
}

/// `new URL(value).origin`: the scheme and authority, without user information.
pub fn origin_of(value: &str) -> Option<String> {
    let url = parse_url(value)?;
    let (scheme, authority) = url.base.split_once("://")?;
    let authority = match authority.rfind('@') {
        Some(index) => &authority[index + 1..],
        None => authority,
    };
    let authority = authority.trim_end_matches(':');
    if authority.is_empty() {
        None
    } else {
        Some(format!("{scheme}://{authority}"))
    }
}

/// `isOfficialProviderUsageOrigin()`: the base URL is the provider's own endpoint origin.
pub fn is_official_provider_usage_origin(provider_id: &str, base_url: Option<&str>) -> bool {
    let Some(base_url) = base_url else {
        return false;
    };
    let Some(endpoint) = endpoint_of(provider_id) else {
        return false;
    };
    match (origin_of(base_url), origin_of(endpoint)) {
        (Some(base), Some(endpoint)) => base == endpoint,
        _ => false,
    }
}

/// The provider as the runtime describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageProvider {
    /// `provider.baseUrl`.
    pub base_url: Option<String>,
    /// `provider.getModels()[0]?.baseUrl`.
    pub first_model_base_url: Option<String>,
}

/// The credentials `runtime.getAuth(providerId)` resolved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageAuth {
    pub api_key: Option<String>,
    /// `auth.headers`, whose `null` values are dropped.
    pub headers: Vec<(String, Option<String>)>,
    pub base_url: Option<String>,
}

/// A usage endpoint's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageHttpResponse {
    pub ok: bool,
    pub status: u16,
    pub body: String,
}

/// The `ModelRuntime` and `fetch()` half of the usage query.
///
/// TODO(untranslated): `ModelRuntime.create({ refreshOnCreate: false })`, `getProvider()`,
/// `getAuth()`, `fetch()` with `AbortSignal.timeout()`, `Date.now()` and `JSON.parse()` are pi's SDK,
/// the network and the JavaScript runtime; the crate has none of them. A host supplies them.
pub trait ProviderUsageHost {
    /// `runtime.getProvider(providerId)`, `None` when pi does not know the provider.
    fn provider(&self, provider_id: &str) -> Option<UsageProvider>;
    /// `runtime.getAuth(providerId)`: `Err` when it throws, `Ok(None)` when it resolves nothing.
    fn auth(&self, provider_id: &str) -> Result<Option<UsageAuth>, String>;
    /// `Date.now()`.
    fn now_ms(&self) -> f64;
    /// `fetch(endpoint, { headers, redirect: "error", signal })` and `response.text()`.
    fn fetch(
        &self,
        url: &str,
        headers: &[(String, String)],
        timeout_ms: u64,
    ) -> Result<UsageHttpResponse, String>;
    /// `JSON.parse(body)`.
    fn parse(&self, body: &str) -> Result<ConfigValue, String>;
}

/// `queryProviderUsage()`: the provider's usage, or why it cannot be read.
pub fn query_provider_usage(
    provider_id: &str,
    host: &dyn ProviderUsageHost,
) -> ProviderUsageResult {
    let query_failed = || ProviderUsageResult::QueryFailed {
        provider_id: provider_id.to_string(),
        message: "The provider usage query failed.".to_string(),
    };
    let Some(provider) = host.provider(provider_id) else {
        return query_failed();
    };
    // Catalog providers such as opencode-go carry their base URL per model rather than on the
    // provider, so fall back to the first model before rejecting a non-official origin.
    let base_url = provider
        .base_url
        .clone()
        .or_else(|| provider.first_model_base_url.clone());
    if !is_official_provider_usage_origin(provider_id, base_url.as_deref()) {
        return query_failed();
    }
    let resolved = match host.auth(provider_id) {
        Ok(resolved) => resolved,
        Err(_) => {
            return ProviderUsageResult::AuthUnavailable {
                provider_id: provider_id.to_string(),
                message: "Provider authentication is unavailable.".to_string(),
            }
        }
    };
    let Some(auth) = resolved else {
        return ProviderUsageResult::AuthUnavailable {
            provider_id: provider_id.to_string(),
            message: "Connect this provider before querying usage.".to_string(),
        };
    };
    match fetch_json(provider_id, &auth, host) {
        Ok(payload) => {
            let captured_at = host.now_ms();
            match normalize_provider_usage_payload(provider_id, &payload, captured_at) {
                Ok(report) => ProviderUsageResult::Ready {
                    provider_id: provider_id.to_string(),
                    report,
                },
                Err(_) => query_failed(),
            }
        }
        Err(_) => query_failed(),
    }
}

/// A header list the way `Headers` holds it: names compare without case, and a set replaces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageHeaders {
    entries: Vec<(String, String)>,
}

impl UsageHeaders {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, name: &str, value: &str) {
        let lower = name.to_lowercase();
        match self.entries.iter_mut().find(|(key, _)| *key == lower) {
            Some(slot) => slot.1 = value.to_string(),
            None => self.entries.push((lower, value.to_string())),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.entries.iter().any(|(key, _)| *key == lower)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let lower = name.to_lowercase();
        self.entries
            .iter()
            .find(|(key, _)| *key == lower)
            .map(|(_, value)| value.as_str())
    }

    /// The headers as they are sent: the name as it was first set.
    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }
}

/// `fetchJson()`: the usage endpoint's answer, parsed, or why it cannot be used.
pub fn fetch_json(
    provider_id: &str,
    auth: &UsageAuth,
    host: &dyn ProviderUsageHost,
) -> Result<ConfigValue, String> {
    if let Some(base_url) = auth.base_url.as_deref() {
        if !is_official_provider_usage_origin(provider_id, Some(base_url)) {
            return Err(
                "A custom provider origin cannot be used for official usage queries.".to_string(),
            );
        }
    }
    let mut headers = UsageHeaders::new();
    for (name, value) in &auth.headers {
        if let Some(value) = value {
            headers.set(name, value);
        }
    }
    if !headers.has("authorization") {
        if let Some(api_key) = auth.api_key.as_deref() {
            headers.set("Authorization", &format!("Bearer {api_key}"));
        }
    }
    let Some(mut endpoint) = endpoint_of(provider_id).map(|endpoint| endpoint.to_string()) else {
        return Err("The provider usage query failed.".to_string());
    };
    if provider_id == "minimax" || provider_id == "minimax-cn" {
        let token = bearer_token(headers.get("authorization"))
            .map(|token| token.to_string())
            .or_else(|| auth.api_key.clone());
        let suffix = match token {
            Some(token) if token.starts_with("sk-api-") => "/account/query_balance",
            _ => "/v1/token_plan/remains",
        };
        endpoint.push_str(suffix);
    }
    let response = host.fetch(&endpoint, headers.entries(), USAGE_FETCH_TIMEOUT_MS)?;
    if response.body.len() > USAGE_RESPONSE_MAX_BYTES {
        return Err("Usage response was too large.".to_string());
    }
    if !response.ok {
        return Err(format!("Usage endpoint returned {}.", response.status));
    }
    let parsed = host.parse(&response.body)?;
    if parsed.as_object().is_none() {
        return Err("Usage response was not an object.".to_string());
    }
    Ok(parsed)
}

/// `/^Bearer\s+(.+)$/i`: the token of an `Authorization` header.
pub fn bearer_token(value: Option<&str>) -> Option<&str> {
    let value = value?;
    let rest = if value.len() >= 6 && value[..6].eq_ignore_ascii_case("bearer") {
        &value[6..]
    } else {
        return None;
    };
    // `\\s+` is greedy and `(.+)` keeps whatever follows it, so only the leading space goes.
    let trimmed = rest.trim_start();
    if trimmed.is_empty() || trimmed.contains('\n') || trimmed.contains('\r') {
        return None;
    }
    Some(trimmed)
}

fn record_value(value: Option<&ConfigValue>) -> Option<&ConfigValue> {
    value.filter(|value| value.as_object().is_some())
}

fn field<'a>(record: Option<&'a ConfigValue>, key: &str) -> Option<&'a ConfigValue> {
    record?.get(key)
}

/// `??`: the first value that is neither `undefined` nor `null`.
fn first_defined<'a>(values: &[Option<&'a ConfigValue>]) -> Option<&'a ConfigValue> {
    for value in values {
        let Some(value) = value else { continue };
        if !matches!(value, ConfigValue::Undefined | ConfigValue::Null) {
            return Some(*value);
        }
    }
    None
}

/// `stringValue()`: text without control characters, trimmed, at most 80 characters.
pub fn string_value(value: Option<&ConfigValue>) -> Option<String> {
    let ConfigValue::String(text) = value? else {
        return None;
    };
    let cleaned: String = text
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    let cleaned: String = cleaned.trim().chars().take(80).collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// `Number(value)`: a finite number, or text that reads as one.
pub fn number_value(value: Option<&ConfigValue>) -> Option<f64> {
    match value? {
        ConfigValue::Number(number) if number.is_finite() => Some(*number),
        ConfigValue::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return None;
            }
            trimmed
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
        }
        _ => None,
    }
}

/// `nonnegative()`.
fn nonnegative(value: Option<&ConfigValue>) -> Option<f64> {
    number_value(value).filter(|number| *number >= 0.0)
}

/// `nonnegativeInteger()`: a whole number pi can hold without losing precision.
fn nonnegative_integer(value: Option<&ConfigValue>) -> Option<f64> {
    nonnegative(value)
        .filter(|number| number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0)
}

/// `String(value)` of a JS number.
fn js_number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `decimal()`: an amount as text, `-?(?:0|[1-9]\\d*)(?:\\.\\d+)?` and at most 64 characters.
pub fn decimal(value: Option<&ConfigValue>) -> Option<String> {
    match value? {
        ConfigValue::Number(number) if number.is_finite() => Some(js_number_text(*number)),
        ConfigValue::String(text) if text.len() <= 64 && is_decimal(text) => Some(text.clone()),
        _ => None,
    }
}

/// `/^-?(?:0|[1-9]\d*)(?:\.\d+)?$/`.
fn is_decimal(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match digits.find('.') {
        Some(index) => (&digits[..index], Some(&digits[index + 1..])),
        None => (digits, None),
    };
    let whole_ok = whole == "0"
        || (!whole.is_empty()
            && !whole.starts_with('0')
            && whole.chars().all(|c| c.is_ascii_digit()));
    let fraction_ok = match fraction {
        None => true,
        Some(fraction) => !fraction.is_empty() && fraction.chars().all(|c| c.is_ascii_digit()),
    };
    whole_ok && fraction_ok
}

/// `epochSeconds()`: a timestamp in seconds, from milliseconds when it is in milliseconds, or from a
/// date string.
pub fn epoch_seconds(value: Option<&ConfigValue>) -> Option<f64> {
    match value? {
        ConfigValue::Number(number) if number.is_finite() => {
            let seconds = if *number >= 1_000_000_000_000.0 {
                number / 1_000.0
            } else {
                *number
            };
            Some(seconds.floor())
        }
        ConfigValue::String(text) => {
            if text.trim().is_empty() {
                return None;
            }
            date_parse_ms(text).map(|ms| (ms / 1_000.0).floor())
        }
        _ => None,
    }
}

/// `Date.parse()` for the ISO-8601 forms the usage endpoints send.
///
/// TODO(untranslated): `Date.parse()` also accepts a long tail of implementation-defined formats
/// (RFC 2822, `MM/DD/YYYY`, a time without a zone); only `YYYY-MM-DD`,
/// `YYYY-MM-DDTHH:MM[:SS[.sss]]` with `Z` or an offset, and `YYYY-MM-DD HH:MM:SS` are read here. A
/// bare epoch is no `Date.parse()` format: `epochSeconds()` reads a number by itself.
pub fn date_parse_ms(text: &str) -> Option<f64> {
    let text = text.trim();
    let (date, rest) = match text.find(['T', ' ']) {
        Some(index) => (&text[..index], Some(&text[index + 1..])),
        None => (text, None),
    };
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut seconds = 0.0;
    if let Some(rest) = rest {
        let (time, offset) = split_offset(rest);
        let mut time_parts = time.split(':');
        let hour: f64 = time_parts.next()?.parse().ok()?;
        let minute: f64 = time_parts.next()?.parse().ok()?;
        let second: f64 = match time_parts.next() {
            Some(second) => second.parse().ok()?,
            None => 0.0,
        };
        if time_parts.next().is_some() {
            return None;
        }
        seconds = hour * 3_600.0 + minute * 60.0 + second - offset;
    }
    let days = days_from_civil(year, month, day);
    Some((days as f64) * 86_400_000.0 + seconds * 1_000.0)
}

/// The time and the offset in seconds of an ISO-8601 time, `Z` being none.
fn split_offset(time: &str) -> (&str, f64) {
    if let Some(time) = time.strip_suffix('Z').or_else(|| time.strip_suffix('z')) {
        return (time, 0.0);
    }
    let index = time.rfind(['+', '-']);
    let Some(index) = index else {
        return (time, 0.0);
    };
    let (clock, offset) = time.split_at(index);
    let sign = if offset.starts_with('-') { -1.0 } else { 1.0 };
    let digits: String = offset[1..].chars().filter(|c| c.is_ascii_digit()).collect();
    let (hours, minutes) = match digits.len() {
        4 => (digits[..2].parse::<f64>(), digits[2..].parse::<f64>()),
        2 => (digits.parse::<f64>(), Ok(0.0)),
        _ => return (time, 0.0),
    };
    match (hours, minutes) {
        (Ok(hours), Ok(minutes)) => (clock, sign * (hours * 3_600.0 + minutes * 60.0)),
        _ => (time, 0.0),
    }
}

/// Days since 1970-01-01 of a civil date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `clamp()`: a percentage between 0 and 100.
fn clamp(value: f64) -> f64 {
    100.0_f64.min(0.0_f64.max(value))
}

/// `windowLabel()`: `Weekly`, `2h`, `30m`, or `Limit` when there is no window.
pub fn window_label(seconds: Option<f64>) -> String {
    let seconds = match seconds {
        Some(seconds) if seconds > 0.0 => seconds,
        _ => return "Limit".to_string(),
    };
    let minutes = (seconds / 60.0).ceil();
    if minutes >= 10_080.0 {
        return "Weekly".to_string();
    }
    if minutes >= 60.0 {
        return format!("{}h", js_number_text((minutes / 60.0).round()));
    }
    format!("{}m", js_number_text(minutes))
}

/// `normalize()`: the provider's report from its endpoint's answer.
pub fn normalize_provider_usage_payload(
    provider_id: &str,
    payload: &ConfigValue,
    captured_at: f64,
) -> Result<UsageReport, String> {
    match provider_id {
        "openai-codex" => normalize_codex(payload, captured_at),
        "deepseek" => normalize_deepseek(payload, captured_at),
        "openrouter" => normalize_openrouter(payload, captured_at),
        "vercel-ai-gateway" => normalize_vercel(payload, captured_at),
        "moonshotai" | "moonshotai-cn" => normalize_moonshot(provider_id, payload, captured_at),
        "opencode-go" => normalize_opencode_go(payload, captured_at),
        "kimi-coding" => normalize_kimi_coding(payload, captured_at),
        "minimax" | "minimax-cn" => normalize_minimax(provider_id, payload, captured_at),
        other => Err(format!("Unknown usage provider: {other}")),
    }
}

fn report(provider_id: &str, captured_at: f64) -> UsageReport {
    UsageReport {
        provider_id: provider_id.to_string(),
        provider_name: provider_name_of(provider_id).to_string(),
        captured_at,
        buckets: Vec::new(),
        metrics: Vec::new(),
        notes: None,
    }
}

fn percent_bucket(id: &str, label: &str, used: f64) -> UsageBucket {
    UsageBucket {
        id: id.to_string(),
        label: label.to_string(),
        used: Some(clamp(used)),
        remaining: Some(100.0 - clamp(used)),
        limit: Some(100.0),
        unit: UsageUnit::Percent,
        ..UsageBucket::default()
    }
}

fn metric(
    id: &str,
    label: &str,
    value: UsageMetricValue,
    unit: Option<UsageUnit>,
    currency: Option<String>,
) -> UsageMetric {
    UsageMetric {
        id: id.to_string(),
        label: label.to_string(),
        value,
        unit,
        currency,
    }
}

/// `addGroup()` of `normalizeCodex()`: a rate limit's two windows.
fn add_codex_group(
    buckets: &mut Vec<UsageBucket>,
    group: &ConfigValue,
    group_label: &str,
    group_id: &str,
) {
    for (position, key) in [
        ("primary", "primary_window"),
        ("secondary", "secondary_window"),
    ] {
        let window = record_value(Some(group)).and_then(|group| group.get(key));
        let Some(used) = number_value(field(window, "used_percent")) else {
            continue;
        };
        let seconds = number_value(field(window, "limit_window_seconds"));
        let mut bucket = percent_bucket(
            &format!("{group_id}:{position}"),
            &window_label(seconds),
            used,
        );
        if group_id != "codex" {
            bucket.group_label = Some(group_label.to_string());
        }
        if let Some(seconds) = seconds.filter(|seconds| *seconds > 0.0) {
            bucket.window_minutes = Some((seconds / 60.0).ceil());
        }
        bucket.resets_at = number_value(field(window, "reset_at"));
        buckets.push(bucket);
    }
}

fn normalize_codex(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    let mut result = report("openai-codex", captured_at);
    if let Some(rate_limit) = record_value(payload.get("rate_limit")) {
        add_codex_group(&mut result.buckets, rate_limit, "Codex", "codex");
    }
    let additional = match payload.get("additional_rate_limits") {
        Some(ConfigValue::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    for (index, item) in additional.iter().enumerate() {
        let value = record_value(Some(item));
        let Some(rate) = value.and_then(|value| record_value(value.get("rate_limit"))) else {
            continue;
        };
        let label = string_value(value.and_then(|value| value.get("limit_name")))
            .unwrap_or_else(|| format!("Limit {}", index + 1));
        let group_id = string_value(value.and_then(|value| value.get("metered_feature")))
            .unwrap_or_else(|| format!("additional-{index}"));
        add_codex_group(&mut result.buckets, rate, &label, &group_id);
    }
    let credits = record_value(payload.get("credits"));
    if matches!(field(credits, "unlimited"), Some(ConfigValue::Bool(true))) {
        result.metrics.push(metric(
            "credits",
            "Credits",
            UsageMetricValue::Text("Unlimited".to_string()),
            None,
            None,
        ));
    } else if let Some(balance) = number_value(field(credits, "balance")) {
        result.metrics.push(metric(
            "credits",
            "Credits",
            UsageMetricValue::Number(balance),
            Some(UsageUnit::Count),
            None,
        ));
    }
    if result.buckets.is_empty() && result.metrics.is_empty() {
        return Err("Codex returned no usage data.".to_string());
    }
    Ok(result)
}

fn normalize_deepseek(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    let available = matches!(payload.get("is_available"), Some(ConfigValue::Bool(true)));
    let mut result = report("deepseek", captured_at);
    result.metrics.push(metric(
        "availability",
        "API calls",
        UsageMetricValue::Text(
            if available {
                "Available"
            } else {
                "Unavailable"
            }
            .to_string(),
        ),
        None,
        None,
    ));
    let rows = match payload.get("balance_infos") {
        Some(ConfigValue::Array(rows)) => rows.clone(),
        _ => Vec::new(),
    };
    for row in &rows {
        let value = record_value(Some(row));
        let currency = match field(value, "currency") {
            Some(ConfigValue::String(currency)) if currency == "CNY" || currency == "USD" => {
                currency.clone()
            }
            _ => continue,
        };
        for (id, label, field_name) in [
            ("total", "Total balance", "total_balance"),
            ("granted", "Granted balance", "granted_balance"),
            ("topped-up", "Topped-up balance", "topped_up_balance"),
        ] {
            if let Some(amount) = decimal(field(value, field_name)) {
                result.metrics.push(metric(
                    &format!("{}-{id}", currency.to_lowercase()),
                    label,
                    UsageMetricValue::Text(amount),
                    Some(UsageUnit::Currency),
                    Some(currency.clone()),
                ));
            }
        }
    }
    if rows.is_empty() {
        return Err("DeepSeek returned no balance data.".to_string());
    }
    Ok(result)
}

fn normalize_openrouter(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    let Some(data) = record_value(payload.get("data")) else {
        return Err("OpenRouter returned no key data.".to_string());
    };
    let mut result = report("openrouter", captured_at);
    let limit = nonnegative(data.get("limit"));
    let remaining = nonnegative(data.get("limit_remaining"));
    if let Some(limit) = limit {
        let mut bucket = UsageBucket {
            id: "key-limit".to_string(),
            label: "Key limit".to_string(),
            limit: Some(limit),
            unit: UsageUnit::Currency,
            currency: Some("USD".to_string()),
            ..UsageBucket::default()
        };
        if let Some(remaining) = remaining {
            bucket.remaining = Some(remaining);
            bucket.used = Some(0.0_f64.max(limit - remaining));
        }
        if let Some(period) = string_value(data.get("limit_reset")) {
            bucket.period = Some(period);
        }
        result.buckets.push(bucket);
    }
    for (id, label, field_name) in [
        ("daily", "Usage today", "usage_daily"),
        ("weekly", "Usage this week", "usage_weekly"),
        ("monthly", "Usage this month", "usage_monthly"),
        ("total", "All-time usage", "usage"),
    ] {
        if let Some(amount) = nonnegative(data.get(field_name)) {
            result.metrics.push(metric(
                id,
                label,
                UsageMetricValue::Number(amount),
                Some(UsageUnit::Currency),
                Some("USD".to_string()),
            ));
        }
    }
    if result.buckets.is_empty() && result.metrics.is_empty() {
        return Err("OpenRouter returned no usage data.".to_string());
    }
    Ok(result)
}

fn normalize_vercel(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    let balance = decimal(payload.get("balance"));
    let used = decimal(payload.get("total_used"));
    if balance.is_none() && used.is_none() {
        return Err("Vercel returned no credit data.".to_string());
    }
    let mut result = report("vercel-ai-gateway", captured_at);
    if let Some(balance) = balance {
        result.metrics.push(metric(
            "balance",
            "Credit balance",
            UsageMetricValue::Text(balance),
            Some(UsageUnit::Currency),
            Some("USD".to_string()),
        ));
    }
    if let Some(used) = used {
        result.metrics.push(metric(
            "spent",
            "Lifetime spend",
            UsageMetricValue::Text(used),
            Some(UsageUnit::Currency),
            Some("USD".to_string()),
        ));
    }
    Ok(result)
}

fn normalize_moonshot(
    provider_id: &str,
    payload: &ConfigValue,
    captured_at: f64,
) -> Result<UsageReport, String> {
    let data = record_value(payload.get("data"));
    let code_ok = matches!(payload.get("code"), Some(ConfigValue::Number(code)) if *code == 0.0);
    let status_ok = matches!(payload.get("status"), Some(ConfigValue::Bool(true)));
    if !code_ok || !status_ok || data.is_none() {
        return Err("Moonshot returned an unsuccessful response.".to_string());
    }
    let mut result = report(provider_id, captured_at);
    let currency = currency_of(provider_id);
    for (id, label, field_name) in [
        ("available", "Available balance", "available_balance"),
        ("voucher", "Voucher balance", "voucher_balance"),
        ("cash", "Cash balance", "cash_balance"),
    ] {
        if let Some(amount) = number_value(field(data, field_name)) {
            result.metrics.push(metric(
                id,
                label,
                UsageMetricValue::Text(js_number_text(amount)),
                Some(UsageUnit::Currency),
                currency.clone(),
            ));
        }
    }
    if result.metrics.is_empty() {
        return Err("Moonshot returned no balance data.".to_string());
    }
    Ok(result)
}

fn normalize_minimax(
    provider_id: &str,
    payload: &ConfigValue,
    captured_at: f64,
) -> Result<UsageReport, String> {
    let base = record_value(payload.get("base_resp"));
    if base.is_some() {
        let code = field(base, "status_code");
        if !matches!(code, Some(ConfigValue::Number(code)) if *code == 0.0) {
            return Err("MiniMax returned an unsuccessful response.".to_string());
        }
    }
    let mut result = report(provider_id, captured_at);
    if let Some(ConfigValue::Array(rows)) = payload.get("model_remains") {
        for (index, row) in rows.iter().enumerate() {
            let Some(row) = record_value(Some(row)) else {
                continue;
            };
            let group_label = string_value(row.get("model_name"))
                .unwrap_or_else(|| format!("Quota {}", index + 1));
            add_minimax_window(
                &mut result.buckets,
                row,
                &group_label,
                "interval",
                "current_interval_remaining_percent",
                "current_interval_usage_count",
                "current_interval_total_count",
                "end_time",
                "start_time",
            );
            add_minimax_window(
                &mut result.buckets,
                row,
                &group_label,
                "weekly",
                "current_weekly_remaining_percent",
                "current_weekly_usage_count",
                "current_weekly_total_count",
                "weekly_end_time",
                "weekly_start_time",
            );
        }
        if result.buckets.is_empty() {
            return Err("MiniMax returned no quota data.".to_string());
        }
        return Ok(result);
    }
    let currency = currency_of(provider_id);
    for (id, label, field_name) in [
        ("available", "Available balance", "available_amount"),
        ("cash", "Cash balance", "cash_balance"),
        ("voucher", "Voucher balance", "voucher_balance"),
        ("credit", "Credit balance", "credit_balance"),
    ] {
        if let Some(amount) = decimal(payload.get(field_name)) {
            result.metrics.push(metric(
                id,
                label,
                UsageMetricValue::Text(amount),
                Some(UsageUnit::Currency),
                currency.clone(),
            ));
        }
    }
    if result.metrics.is_empty() {
        return Err("MiniMax returned no balance data.".to_string());
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn add_minimax_window(
    buckets: &mut Vec<UsageBucket>,
    row: &ConfigValue,
    group_label: &str,
    suffix: &str,
    percent_field: &str,
    count_field: &str,
    total_field: &str,
    end_field: &str,
    start_field: &str,
) {
    let status_field = if suffix == "interval" {
        "current_interval_status"
    } else {
        "current_weekly_status"
    };
    let status = number_value(row.get(status_field));
    let end = number_value(row.get(end_field));
    let start = number_value(row.get(start_field));
    let percent = nonnegative(row.get(percent_field));
    let label = if suffix == "weekly" {
        "Weekly"
    } else {
        "Rolling"
    };
    if status == Some(3.0) {
        buckets.push(UsageBucket {
            id: format!("{group_label}:{suffix}"),
            label: label.to_string(),
            group_label: Some(group_label.to_string()),
            remaining: Some(100.0),
            unit: UsageUnit::Percent,
            period: Some("Unlimited".to_string()),
            ..UsageBucket::default()
        });
        return;
    }
    let total = nonnegative_integer(row.get(total_field));
    let count = nonnegative_integer(row.get(count_field));
    if total.is_none() && percent.is_none() {
        return;
    }
    let window_minutes = match (end, start) {
        (Some(end), Some(start)) => Some(1.0_f64.max(((end - start) / 60_000.0).round())),
        _ => None,
    };
    let resets_at = end.map(|end| (end / 1_000.0).floor());
    let mut bucket = UsageBucket {
        id: format!("{group_label}:{suffix}"),
        label: label.to_string(),
        group_label: Some(group_label.to_string()),
        window_minutes,
        resets_at,
        ..UsageBucket::default()
    };
    if total.is_some_and(|total| total != 0.0) && count.is_some() {
        let total = total.expect("checked");
        let count = count.expect("checked");
        let mut remaining = count;
        if let Some(percent) = percent {
            let as_remaining = count / total * 100.0;
            let as_used = (total - count) / total * 100.0;
            if (as_used - percent).abs() < (as_remaining - percent).abs() {
                remaining = total - count;
            }
        }
        bucket.used = Some(total - remaining);
        bucket.remaining = Some(remaining);
        bucket.limit = Some(total);
        bucket.unit = UsageUnit::Count;
        buckets.push(bucket);
        return;
    }
    let percent = percent.unwrap_or(0.0);
    bucket.used = Some(100.0 - clamp(percent));
    bucket.remaining = Some(clamp(percent));
    bucket.limit = Some(100.0);
    bucket.unit = UsageUnit::Percent;
    buckets.push(bucket);
}

fn normalize_opencode_go(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    // Go reports only the used percentage of each fixed window plus a reset timestamp.
    let usage = record_value(payload.get("usage")).unwrap_or(payload);
    let mut result = report("opencode-go", captured_at);
    for (id, raw) in usage.entries() {
        let Some(window) = record_value(Some(&raw)) else {
            continue;
        };
        let percent = nonnegative(first_defined(&[
            window.get("percent"),
            window.get("usagePercent"),
            window.get("usage_percent"),
        ]));
        let Some(percent) = percent else {
            continue;
        };
        let resets_at = epoch_seconds(first_defined(&[
            window.get("resetsAt"),
            window.get("resetAt"),
            window.get("resets_at"),
            window.get("reset_at"),
        ]));
        let label = match id.as_str() {
            "rolling" => "Rolling",
            "weekly" => "Weekly",
            "monthly" => "Monthly",
            other => other,
        };
        let mut bucket = percent_bucket(&id, label, percent);
        bucket.resets_at = resets_at;
        result.buckets.push(bucket);
    }
    if result.buckets.is_empty() {
        return Err("OpenCode Go returned no usage data.".to_string());
    }
    Ok(result)
}

fn normalize_kimi_coding(payload: &ConfigValue, captured_at: f64) -> Result<UsageReport, String> {
    // Counts arrive as decimal strings. `usage` is the plan's overall quota and `limits[]` the
    // rate-limit windows, each with its own duration.
    let mut result = report("kimi-coding", captured_at);
    let mut buckets = Vec::new();
    add_kimi_bucket(
        &mut buckets,
        "usage",
        "Overall",
        record_value(payload.get("usage")),
        None,
    );
    let limits = match payload.get("limits") {
        Some(ConfigValue::Array(limits)) => limits.clone(),
        _ => Vec::new(),
    };
    for (index, item) in limits.iter().enumerate() {
        let value = record_value(Some(item));
        let window = value.and_then(|value| record_value(value.get("window")));
        let duration = nonnegative(field(window, "duration"));
        let unit_seconds = string_value(field(window, "timeUnit")).and_then(|unit| {
            KIMI_TIME_UNIT_SECONDS
                .iter()
                .find(|(name, _)| *name == unit)
                .map(|(_, seconds)| *seconds)
        });
        let seconds = match (duration, unit_seconds) {
            (Some(duration), Some(unit)) if unit != 0.0 => Some(duration * unit),
            _ => None,
        };
        add_kimi_bucket(
            &mut buckets,
            &format!("limit-{index}"),
            &window_label(seconds),
            value.and_then(|value| record_value(value.get("detail"))),
            seconds,
        );
    }
    result.buckets = buckets;
    if result.buckets.is_empty() {
        return Err("Kimi returned no usage data.".to_string());
    }
    if let Some(parallel) =
        nonnegative_integer(field(record_value(payload.get("parallel")), "limit"))
    {
        result.metrics.push(metric(
            "parallel",
            "Parallel requests",
            UsageMetricValue::Number(parallel),
            Some(UsageUnit::Count),
            None,
        ));
    }
    let membership =
        record_value(payload.get("user")).and_then(|user| record_value(user.get("membership")));
    if let Some(level) = string_value(field(membership, "level")) {
        // `level.replace(/^LEVEL_/u, "")`.
        let level = level.strip_prefix("LEVEL_").unwrap_or(&level).to_string();
        result.metrics.push(metric(
            "membership",
            "Membership",
            UsageMetricValue::Text(level),
            None,
            None,
        ));
    }
    Ok(result)
}

/// `addBucket()` of `normalizeKimiCoding()`.
fn add_kimi_bucket(
    buckets: &mut Vec<UsageBucket>,
    id: &str,
    label: &str,
    detail: Option<&ConfigValue>,
    seconds: Option<f64>,
) {
    let limit = nonnegative_integer(field(detail, "limit"));
    let used = nonnegative_integer(field(detail, "used"));
    let remaining =
        nonnegative_integer(field(detail, "remaining")).or_else(|| match (limit, used) {
            (Some(limit), Some(used)) => Some(0.0_f64.max(limit - used)),
            _ => None,
        });
    let (Some(limit), Some(remaining)) = (limit, remaining) else {
        return;
    };
    let resets_at = epoch_seconds(field(detail, "resetTime"));
    let mut bucket = UsageBucket {
        id: id.to_string(),
        label: label.to_string(),
        used: Some(used.unwrap_or_else(|| 0.0_f64.max(limit - remaining))),
        remaining: Some(remaining),
        limit: Some(limit),
        unit: UsageUnit::Count,
        resets_at,
        ..UsageBucket::default()
    };
    if let Some(seconds) = seconds.filter(|seconds| *seconds != 0.0) {
        bucket.window_minutes = Some((seconds / 60.0).ceil());
    }
    buckets.push(bucket);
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
                let mut entries: Vec<(String, ConfigValue)> = Vec::new();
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
                                return Err("Unexpected token in JSON".to_string());
                            }
                            entries.push((key, parse_value(chars)?));
                        }
                        _ => return Err("Unexpected token in JSON".to_string()),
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
            Some('n') => expect(chars, "null").map(|_| ConfigValue::Null),
            Some('t') => expect(chars, "true").map(|_| ConfigValue::Bool(true)),
            Some('f') => expect(chars, "false").map(|_| ConfigValue::Bool(false)),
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
                    .map_err(|_| "Unexpected token in JSON".to_string())
            }
        }
    }

    fn skip_space(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while chars
            .peek()
            .is_some_and(|character| character.is_whitespace())
        {
            chars.next();
        }
    }

    fn expect(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
        word: &str,
    ) -> Result<(), String> {
        for expected in word.chars() {
            if chars.next() != Some(expected) {
                return Err("Unexpected token in JSON".to_string());
            }
        }
        Ok(())
    }

    fn parse_string(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<String, String> {
        if chars.next() != Some('"') {
            return Err("Unexpected token in JSON".to_string());
        }
        let mut text = String::new();
        loop {
            match chars.next() {
                Some('"') => return Ok(text),
                Some('\\') => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(other) => text.push(other),
                    None => return Err("Unterminated string in JSON".to_string()),
                },
                Some(character) => text.push(character),
                None => return Err("Unterminated string in JSON".to_string()),
            }
        }
    }

    #[test]
    fn the_endpoints_and_names_are_the_sources() {
        assert_eq!(ENDPOINTS.len(), 10);
        assert_eq!(
            endpoint_of("openai-codex"),
            Some("https://chatgpt.com/backend-api/wham/usage")
        );
        assert_eq!(endpoint_of("acme"), None);
        assert_eq!(provider_name_of("kimi-coding"), "Kimi For Coding");
        assert_eq!(provider_name_of("acme"), "acme");
        assert_eq!(PROVIDER_NAMES.len(), 10);
        assert_eq!(currency_of("moonshotai-cn").as_deref(), Some("CNY"));
        assert_eq!(currency_of("minimax").as_deref(), Some("USD"));
        assert_eq!(KIMI_TIME_UNIT_SECONDS.len(), 4);
        assert_eq!(USAGE_RESPONSE_MAX_BYTES, 65_536);
        assert_eq!(USAGE_FETCH_TIMEOUT_MS, 15_000);
        assert_eq!(UsageUnit::Percent.as_str(), "percent");
        assert_eq!(UsageUnit::Currency.as_str(), "currency");
        assert_eq!(UsageUnit::Count.as_str(), "count");
        assert!(is_provider_usage_id("minimax"));
        assert_eq!(PROVIDER_USAGE_IDS.len(), 10);
    }

    #[test]
    fn only_the_providers_own_origin_is_official() {
        assert!(is_official_provider_usage_origin(
            "openai-codex",
            Some("https://chatgpt.com/backend-api/wham/usage")
        ));
        assert!(is_official_provider_usage_origin(
            "deepseek",
            Some("https://api.deepseek.com/v1")
        ));
        // A subdomain, another scheme or another host is not.
        for base_url in [
            "https://eu.api.deepseek.com/v1",
            "http://api.deepseek.com",
            "https://gateway.invalid",
        ] {
            assert!(
                !is_official_provider_usage_origin("deepseek", Some(base_url)),
                "{base_url}"
            );
        }
        assert!(!is_official_provider_usage_origin("deepseek", None));
        assert!(!is_official_provider_usage_origin(
            "acme",
            Some("https://acme.invalid")
        ));
        assert_eq!(
            origin_of("https://user:pass@api.deepseek.com:443/v1").as_deref(),
            Some("https://api.deepseek.com:443"),
            "the user information is not part of the origin"
        );
    }

    #[test]
    fn a_bearer_token_is_read_out_of_the_authorization_header() {
        assert_eq!(bearer_token(Some("Bearer abc")), Some("abc"));
        assert_eq!(bearer_token(Some("bearer   abc")), Some("abc"));
        assert_eq!(
            bearer_token(Some("Bearer  abc ")),
            Some("abc "),
            "(.+) keeps a trailing space"
        );
        for value in ["Basic abc", "Bearer", "Bearer ", "Bearer a\nb"] {
            assert_eq!(bearer_token(Some(value)), None, "{value}");
        }
        assert_eq!(bearer_token(None), None);
    }

    #[test]
    fn the_value_readers_are_the_sources() {
        assert_eq!(string_value(Some(&s("  acme  "))), Some("acme".to_string()));
        assert_eq!(string_value(Some(&s("a\u{0}b"))), Some("ab".to_string()));
        assert_eq!(string_value(Some(&s("   "))), None);
        assert_eq!(string_value(Some(&n(1.0))), None);
        assert_eq!(string_value(Some(&s(&"a".repeat(100)))).unwrap().len(), 80);

        assert_eq!(number_value(Some(&n(1.5))), Some(1.5));
        assert_eq!(number_value(Some(&s(" 2 "))), Some(2.0));
        assert_eq!(number_value(Some(&s("two"))), None);
        assert_eq!(number_value(Some(&s(""))), None);
        assert_eq!(nonnegative(Some(&n(-1.0))), None);
        assert_eq!(nonnegative(Some(&n(0.0))), Some(0.0));
        assert_eq!(nonnegative_integer(Some(&n(1.5))), None);
        assert_eq!(nonnegative_integer(Some(&n(2.0))), Some(2.0));

        assert_eq!(decimal(Some(&n(1.5))), Some("1.5".to_string()));
        assert_eq!(decimal(Some(&n(2.0))), Some("2".to_string()));
        assert_eq!(decimal(Some(&s("12.50"))), Some("12.50".to_string()));
        assert_eq!(decimal(Some(&s("-0.5"))), Some("-0.5".to_string()));
        for text in ["01.5", "1.", ".5", "1e5", "abc", ""] {
            assert_eq!(decimal(Some(&s(text))), None, "{text}");
        }
        assert_eq!(
            decimal(Some(&s(&"1".repeat(65)))),
            None,
            "over 64 characters"
        );

        assert_eq!(
            epoch_seconds(Some(&n(1_700_000_000.0))),
            Some(1_700_000_000.0)
        );
        assert_eq!(
            epoch_seconds(Some(&n(1_700_000_000_500.0))),
            Some(1_700_000_000.0),
            "milliseconds"
        );
        assert_eq!(epoch_seconds(Some(&s("1970-01-01T00:01:00Z"))), Some(60.0));
        assert_eq!(
            epoch_seconds(Some(&s("1970-01-01T01:00:00+01:00"))),
            Some(0.0)
        );
        assert_eq!(epoch_seconds(Some(&s("2023-11-14"))), Some(1_699_920_000.0));
        assert_eq!(epoch_seconds(Some(&s("not a date"))), None);
        assert_eq!(epoch_seconds(Some(&s("  "))), None);
    }

    #[test]
    fn a_window_is_labelled_by_its_length() {
        assert_eq!(window_label(None), "Limit");
        assert_eq!(window_label(Some(0.0)), "Limit");
        assert_eq!(window_label(Some(-1.0)), "Limit");
        assert_eq!(window_label(Some(60.0)), "1m");
        assert_eq!(window_label(Some(90.0)), "2m", "minutes round up");
        assert_eq!(window_label(Some(3_600.0)), "1h");
        assert_eq!(window_label(Some(5_400.0)), "2h");
        assert_eq!(window_label(Some(604_800.0)), "Weekly");
        assert_eq!(window_label(Some(700_000.0)), "Weekly");
        assert_eq!(clamp(-5.0), 0.0);
        assert_eq!(clamp(150.0), 100.0);
        assert_eq!(clamp(42.5), 42.5);
    }

    #[test]
    fn the_codex_windows_and_credits_are_read() {
        let payload = object(vec![
            (
                "rate_limit",
                object(vec![
                    (
                        "primary_window",
                        object(vec![
                            ("used_percent", n(12.5)),
                            ("limit_window_seconds", n(18_000.0)),
                            ("reset_at", n(1_700_000_000.0)),
                        ]),
                    ),
                    (
                        "secondary_window",
                        object(vec![
                            ("used_percent", n(150.0)),
                            ("limit_window_seconds", n(604_800.0)),
                        ]),
                    ),
                ]),
            ),
            (
                "additional_rate_limits",
                array(vec![object(vec![
                    ("limit_name", s("Spark")),
                    ("metered_feature", s("spark")),
                    (
                        "rate_limit",
                        object(vec![(
                            "primary_window",
                            object(vec![("used_percent", n(5.0))]),
                        )]),
                    ),
                ])]),
            ),
            (
                "credits",
                object(vec![("unlimited", ConfigValue::Bool(true))]),
            ),
        ]);
        let report = normalize_provider_usage_payload("openai-codex", &payload, 1_000.0).unwrap();
        assert_eq!(report.provider_name, "OpenAI Codex");
        assert_eq!(report.captured_at, 1_000.0);
        assert_eq!(report.buckets.len(), 3);
        let first = &report.buckets[0];
        assert_eq!(first.id, "codex:primary");
        assert_eq!(first.label, "5h");
        assert_eq!(first.group_label, None, "the Codex group names itself");
        assert_eq!(first.used, Some(12.5));
        assert_eq!(first.remaining, Some(87.5));
        assert_eq!(first.limit, Some(100.0));
        assert_eq!(first.unit, UsageUnit::Percent);
        assert_eq!(first.window_minutes, Some(300.0));
        assert_eq!(first.resets_at, Some(1_700_000_000.0));
        // A percentage over 100 is clamped.
        assert_eq!(report.buckets[1].used, Some(100.0));
        assert_eq!(report.buckets[1].remaining, Some(0.0));
        assert_eq!(report.buckets[1].window_minutes, Some(10_080.0));
        // An additional limit carries its group's label.
        assert_eq!(report.buckets[2].id, "spark:primary");
        assert_eq!(report.buckets[2].group_label.as_deref(), Some("Spark"));
        assert_eq!(report.buckets[2].window_minutes, None);
        assert_eq!(
            report.metrics,
            vec![metric(
                "credits",
                "Credits",
                UsageMetricValue::Text("Unlimited".to_string()),
                None,
                None
            )]
        );

        // A balance instead of unlimited credits.
        let payload = object(vec![
            ("rate_limit", object(vec![])),
            ("credits", object(vec![("balance", n(25.0))])),
        ]);
        let report = normalize_provider_usage_payload("openai-codex", &payload, 0.0).unwrap();
        assert_eq!(report.buckets.len(), 0);
        assert_eq!(
            report.metrics,
            vec![metric(
                "credits",
                "Credits",
                UsageMetricValue::Number(25.0),
                Some(UsageUnit::Count),
                None
            )]
        );

        // Nothing at all is an error.
        let error =
            normalize_provider_usage_payload("openai-codex", &object(vec![]), 0.0).unwrap_err();
        assert_eq!(error, "Codex returned no usage data.");
    }

    #[test]
    fn the_deepseek_balances_are_read() {
        let payload = object(vec![
            ("is_available", ConfigValue::Bool(true)),
            (
                "balance_infos",
                array(vec![
                    object(vec![
                        ("currency", s("USD")),
                        ("total_balance", s("12.50")),
                        ("granted_balance", s("2.00")),
                        ("topped_up_balance", s("10.50")),
                    ]),
                    object(vec![("currency", s("CNY")), ("total_balance", s("1.00"))]),
                    object(vec![("currency", s("EUR")), ("total_balance", s("9.00"))]),
                ]),
            ),
        ]);
        let report = normalize_provider_usage_payload("deepseek", &payload, 0.0).unwrap();
        assert_eq!(report.provider_name, "DeepSeek");
        let ids: Vec<&str> = report
            .metrics
            .iter()
            .map(|metric| metric.id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec![
                "availability",
                "usd-total",
                "usd-granted",
                "usd-topped-up",
                "cny-total"
            ],
            "an unknown currency's row says nothing"
        );
        assert_eq!(
            report.metrics[0].value,
            UsageMetricValue::Text("Available".to_string())
        );
        assert_eq!(
            report.metrics[1].value,
            UsageMetricValue::Text("12.50".to_string())
        );
        assert_eq!(report.metrics[1].currency.as_deref(), Some("USD"));
        assert_eq!(report.metrics[1].unit, Some(UsageUnit::Currency));
        // An unavailable account still reports, and no rows at all is an error.
        let payload = object(vec![
            ("is_available", ConfigValue::Bool(false)),
            (
                "balance_infos",
                array(vec![object(vec![("currency", s("USD"))])]),
            ),
        ]);
        let report = normalize_provider_usage_payload("deepseek", &payload, 0.0).unwrap();
        assert_eq!(
            report.metrics[0].value,
            UsageMetricValue::Text("Unavailable".to_string())
        );
        let error = normalize_provider_usage_payload("deepseek", &object(vec![]), 0.0).unwrap_err();
        assert_eq!(error, "DeepSeek returned no balance data.");
    }

    #[test]
    fn the_openrouter_key_limit_and_usage_are_read() {
        let payload = object(vec![(
            "data",
            object(vec![
                ("limit", n(100.0)),
                ("limit_remaining", n(75.5)),
                ("limit_reset", s("monthly")),
                ("usage_daily", n(1.5)),
                ("usage_weekly", n(9.0)),
                ("usage_monthly", n(24.5)),
                ("usage", n(300.0)),
            ]),
        )]);
        let report = normalize_provider_usage_payload("openrouter", &payload, 0.0).unwrap();
        assert_eq!(report.buckets.len(), 1);
        let bucket = &report.buckets[0];
        assert_eq!(bucket.id, "key-limit");
        assert_eq!(bucket.limit, Some(100.0));
        assert_eq!(bucket.remaining, Some(75.5));
        assert_eq!(bucket.used, Some(24.5));
        assert_eq!(bucket.currency.as_deref(), Some("USD"));
        assert_eq!(bucket.period.as_deref(), Some("monthly"));
        assert_eq!(report.metrics.len(), 4);
        assert_eq!(report.metrics[3].id, "total");
        assert_eq!(report.metrics[3].value, UsageMetricValue::Number(300.0));
        // No key data at all.
        let error =
            normalize_provider_usage_payload("openrouter", &object(vec![]), 0.0).unwrap_err();
        assert_eq!(error, "OpenRouter returned no key data.");
        // Key data with nothing to show.
        let error = normalize_provider_usage_payload(
            "openrouter",
            &object(vec![("data", object(vec![]))]),
            0.0,
        )
        .unwrap_err();
        assert_eq!(error, "OpenRouter returned no usage data.");
    }

    #[test]
    fn the_vercel_credits_are_read() {
        let payload = object(vec![("balance", s("42.00")), ("total_used", n(100.5))]);
        let report = normalize_provider_usage_payload("vercel-ai-gateway", &payload, 0.0).unwrap();
        assert_eq!(report.provider_name, "Vercel AI Gateway");
        let ids: Vec<&str> = report
            .metrics
            .iter()
            .map(|metric| metric.id.as_str())
            .collect();
        assert_eq!(ids, vec!["balance", "spent"]);
        assert_eq!(
            report.metrics[0].value,
            UsageMetricValue::Text("42.00".to_string())
        );
        assert_eq!(
            report.metrics[1].value,
            UsageMetricValue::Text("100.5".to_string())
        );
        assert_eq!(
            normalize_provider_usage_payload("vercel-ai-gateway", &object(vec![]), 0.0)
                .unwrap_err(),
            "Vercel returned no credit data."
        );
    }

    #[test]
    fn the_moonshot_balances_are_read() {
        let payload = object(vec![
            ("code", n(0.0)),
            ("status", ConfigValue::Bool(true)),
            (
                "data",
                object(vec![
                    ("available_balance", n(12.5)),
                    ("voucher_balance", s("2")),
                    ("cash_balance", n(0.0)),
                ]),
            ),
        ]);
        let report = normalize_provider_usage_payload("moonshotai-cn", &payload, 0.0).unwrap();
        assert_eq!(report.provider_name, "Moonshot AI CN");
        let ids: Vec<&str> = report
            .metrics
            .iter()
            .map(|metric| metric.id.as_str())
            .collect();
        assert_eq!(ids, vec!["available", "voucher", "cash"]);
        assert_eq!(
            report.metrics[0].value,
            UsageMetricValue::Text("12.5".to_string())
        );
        assert_eq!(report.metrics[0].currency.as_deref(), Some("CNY"));
        assert_eq!(
            report.metrics[2].value,
            UsageMetricValue::Text("0".to_string())
        );
        // An unsuccessful response.
        for payload in [
            object(vec![("code", n(1.0)), ("data", object(vec![]))]),
            object(vec![("code", n(0.0)), ("data", object(vec![]))]),
            object(vec![("code", n(0.0)), ("status", ConfigValue::Bool(true))]),
        ] {
            assert_eq!(
                normalize_provider_usage_payload("moonshotai", &payload, 0.0).unwrap_err(),
                "Moonshot returned an unsuccessful response."
            );
        }
    }

    #[test]
    fn the_minimax_quota_windows_are_read() {
        let payload = object(vec![
            ("base_resp", object(vec![("status_code", n(0.0))])),
            (
                "model_remains",
                array(vec![
                    object(vec![
                        ("model_name", s("MiniMax-M3")),
                        ("current_interval_status", n(1.0)),
                        ("current_interval_total_count", n(1_000.0)),
                        ("current_interval_usage_count", n(250.0)),
                        ("current_interval_remaining_percent", n(75.0)),
                        // The window's bounds are `start_time`/`end_time`, not the `current_interval_*`
                        // fields MiniMax also sends.
                        ("start_time", n(1_700_000_000_000.0)),
                        ("end_time", n(1_700_003_600_000.0)),
                        ("current_interval_end_time", n(0.0)),
                    ]),
                    object(vec![
                        ("model_name", s("MiniMax-M2")),
                        ("current_weekly_status", n(3.0)),
                        ("current_weekly_remaining_percent", n(0.0)),
                    ]),
                ]),
            ),
        ]);
        let report = normalize_provider_usage_payload("minimax", &payload, 0.0).unwrap();
        assert_eq!(report.buckets.len(), 2);
        let interval = &report.buckets[0];
        assert_eq!(interval.id, "MiniMax-M3:interval");
        assert_eq!(interval.label, "Rolling");
        assert_eq!(interval.group_label.as_deref(), Some("MiniMax-M3"));
        assert_eq!(interval.limit, Some(1_000.0));
        // The count reads as used: `total - count` matches the percentage better than `count`.
        assert_eq!(interval.remaining, Some(750.0));
        assert_eq!(interval.used, Some(250.0));
        assert_eq!(interval.unit, UsageUnit::Count);
        assert_eq!(interval.window_minutes, Some(60.0));
        assert_eq!(interval.resets_at, Some(1_700_003_600.0));
        // Status 3 is an unlimited window.
        let weekly = &report.buckets[1];
        assert_eq!(weekly.id, "MiniMax-M2:weekly");
        assert_eq!(weekly.label, "Weekly");
        assert_eq!(weekly.remaining, Some(100.0));
        assert_eq!(weekly.period.as_deref(), Some("Unlimited"));
        assert_eq!(weekly.unit, UsageUnit::Percent);

        // A balance payload instead.
        let payload = object(vec![
            ("available_amount", s("10.00")),
            ("cash_balance", n(5.0)),
            ("base_resp", object(vec![("status_code", n(1.0))])),
        ]);
        assert_eq!(
            normalize_provider_usage_payload("minimax-cn", &payload, 0.0).unwrap_err(),
            "MiniMax returned an unsuccessful response."
        );
        let payload = object(vec![
            ("available_amount", s("10.00")),
            ("cash_balance", n(5.0)),
        ]);
        let report = normalize_provider_usage_payload("minimax-cn", &payload, 0.0).unwrap();
        let ids: Vec<&str> = report
            .metrics
            .iter()
            .map(|metric| metric.id.as_str())
            .collect();
        assert_eq!(ids, vec!["available", "cash"]);
        assert_eq!(report.metrics[0].currency.as_deref(), Some("CNY"));
        assert_eq!(
            normalize_provider_usage_payload("minimax", &object(vec![]), 0.0).unwrap_err(),
            "MiniMax returned no balance data."
        );
        let payload = object(vec![("model_remains", array(vec![object(vec![])]))]);
        assert_eq!(
            normalize_provider_usage_payload("minimax", &payload, 0.0).unwrap_err(),
            "MiniMax returned no quota data."
        );
    }

    #[test]
    fn the_opencode_go_windows_are_read() {
        let payload = object(vec![(
            "usage",
            object(vec![
                (
                    "rolling",
                    object(vec![
                        ("percent", n(30.0)),
                        ("resetsAt", n(1_700_000_000_000.0)),
                    ]),
                ),
                ("weekly", object(vec![("usagePercent", n(120.0))])),
                ("monthly", object(vec![("usage_percent", s("50"))])),
                ("other", object(vec![("nothing", n(1.0))])),
            ]),
        )]);
        let report = normalize_provider_usage_payload("opencode-go", &payload, 0.0).unwrap();
        let ids: Vec<&str> = report
            .buckets
            .iter()
            .map(|bucket| bucket.id.as_str())
            .collect();
        assert_eq!(ids, vec!["rolling", "weekly", "monthly"]);
        assert_eq!(report.buckets[0].label, "Rolling");
        assert_eq!(report.buckets[0].used, Some(30.0));
        assert_eq!(report.buckets[0].resets_at, Some(1_700_000_000.0));
        assert_eq!(report.buckets[1].label, "Weekly");
        assert_eq!(report.buckets[1].used, Some(100.0), "clamped");
        assert_eq!(report.buckets[2].used, Some(50.0));
        // Without a `usage` record the payload itself is read.
        let payload = object(vec![("rolling", object(vec![("percent", n(10.0))]))]);
        let report = normalize_provider_usage_payload("opencode-go", &payload, 0.0).unwrap();
        assert_eq!(report.buckets[0].id, "rolling");
        assert_eq!(
            normalize_provider_usage_payload("opencode-go", &object(vec![]), 0.0).unwrap_err(),
            "OpenCode Go returned no usage data."
        );
    }

    #[test]
    fn the_kimi_quota_and_rate_limits_are_read() {
        let payload = object(vec![
            (
                "usage",
                object(vec![
                    ("limit", s("1000")),
                    ("used", s("250")),
                    ("resetTime", s("2023-11-14T22:13:20Z")),
                ]),
            ),
            (
                "limits",
                array(vec![
                    object(vec![
                        (
                            "window",
                            object(vec![
                                ("duration", n(5.0)),
                                ("timeUnit", s("TIME_UNIT_HOUR")),
                            ]),
                        ),
                        (
                            "detail",
                            object(vec![("limit", n(100.0)), ("remaining", n(80.0))]),
                        ),
                    ]),
                    object(vec![
                        (
                            "window",
                            object(vec![("duration", n(7.0)), ("timeUnit", s("TIME_UNIT_DAY"))]),
                        ),
                        ("detail", object(vec![("limit", n(10.0)), ("used", n(4.0))])),
                    ]),
                ]),
            ),
            ("parallel", object(vec![("limit", s("4"))])),
            (
                "user",
                object(vec![(
                    "membership",
                    object(vec![("level", s("LEVEL_PRO"))]),
                )]),
            ),
        ]);
        let report = normalize_provider_usage_payload("kimi-coding", &payload, 0.0).unwrap();
        assert_eq!(report.provider_name, "Kimi For Coding");
        let ids: Vec<&str> = report
            .buckets
            .iter()
            .map(|bucket| bucket.id.as_str())
            .collect();
        assert_eq!(ids, vec!["usage", "limit-0", "limit-1"]);
        let overall = &report.buckets[0];
        assert_eq!(overall.label, "Overall");
        assert_eq!(overall.limit, Some(1_000.0));
        assert_eq!(overall.used, Some(250.0));
        assert_eq!(overall.remaining, Some(750.0));
        assert_eq!(overall.resets_at, Some(1_700_000_000.0));
        assert_eq!(overall.window_minutes, None);
        assert_eq!(report.buckets[1].label, "5h");
        assert_eq!(report.buckets[1].window_minutes, Some(300.0));
        assert_eq!(
            report.buckets[1].used,
            Some(20.0),
            "used is limit minus remaining"
        );
        assert_eq!(report.buckets[2].label, "Weekly");
        assert_eq!(report.buckets[2].used, Some(4.0));
        assert_eq!(report.buckets[2].remaining, Some(6.0));
        let metric_ids: Vec<&str> = report
            .metrics
            .iter()
            .map(|metric| metric.id.as_str())
            .collect();
        assert_eq!(metric_ids, vec!["parallel", "membership"]);
        assert_eq!(report.metrics[0].value, UsageMetricValue::Number(4.0));
        assert_eq!(
            report.metrics[1].value,
            UsageMetricValue::Text("PRO".to_string()),
            "the LEVEL_ prefix goes"
        );
        assert_eq!(
            normalize_provider_usage_payload("kimi-coding", &object(vec![]), 0.0).unwrap_err(),
            "Kimi returned no usage data."
        );
    }

    /// A host whose provider, credentials and endpoint answer the test sets up.
    struct FakeHost {
        provider: Option<UsageProvider>,
        auth: Result<Option<UsageAuth>, String>,
        now: f64,
        response: Result<UsageHttpResponse, String>,
        fetched: std::cell::RefCell<Vec<(String, Vec<(String, String)>)>>,
    }

    impl FakeHost {
        fn new(provider: Option<UsageProvider>, response: UsageHttpResponse) -> Self {
            Self {
                provider,
                auth: Ok(None),
                now: 1_700_000_000_000.0,
                response: Ok(response),
                fetched: std::cell::RefCell::new(Vec::new()),
            }
        }

        fn official(provider_id: &str) -> Self {
            let base_url = endpoint_of(provider_id).map(|endpoint| endpoint.to_string());
            Self::new(
                Some(UsageProvider {
                    base_url,
                    first_model_base_url: None,
                }),
                UsageHttpResponse {
                    ok: true,
                    status: 200,
                    body: "{}".to_string(),
                },
            )
        }
    }

    impl ProviderUsageHost for FakeHost {
        fn provider(&self, _provider_id: &str) -> Option<UsageProvider> {
            self.provider.clone()
        }

        fn auth(&self, _provider_id: &str) -> Result<Option<UsageAuth>, String> {
            self.auth.clone()
        }

        fn now_ms(&self) -> f64 {
            self.now
        }

        fn fetch(
            &self,
            url: &str,
            headers: &[(String, String)],
            timeout_ms: u64,
        ) -> Result<UsageHttpResponse, String> {
            assert_eq!(timeout_ms, USAGE_FETCH_TIMEOUT_MS);
            self.fetched
                .borrow_mut()
                .push((url.to_string(), headers.to_vec()));
            self.response.clone()
        }

        fn parse(&self, body: &str) -> Result<ConfigValue, String> {
            parse(body)
        }
    }

    fn auth_with(api_key: Option<&str>, headers: Vec<(&str, Option<&str>)>) -> UsageAuth {
        UsageAuth {
            api_key: api_key.map(|key| key.to_string()),
            headers: headers
                .into_iter()
                .map(|(name, value)| (name.to_string(), value.map(|value| value.to_string())))
                .collect(),
            base_url: None,
        }
    }

    #[test]
    fn the_request_carries_the_credentials_it_was_given() {
        let host = FakeHost::official("deepseek");
        let auth = auth_with(
            Some("sk-1"),
            vec![("X-Team", Some("acme")), ("X-Gone", None)],
        );
        let payload = fetch_json("deepseek", &auth, &host).unwrap();
        assert_eq!(payload, object(vec![]));
        let fetched = host.fetched.borrow();
        assert_eq!(fetched[0].0, "https://api.deepseek.com/user/balance");
        assert_eq!(
            fetched[0].1,
            vec![
                ("x-team".to_string(), "acme".to_string()),
                ("authorization".to_string(), "Bearer sk-1".to_string()),
            ],
            "a null header is dropped and the key becomes a bearer token"
        );
        // A header that already authorizes is not overridden.
        let host = FakeHost::official("deepseek");
        let auth = auth_with(Some("sk-1"), vec![("Authorization", Some("Token t-1"))]);
        fetch_json("deepseek", &auth, &host).unwrap();
        let headers = host.fetched.borrow()[0].1.clone();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].1, "Token t-1");
    }

    #[test]
    fn a_minimax_endpoint_depends_on_the_token_kind() {
        let host = FakeHost::official("minimax");
        let auth = auth_with(Some("sk-api-1"), vec![]);
        fetch_json("minimax", &auth, &host).unwrap();
        assert_eq!(
            host.fetched.borrow()[0].0,
            "https://api.minimax.io/account/query_balance"
        );
        // The header wins over the API key.
        let host = FakeHost::official("minimax-cn");
        let auth = UsageAuth {
            api_key: Some("sk-api-2".to_string()),
            headers: vec![(
                "authorization".to_string(),
                Some("Bearer sk-plain".to_string()),
            )],
            base_url: None,
        };
        fetch_json("minimax-cn", &auth, &host).unwrap();
        assert_eq!(
            host.fetched.borrow()[0].0,
            "https://api.minimaxi.com/v1/token_plan/remains"
        );
        // Any other provider's endpoint is its own.
        let host = FakeHost::official("openrouter");
        fetch_json("openrouter", &auth_with(None, vec![]), &host).unwrap();
        assert_eq!(
            host.fetched.borrow()[0].0,
            "https://openrouter.ai/api/v1/key"
        );
    }

    #[test]
    fn an_answer_that_cannot_be_used_is_an_error() {
        let host = FakeHost::official("deepseek");
        let mut auth = auth_with(None, vec![]);
        auth.base_url = Some("https://gateway.invalid".to_string());
        assert_eq!(
            fetch_json("deepseek", &auth, &host).unwrap_err(),
            "A custom provider origin cannot be used for official usage queries."
        );
        assert!(host.fetched.borrow().is_empty());
        // An official base URL in the credentials is fine.
        let mut auth = auth_with(None, vec![]);
        auth.base_url = Some("https://api.deepseek.com".to_string());
        assert!(fetch_json("deepseek", &auth, &host).is_ok());

        let too_large = FakeHost::new(
            Some(UsageProvider {
                base_url: Some("https://api.deepseek.com".to_string()),
                first_model_base_url: None,
            }),
            UsageHttpResponse {
                ok: true,
                status: 200,
                body: " ".repeat(USAGE_RESPONSE_MAX_BYTES + 1),
            },
        );
        assert_eq!(
            fetch_json("deepseek", &auth_with(None, vec![]), &too_large).unwrap_err(),
            "Usage response was too large."
        );
        let failed = FakeHost::new(
            Some(UsageProvider {
                base_url: Some("https://api.deepseek.com".to_string()),
                first_model_base_url: None,
            }),
            UsageHttpResponse {
                ok: false,
                status: 500,
                body: "oops".to_string(),
            },
        );
        assert_eq!(
            fetch_json("deepseek", &auth_with(None, vec![]), &failed).unwrap_err(),
            "Usage endpoint returned 500."
        );
        let not_an_object = FakeHost::new(
            Some(UsageProvider {
                base_url: Some("https://api.deepseek.com".to_string()),
                first_model_base_url: None,
            }),
            UsageHttpResponse {
                ok: true,
                status: 200,
                body: "[]".to_string(),
            },
        );
        assert_eq!(
            fetch_json("deepseek", &auth_with(None, vec![]), &not_an_object).unwrap_err(),
            "Usage response was not an object."
        );
    }

    #[test]
    fn a_query_needs_an_official_provider_with_credentials() {
        let query_failed = "The provider usage query failed.";
        // A provider pi does not know.
        let host = FakeHost::new(None, UsageHttpResponse::default());
        let result = query_provider_usage("deepseek", &host);
        assert_eq!(result.status(), "query-failed");
        assert_eq!(result.message(), Some(query_failed));
        assert_eq!(result.provider_id(), "deepseek");
        // A custom provider origin.
        let host = FakeHost::new(
            Some(UsageProvider {
                base_url: Some("https://gateway.invalid".to_string()),
                first_model_base_url: None,
            }),
            UsageHttpResponse::default(),
        );
        assert_eq!(
            query_provider_usage("deepseek", &host).status(),
            "query-failed"
        );
        // The first model's base URL stands in for a catalog provider.
        let mut host = FakeHost::new(
            Some(UsageProvider {
                base_url: None,
                first_model_base_url: Some("https://api.deepseek.com".to_string()),
            }),
            UsageHttpResponse {
                ok: true,
                status: 200,
                body: "{\"is_available\":true,\"balance_infos\":[{\"currency\":\"USD\",\"total_balance\":\"1.00\"}]}"
                    .to_string(),
            },
        );
        host.auth = Ok(Some(auth_with(Some("sk-1"), vec![])));
        let result = query_provider_usage("deepseek", &host);
        assert_eq!(result.status(), "ready");
        assert_eq!(result.message(), None);
        match result {
            ProviderUsageResult::Ready {
                provider_id,
                report,
            } => {
                assert_eq!(provider_id, "deepseek");
                assert_eq!(report.captured_at, host.now);
                assert_eq!(report.metrics.len(), 2);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_query_without_credentials_or_with_a_failure_is_reported() {
        let mut host = FakeHost::official("deepseek");
        host.auth = Err("auth.json is damaged".to_string());
        let result = query_provider_usage("deepseek", &host);
        assert_eq!(result.status(), "auth-unavailable");
        assert_eq!(
            result.message(),
            Some("Provider authentication is unavailable.")
        );
        // Nothing resolved: the user has not connected the provider.
        let mut host = FakeHost::official("deepseek");
        host.auth = Ok(None);
        let result = query_provider_usage("deepseek", &host);
        assert_eq!(result.status(), "auth-unavailable");
        assert_eq!(
            result.message(),
            Some("Connect this provider before querying usage.")
        );
        assert!(host.fetched.borrow().is_empty(), "no request is made");
        // The request failed.
        let mut host = FakeHost::official("deepseek");
        host.auth = Ok(Some(auth_with(Some("sk-1"), vec![])));
        host.response = Err("network down".to_string());
        assert_eq!(
            query_provider_usage("deepseek", &host).status(),
            "query-failed"
        );
        // The answer could not be read into a report.
        let mut host = FakeHost::official("deepseek");
        host.auth = Ok(Some(auth_with(Some("sk-1"), vec![])));
        host.response = Ok(UsageHttpResponse {
            ok: true,
            status: 200,
            body: "{}".to_string(),
        });
        let result = query_provider_usage("deepseek", &host);
        assert_eq!(result.status(), "query-failed");
        assert_eq!(result.message(), Some("The provider usage query failed."));
        // An unknown provider id never reaches the endpoints.
        assert_eq!(
            normalize_provider_usage_payload("acme", &object(vec![]), 0.0).unwrap_err(),
            "Unknown usage provider: acme"
        );
    }
}

#[cfg(test)]
mod provider_usage_depth_tests {
    //! `windowLabel()`, `clamp()`, `Date.parse()`'s forms and the official-origin rule, from
    //! `provider-usage.ts`.
    use super::*;

    #[test]
    fn a_window_is_labelled_by_its_size() {
        // `!seconds || seconds <= 0` is `Limit`.
        assert_eq!(window_label(None), "Limit");
        assert_eq!(window_label(Some(0.0)), "Limit");
        assert_eq!(window_label(Some(-60.0)), "Limit");
        // Minutes below an hour.
        assert_eq!(window_label(Some(600.0)), "10m");
        assert_eq!(window_label(Some(90.0)), "2m", "Math.ceil(1.5)");
        // Hours from a week's worth down.
        assert_eq!(window_label(Some(3_600.0)), "1h");
        assert_eq!(window_label(Some(5_400.0)), "2h", "Math.round(1.5)");
        assert_eq!(window_label(Some(604_800.0)), "Weekly");
        assert_eq!(window_label(Some(10_079.0 * 60.0)), "Weekly");
        assert_eq!(window_label(Some(10_078.0 * 60.0)), "168h");
    }

    #[test]
    fn a_percentage_is_between_zero_and_a_hundred() {
        assert_eq!(clamp(-5.0), 0.0);
        assert_eq!(clamp(0.0), 0.0);
        assert_eq!(clamp(42.5), 42.5);
        assert_eq!(clamp(100.0), 100.0);
        assert_eq!(clamp(140.0), 100.0);
    }

    #[test]
    fn a_date_is_read_in_the_forms_the_endpoints_send() {
        // 2024-01-01T00:00:00Z is 1_704_067_200_000 ms.
        assert_eq!(
            date_parse_ms("2024-01-01T00:00:00Z"),
            Some(1_704_067_200_000.0)
        );
        assert_eq!(
            date_parse_ms("2024-01-01T00:00:00.000Z"),
            Some(1_704_067_200_000.0)
        );
        // A bare date is midnight UTC.
        assert_eq!(date_parse_ms("2024-01-01"), Some(1_704_067_200_000.0));
        // An offset moves the instant.
        assert_eq!(
            date_parse_ms("2024-01-01T01:00:00+01:00"),
            Some(1_704_067_200_000.0)
        );
        assert_eq!(
            date_parse_ms("2023-12-31T19:00:00-05:00"),
            Some(1_704_067_200_000.0)
        );
        // No seconds.
        assert_eq!(
            date_parse_ms("2024-01-01T00:01Z"),
            Some(1_704_067_260_000.0)
        );
        // What is not a date is not read.
        assert_eq!(date_parse_ms(""), None);
        assert_eq!(date_parse_ms("yesterday"), None);
        assert_eq!(date_parse_ms("2024-13-01T00:00:00Z"), None);
        assert_eq!(date_parse_ms("2024-01-32"), None);
        assert_eq!(date_parse_ms("2024-01-01T00:00:00Z trailing"), None);
    }

    #[test]
    fn only_the_providers_own_origin_may_answer_its_usage() {
        // `new URL(baseUrl).origin === new URL(ENDPOINTS[id]).origin`.
        assert!(is_official_provider_usage_origin(
            "openrouter",
            Some("https://openrouter.ai/api/v1")
        ));
        assert!(is_official_provider_usage_origin(
            "deepseek",
            Some("https://api.deepseek.com")
        ));
        // Another origin, a missing one, or a provider without an endpoint.
        assert!(!is_official_provider_usage_origin(
            "openrouter",
            Some("https://gateway.invalid/api/v1")
        ));
        assert!(!is_official_provider_usage_origin("openrouter", None));
        assert!(!is_official_provider_usage_origin(
            "acme",
            Some("https://acme.invalid")
        ));
        // The scheme is part of the origin.
        assert!(!is_official_provider_usage_origin(
            "openrouter",
            Some("http://openrouter.ai")
        ));
    }

    #[test]
    fn a_provider_without_a_name_is_shown_as_its_id() {
        assert_eq!(provider_name_of("openrouter"), "OpenRouter");
        assert_eq!(provider_name_of("acme"), "acme");
        assert_eq!(
            endpoint_of("openrouter"),
            Some("https://openrouter.ai/api/v1/key")
        );
        assert_eq!(endpoint_of("acme"), None);
        assert_eq!(ENDPOINTS.len(), 10);
    }
}
