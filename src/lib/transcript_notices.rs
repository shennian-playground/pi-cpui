//! Translated from pi-web lib/transcript-notices.ts.

pub const NOTICE_SETTING_KEYS: [&str; 4] = ["cacheMisses", "cacheWarming", "compactionCosts", "reasoningDrops"];
pub const TRANSCRIPT_NOTICES_KEY: &str = "transcriptNotices";

pub fn format_notice_tokens(count: u64) -> String {
    if count < 1000 {
        count.to_string()
    } else if count < 10_000 {
        format!("{:.1}k", count as f64 / 1000.0)
    } else if count < 1_000_000 {
        format!("{}k", (count as f64 / 1000.0).round() as u64)
    } else if count < 10_000_000 {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    } else {
        format!("{}M", (count as f64 / 1_000_000.0).round() as u64)
    }
}

pub fn format_notice_cost(cost: f64) -> Option<String> {
    (cost >= 0.01).then(|| format!("${cost:.2}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notices_match_source() {
        assert_eq!(format_notice_tokens(8500), "8.5k");
        assert_eq!(format_notice_tokens(1_200_000), "1.2M");
        assert_eq!(format_notice_cost(0.001), None);
    }
}
