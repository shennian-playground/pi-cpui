//! Translated from pi-web `lib/provider-usage-ids.ts`: the providers whose quota a usage endpoint can
//! report.

pub const PROVIDER_USAGE_IDS_MODULE: &str = "lib/provider-usage-ids.ts";

/// `PROVIDER_USAGE_IDS`: the provider ids `lib/provider-usage.ts` reads usage for.
pub const PROVIDER_USAGE_IDS: [&str; 10] = [
    "openai-codex",
    "deepseek",
    "openrouter",
    "moonshotai",
    "moonshotai-cn",
    "minimax",
    "minimax-cn",
    "vercel-ai-gateway",
    "opencode-go",
    "kimi-coding",
];

/// `isProviderUsageId()`: whether `value` is one of them.
pub fn is_provider_usage_id(value: &str) -> bool {
    PROVIDER_USAGE_IDS.contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_usage_id_is_one_of_the_listed_providers() {
        assert_eq!(PROVIDER_USAGE_IDS.len(), 10);
        assert_eq!(PROVIDER_USAGE_IDS[0], "openai-codex");
        assert_eq!(PROVIDER_USAGE_IDS[9], "kimi-coding");
        assert!(is_provider_usage_id("deepseek"));
        assert!(is_provider_usage_id("moonshotai-cn"));
        assert!(!is_provider_usage_id("openai"));
        assert!(!is_provider_usage_id("DeepSeek"), "ids are exact");
        assert!(!is_provider_usage_id(""));
    }
}
