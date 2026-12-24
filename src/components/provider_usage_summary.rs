//! Translated from pi-web components/ProviderUsageSummary.tsx (summary core).
//!
//! A provider's quota as the settings dialog shows it: the last answer, kept in
//! localStorage, refreshed on demand, and laid out as label/value pairs.

/// The component's name.
pub const PROVIDER_USAGE_SUMMARY_COMPONENT: &str = "ProviderUsageSummary";

/// `const STORAGE_PREFIX = "pi-web:provider-usage:"`.
pub const STORAGE_PREFIX: &str = "pi-web:provider-usage:";

/// The three response states.
pub const USAGE_READY: &str = "ready";
pub const USAGE_AUTH_UNAVAILABLE: &str = "auth-unavailable";
pub const USAGE_QUERY_FAILED: &str = "query-failed";

/// The i18n keys the summary renders.
pub const USAGE_KEY_USAGE: &str = "providerUsage.usage";
pub const USAGE_KEY_REFRESH: &str = "providerUsage.refresh";
pub const USAGE_KEY_REFRESHING: &str = "providerUsage.refreshing";
pub const USAGE_KEY_UPDATED: &str = "providerUsage.updated";
pub const USAGE_KEY_NOT_QUERIED: &str = "providerUsage.notQueried";
pub const USAGE_KEY_AVAILABLE: &str = "providerUsage.available";
pub const USAGE_KEY_QUERY_FAILED: &str = "providerUsage.queryFailed";

/// `fetch("/api/provider-usage/query", { method: "POST", ... })`.
pub const USAGE_QUERY_ENDPOINT: &str = "/api/provider-usage/query";
pub const USAGE_QUERY_METHOD: &str = "POST";
pub const USAGE_QUERY_CONTENT_TYPE: &str = "application/json";

/// `if (!isProviderUsageId(providerId)) return null` — the summary is only
/// drawn for a provider whose usage can be asked for.
pub fn provider_usage_shown(is_usage_provider: bool) -> bool {
    is_usage_provider
}

/// The localStorage key for a provider's last answer.
pub fn provider_usage_storage_key(provider_id: &str) -> String {
    format!("{}{}", STORAGE_PREFIX, provider_id)
}

/// A cached snapshot is used only when it is a ready answer with both report
/// lists: `parsed?.status === "ready" && parsed.report &&
/// Array.isArray(parsed.report.buckets) && Array.isArray(parsed.report.metrics)`.
pub fn usage_cache_usable(
    status: &str,
    has_report: bool,
    buckets_is_array: bool,
    metrics_is_array: bool,
) -> bool {
    status == USAGE_READY && has_report && buckets_is_array && metrics_is_array
}

/// A JSON.parse failure clears the bad entry rather than showing it.
pub fn usage_cache_clear_on_parse_error(parse_failed: bool) -> bool {
    parse_failed
}

/// `report = snapshot?.status === "ready" ? snapshot.report : undefined`.
pub fn usage_report_shown(status: Option<&str>) -> bool {
    status == Some(USAGE_READY)
}

/// The refresh button is disabled while the provider is disabled or a query is
/// running: `disabled={!enabled || querying}`.
pub fn usage_refresh_disabled(enabled: bool, querying: bool) -> bool {
    !enabled || querying
}

/// The button's title key: `t(querying ? "refreshing" : "refresh")`.
pub fn usage_refresh_key(querying: bool) -> &'static str {
    if querying {
        USAGE_KEY_REFRESHING
    } else {
        USAGE_KEY_REFRESH
    }
}

/// The refresh checkmark stays for 2000 ms.
pub const USAGE_REFRESH_DONE_MS: u64 = 2_000;

/// What one query produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageQueryOutcome {
    /// `!response.ok` — throw `result.error ?? `HTTP ${status}``.
    HttpError,
    /// `result.status === "ready"` — show and store the answer.
    Ready,
    /// Any other status — show `result.message ?? t("queryFailed")`.
    NotReady,
}

/// `if (!response.ok) throw ...; if (result.status === "ready") ... else ...`.
pub fn usage_query_outcome(ok: bool, status: &str) -> UsageQueryOutcome {
    if !ok {
        return UsageQueryOutcome::HttpError;
    }
    if status == USAGE_READY {
        UsageQueryOutcome::Ready
    } else {
        UsageQueryOutcome::NotReady
    }
}

/// `result.error ?? `HTTP ${response.status}``.
pub fn usage_http_error(error: Option<&str>, status: u16) -> String {
    match error {
        Some(error) => error.to_string(),
        None => format!("HTTP {}", status),
    }
}

/// `result.message ?? t("providerUsage.queryFailed")`.
pub fn usage_not_ready_message(message: Option<&str>) -> String {
    match message {
        Some(message) => message.to_string(),
        None => USAGE_KEY_QUERY_FAILED.to_string(),
    }
}

/// `caught instanceof Error ? caught.message : t("providerUsage.queryFailed")`.
pub fn usage_caught_message(is_error: bool, message: &str) -> String {
    if is_error {
        message.to_string()
    } else {
        USAGE_KEY_QUERY_FAILED.to_string()
    }
}

/// `formatAmount(value)`: an undefined amount reads `-`, a whole number without
/// decimals, anything else with two.
pub fn format_usage_amount(value: Option<f64>) -> String {
    match value {
        None => "-".to_string(),
        Some(amount) if amount.is_finite() && amount.fract() == 0.0 => {
            format!("{}", amount as i64)
        }
        Some(amount) => format!("{amount:.2}"),
    }
}

/// `formatBucket(bucket, availableLabel)`.
pub fn format_bucket(
    unit: &str,
    remaining: Option<f64>,
    limit: Option<f64>,
    resets_at: Option<f64>,
    currency: Option<&str>,
    period: Option<&str>,
    available_label: &str,
) -> String {
    if unit == "percent" {
        if let Some(remaining) = remaining {
            // `bucket.resetsAt ? ... : ""` — epoch zero reads as no reset.
            let reset = match resets_at {
                Some(resets_at) if resets_at != 0.0 => format!(" / {}", format_reset(resets_at)),
                _ => String::new(),
            };
            return format!("{}%{reset}", remaining.round() as i64);
        }
    }
    if unit == "currency" {
        let prefix = if currency == Some("CNY") { "CNY " } else { "$" };
        return format!("{prefix}{}", format_usage_amount(remaining.or(limit)));
    }
    if let (Some(remaining), Some(limit)) = (remaining, limit) {
        return format!(
            "{} / {}",
            format_usage_amount(Some(remaining)),
            format_usage_amount(Some(limit))
        );
    }
    period.unwrap_or(available_label).to_string()
}

/// `formatMetric(metric)`: `String(metric.value)`, prefixed for a currency.
pub fn format_metric(unit: Option<&str>, currency: Option<&str>, value: &str) -> String {
    if unit == Some("currency") {
        let prefix = if currency == Some("CNY") { "CNY " } else { "$" };
        return format!("{prefix}{value}");
    }
    value.to_string()
}

/// `formatReset(seconds)`: a locale date from epoch seconds. The formatting is
/// the renderer's; the unit conversion is `* 1_000`.
pub fn format_reset_seconds(seconds: f64) -> f64 {
    seconds * 1_000.0
}

fn format_reset(seconds: f64) -> String {
    format!("{}", format_reset_seconds(seconds))
}

/// A bucket's label: `groupLabel ? `${groupLabel} / ${label}` : label`.
pub fn format_bucket_label(label: &str, group_label: Option<&str>) -> String {
    match group_label {
        Some(group) if !group.is_empty() => format!("{} / {}", group, label),
        _ => label.to_string(),
    }
}

/// The summary's fixed layout numbers.
pub const USAGE_SECTION_PADDING_TOP: f32 = 10.0;
pub const USAGE_SECTION_GAP: f32 = 10.0;
pub const USAGE_HEADER_GAP: f32 = 8.0;
pub const USAGE_TITLE_FONT_SIZE: f32 = 13.0;
pub const USAGE_TITLE_LINE_HEIGHT: f32 = 1.35;
pub const USAGE_REFRESH_BUTTON_WIDTH: f32 = 32.0;
pub const USAGE_REFRESH_BUTTON_HEIGHT: f32 = 30.0;
pub const USAGE_REFRESH_RADIUS: f32 = 5.0;
pub const USAGE_REFRESH_ICON_SIZE: f32 = 14.0;
pub const USAGE_UPDATED_FONT_SIZE: f32 = 11.0;
pub const USAGE_NOT_QUERIED_FONT_SIZE: f32 = 12.0;
pub const USAGE_GRID_LABEL_WIDTH: f32 = 180.0;
pub const USAGE_GRID_COLUMN_GAP: f32 = 14.0;
pub const USAGE_GRID_ROW_GAP: f32 = 8.0;
pub const USAGE_GRID_MAX_WIDTH: f32 = 420.0;
pub const USAGE_GRID_FONT_SIZE: f32 = 12.0;
pub const USAGE_SPIN_MS: u64 = 800;
pub const USAGE_DISABLED_OPACITY: f32 = 0.6;
pub const USAGE_COLOR_TRANSITION: &str = "color 0.3s";

/// The refresh button's icon colours.
pub const USAGE_REFRESH_COLOR_DONE: &str = "var(--success)";
pub const USAGE_REFRESH_COLOR_IDLE: &str = "var(--text-dim)";

/// The checkmark and the circular arrow, as attribute strings.
pub const USAGE_CHECK_POINTS: &str = "20 6 9 17 4 12";
pub const USAGE_REFRESH_PATH: &str =
    "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8";

/// The grid's columns.
pub const USAGE_GRID_COLUMNS: &str = "180px minmax(0, 1fr)";

// TODO(untranslated): the JSX tree, `useEffect`/`useCallback`/`useRef`,
// `isProviderUsageId` (lib/provider-usage-ids.ts), `formatUpdatedTime`
// (lib/i18n/format.ts) and `toLocaleString` — React rendering and locale date
// formatting are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_usage_summary_matches_source() {
        assert_eq!(PROVIDER_USAGE_SUMMARY_COMPONENT, "ProviderUsageSummary");
        assert_eq!(STORAGE_PREFIX, "pi-web:provider-usage:");
    }
    #[test]
    fn cache_rules() {
        assert!(usage_cache_usable("ready", true, true, true));
        assert!(!usage_cache_usable("query-failed", true, true, true));
        assert!(!usage_cache_usable("ready", false, true, true));
        assert!(!usage_cache_usable("ready", true, false, true));
        assert!(usage_cache_clear_on_parse_error(true));
        assert!(!usage_cache_clear_on_parse_error(false));
        assert!(usage_report_shown(Some("ready")));
        assert!(!usage_report_shown(Some("query-failed")));
        assert!(!usage_report_shown(None));
        assert_eq!(provider_usage_storage_key("openai"), "pi-web:provider-usage:openai");
        assert!(!provider_usage_shown(false));
    }
    #[test]
    fn query_decisions() {
        assert_eq!(usage_query_outcome(false, "ready"), UsageQueryOutcome::HttpError);
        assert_eq!(usage_query_outcome(true, "ready"), UsageQueryOutcome::Ready);
        assert_eq!(
            usage_query_outcome(true, "auth-unavailable"),
            UsageQueryOutcome::NotReady
        );
        assert_eq!(usage_http_error(Some("nope"), 500), "nope");
        assert_eq!(usage_http_error(None, 502), "HTTP 502");
        assert_eq!(usage_not_ready_message(Some("msg")), "msg");
        assert_eq!(usage_not_ready_message(None), "providerUsage.queryFailed");
        assert_eq!(usage_caught_message(true, "boom"), "boom");
        assert_eq!(usage_caught_message(false, ""), "providerUsage.queryFailed");
        assert!(usage_refresh_disabled(false, false));
        assert!(usage_refresh_disabled(true, true));
        assert!(!usage_refresh_disabled(true, false));
        assert_eq!(usage_refresh_key(true), "providerUsage.refreshing");
        assert_eq!(usage_refresh_key(false), "providerUsage.refresh");
        assert_eq!(USAGE_REFRESH_DONE_MS, 2_000);
    }
    #[test]
    fn amounts_and_buckets() {
        assert_eq!(format_usage_amount(None), "-");
        assert_eq!(format_usage_amount(Some(12.0)), "12");
        assert_eq!(format_usage_amount(Some(12.345)), "12.35");
        assert_eq!(format_usage_amount(Some(0.0)), "0");
        assert_eq!(format_bucket("percent", Some(49.6), None, None, None, None, "Available"), "50%");
        assert_eq!(
            format_bucket("percent", Some(50.0), None, Some(60.0), None, None, "Available"),
            "50% / 60000"
        );
        // Epoch zero is falsy in the source, so no reset is shown.
        assert_eq!(
            format_bucket("percent", Some(50.0), None, Some(0.0), None, None, "Available"),
            "50%"
        );
        assert_eq!(
            format_bucket("currency", Some(1.5), None, None, Some("CNY"), None, "Available"),
            "CNY 1.50"
        );
        assert_eq!(
            format_bucket("currency", None, Some(2.0), None, None, None, "Available"),
            "$2"
        );
        assert_eq!(
            format_bucket("count", Some(3.0), Some(10.0), None, None, None, "Available"),
            "3 / 10"
        );
        assert_eq!(
            format_bucket("count", None, None, None, None, Some("day"), "Available"),
            "day"
        );
        assert_eq!(format_bucket("count", None, None, None, None, None, "Available"), "Available");
        assert_eq!(format_metric(Some("currency"), Some("CNY"), "1"), "CNY 1");
        assert_eq!(format_metric(Some("currency"), None, "2"), "$2");
        assert_eq!(format_metric(None, None, "1"), "1");
        assert_eq!(format_reset_seconds(2.0), 2_000.0);
        assert_eq!(format_bucket_label("Day", Some("Claude")), "Claude / Day");
        assert_eq!(format_bucket_label("Day", None), "Day");
        assert_eq!(format_bucket_label("Day", Some("")), "Day");
    }
    #[test]
    fn layout_numbers() {
        assert_eq!(USAGE_SECTION_PADDING_TOP, 10.0);
        assert_eq!(USAGE_TITLE_FONT_SIZE, 13.0);
        assert_eq!(USAGE_REFRESH_BUTTON_WIDTH, 32.0);
        assert_eq!(USAGE_REFRESH_BUTTON_HEIGHT, 30.0);
        assert_eq!(USAGE_GRID_LABEL_WIDTH, 180.0);
        assert_eq!(USAGE_GRID_COLUMN_GAP, 14.0);
        assert_eq!(USAGE_GRID_MAX_WIDTH, 420.0);
        assert_eq!(USAGE_GRID_COLUMNS, "180px minmax(0, 1fr)");
        assert_eq!(USAGE_SPIN_MS, 800);
        assert_eq!(USAGE_DISABLED_OPACITY, 0.6);
        assert_eq!(USAGE_CHECK_POINTS, "20 6 9 17 4 12");
    }
}
