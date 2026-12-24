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
#[cfg(test)]
mod provider_usage_summary_extra_tests {
    use super::*;
    #[test]
    fn usage_rules_match_source() {
        assert_eq!(format_usage_amount(None),"-");
        assert_eq!(format_usage_amount(Some(12.0)),"12");
        assert_eq!(format_usage_amount(Some(12.345)),"12.35");
        assert_eq!(provider_usage_storage_key("openai"),"pi-web:provider-usage:openai");
    }
}
