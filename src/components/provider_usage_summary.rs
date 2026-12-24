//! Translated from pi-web components/ProviderUsageSummary.tsx (summary core).

pub const PROVIDER_USAGE_TITLE_FONT_SIZE: f32 = 13.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_usage_summary_matches_source() {
        assert_eq!(PROVIDER_USAGE_TITLE_FONT_SIZE, 13.0);
    }
}

pub fn format_usage_amount(value:Option<f64>)->String{
    match value {
        None=>"-".to_string(),
        Some(amount) if amount.fract()==0.0=>format!("{}",amount as i64),
        Some(amount)=>format!("{amount:.2}"),
    }
}
pub fn provider_usage_storage_key(provider_id:&str)->String{
    format!("pi-web:provider-usage:{provider_id}")
}

/// The three response states.
pub const USAGE_READY: &str = "ready";
pub const USAGE_AUTH_UNAVAILABLE: &str = "auth-unavailable";
pub const USAGE_QUERY_FAILED: &str = "query-failed";

/// A cached snapshot is used only when it is a ready answer with both report
/// lists.
pub fn usage_cache_usable(
    status: &str,
    has_report: bool,
    buckets_is_array: bool,
    metrics_is_array: bool,
) -> bool {
    status == USAGE_READY && has_report && buckets_is_array && metrics_is_array
}

/// The refresh checkmark stays for 2000 ms.
pub const USAGE_REFRESH_DONE_MS: u64 = 2_000;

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
            let reset = resets_at
                .map(|resets_at| format!(" / {}", format_reset(resets_at)))
                .unwrap_or_default();
            return format!("{}%{reset}", remaining.round() as i64);
        }
    }
    if unit == "currency" {
        let prefix = if currency == Some("CNY") { "CNY " } else { "$" };
        return format!(
            "{prefix}{}",
            format_usage_amount(remaining.or(limit))
        );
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

/// `formatMetric(metric)`.
pub fn format_metric(
    unit: Option<&str>,
    currency: Option<&str>,
    value: &str,
) -> String {
    if unit == Some("currency") {
        let prefix = if currency == Some("CNY") { "CNY " } else { "$" };
        return format!("{prefix}{value}");
    }
    value.to_string()
}

/// `formatReset(seconds)`: a locale date from epoch seconds. The formatting
/// itself is the renderer's; the unit conversion is `* 1_000`.
pub fn format_reset_seconds(seconds: f64) -> f64 {
    seconds * 1_000.0
}

fn format_reset(seconds: f64) -> String {
    format!("{}", format_reset_seconds(seconds))
}

/// The fixed layout numbers in the component.
pub const USAGE_REFRESH_BUTTON_WIDTH: f32 = 32.0;
pub const USAGE_REFRESH_BUTTON_HEIGHT: f32 = 30.0;
pub const USAGE_GRID_LABEL_WIDTH: f32 = 180.0;
pub const USAGE_GRID_GAP: f32 = 14.0;
pub const USAGE_GRID_MAX_WIDTH: f32 = 420.0;
pub const USAGE_SPIN_MS: u64 = 800;
#[cfg(test)]
mod provider_usage_summary_extra_tests {
    use super::*;
    #[test]
    fn usage_rules_match_source() {
        assert_eq!(format_usage_amount(None),"-");
        assert_eq!(format_usage_amount(Some(12.0)),"12");
        assert_eq!(format_usage_amount(Some(12.345)),"12.35");
        assert_eq!(provider_usage_storage_key("openai"),"pi-web:provider-usage:openai");
        assert!(usage_cache_usable("ready", true, true, true));
        assert!(!usage_cache_usable("query-failed", true, true, true));
        assert!(!usage_cache_usable("ready", false, true, true));
        assert_eq!(format_bucket("percent", Some(49.6), None, None, None, None, "Available"), "50%");
        assert_eq!(format_bucket("percent", Some(50.0), None, Some(60.0), None, None, "Available"), "50% / 60000");
        assert_eq!(format_bucket("currency", Some(1.5), None, None, Some("CNY"), None, "Available"), "CNY 1.50");
        assert_eq!(format_bucket("currency", None, Some(2.0), None, None, None, "Available"), "$2");
        assert_eq!(format_bucket("count", Some(3.0), Some(10.0), None, None, None, "Available"), "3 / 10");
        assert_eq!(format_bucket("count", None, None, None, None, Some("day"), "Available"), "day");
        assert_eq!(format_metric(Some("currency"), Some("CNY"), "1"), "CNY 1");
        assert_eq!(format_metric(None, None, "1"), "1");
        assert_eq!(format_reset_seconds(2.0), 2_000.0);
        assert_eq!(USAGE_REFRESH_DONE_MS, 2_000);
        assert_eq!(USAGE_GRID_LABEL_WIDTH, 180.0);
    }
}
