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

pub fn notice_setting_of_kind(kind:&str)->Option<&'static str>{
    match kind {
        "cache_miss"=>Some("cacheMisses"),
        "cache_warm"=>Some("cacheWarming"),
        "summary_cost"=>Some("compactionCosts"),
        "reasoning_dropped"=>Some("reasoningDrops"),
        _=>None,
    }
}
pub fn is_notice_setting_key(value:&str)->bool{ NOTICE_SETTING_KEYS.contains(&value) }
pub fn format_cache_warm_cost(cost:f64)->String{
    let fixed=format!("{:.6}",cost);
    let trimmed=if fixed.contains('.') {
        let mut value=fixed.trim_end_matches('0').to_string();
        let decimals=value.split('.').nth(1).map(|part|part.len()).unwrap_or(0);
        while value.split('.').nth(1).map(|part|part.len()).unwrap_or(0)<3 {
            value.push('0');
        }
        let _=decimals;
        value
    } else { fixed };
    format!("${}",trimmed)
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct CacheMissSummary {
    pub count: usize,
    pub missed_tokens: u64,
    pub missed_cost: f64,
}
pub fn summarize_cache_misses(notices:&[(bool,u64,f64)])->Option<CacheMissSummary>{
    let mut summary:Option<CacheMissSummary>=None;
    for (is_cache_miss,tokens,cost) in notices {
        if !is_cache_miss { continue; }
        let entry=summary.get_or_insert(CacheMissSummary{count:0,missed_tokens:0,missed_cost:0.0});
        entry.count+=1;
        entry.missed_tokens+=tokens;
        entry.missed_cost+=cost;
    }
    summary
}
#[cfg(test)]
mod transcript_notices_extra_tests {
    use super::*;
    #[test]
    fn settings_and_costs_match_source() {
        assert_eq!(notice_setting_of_kind("cache_miss"),Some("cacheMisses"));
        assert!(is_notice_setting_key("reasoningDrops"));
        assert_eq!(format_cache_warm_cost(0.001200),"$0.0012");
        assert_eq!(format_cache_warm_cost(0.01),"$0.010");
        let summary=summarize_cache_misses(&[(true,100,0.5),(false,999,9.0),(true,50,0.25)]).unwrap();
        assert_eq!(summary.count,2);
        assert_eq!(summary.missed_tokens,150);
    }
}
