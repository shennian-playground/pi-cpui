//! Translated from pi-web components/ProviderIcon.tsx (icon core).
//!
//! `PROVIDER_ICONS` — which provider id draws which symbol from
//! /provider-icons.svg, and whether it draws in its own colours — and the
//! initials fallback for an id the table does not know.

/// `PROVIDER_ICONS`, in source order: `(provider id, symbol, color)`.
pub const PROVIDER_ICONS: [(&str, &str, bool); 44] = [
    ("anthropic", "anthropic", false),
    ("openai", "openai", false),
    ("openai-codex", "openai", false),
    ("google", "google", true),
    ("google-vertex", "google", true),
    ("google-ai-ultra", "google", true),
    ("ant-ling", "antgroup", true),
    ("deepseek", "deepseek", true),
    ("groq", "groq", false),
    ("llama.cpp", "llama-cpp", false),
    ("mistral", "mistral", true),
    ("moonshotai", "moonshot", false),
    ("moonshotai-cn", "moonshot", false),
    ("moonshot", "moonshot", false),
    ("minimax", "minimax", true),
    ("minimax-cn", "minimax", true),
    ("fireworks", "fireworks", true),
    ("huggingface", "huggingface", true),
    ("cerebras", "cerebras", true),
    ("openrouter", "openrouter", false),
    ("xai", "xai", false),
    ("cloudflare-ai-gateway", "cloudflare", true),
    ("cloudflare-workers-ai", "cloudflare", true),
    ("vercel-ai-gateway", "vercel", false),
    ("github-copilot", "githubcopilot", false),
    ("amazon-bedrock", "aws", true),
    ("azure", "azure", true),
    // pi's id before 1.0.3; a models.json block may still name it.
    ("azure-openai-responses", "azure", true),
    ("kimi-coding", "kimi", true),
    ("nvidia", "nvidia", true),
    ("opencode", "opencode", false),
    ("opencode-go", "opencode", false),
    ("qwen", "qwen", true),
    ("xiaomi", "xiaomimimo", false),
    ("xiaomi-token-plan-ams", "xiaomimimo", false),
    ("xiaomi-token-plan-cn", "xiaomimimo", false),
    ("xiaomi-token-plan-sgp", "xiaomimimo", false),
    ("zai", "zai", false),
    ("zai-coding-cn", "zai", false),
    ("zhipu", "zhipu", true),
    ("cohere", "cohere", true),
    ("perplexity", "perplexity", true),
    ("together", "together", true),
    ("grok", "grok", false),
];

/// The symbol sprite the icons reference.
pub const PROVIDER_ICON_SPRITE: &str = "/provider-icons.svg";

/// `use href={`/provider-icons.svg#${icon.symbol}`}`.
pub fn provider_icon_href(symbol: &str) -> String {
    format!("{}#{}", PROVIDER_ICON_SPRITE, symbol)
}

/// One table entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderIconEntry {
    pub symbol: &'static str,
    /// `fill={icon.color ? undefined : "currentColor"}`.
    pub color: bool,
}

/// `PROVIDER_ICONS[id]`.
pub fn provider_icon(id: &str) -> Option<ProviderIconEntry> {
    PROVIDER_ICONS
        .iter()
        .find(|(key, _, _)| *key == id)
        .map(|(_, symbol, color)| ProviderIconEntry { symbol, color: *color })
}

/// `fill={icon.color ? undefined : "currentColor"}` — a coloured symbol carries
/// its own paint, a monochrome one takes the current text colour.
pub fn provider_icon_fill(entry: &ProviderIconEntry) -> Option<&'static str> {
    if entry.color {
        None
    } else {
        Some("currentColor")
    }
}

/// The fallback label:
/// `id.split(/[-_]/).filter(Boolean).slice(0, 2).map(part => part[0])
/// .join("").toUpperCase() || "?"` — the first letter of each of the first two
/// non-empty parts.
pub fn provider_icon_label(id: &str) -> String {
    if !id.is_ascii() {
        return id.chars().take(2).collect::<String>().to_uppercase();
    }
    let label: String = id
        .split(['-', '_'])
        .filter(|part| !part.is_empty())
        .take(2)
        .filter_map(|part| part.chars().next())
        .collect::<String>()
        .to_uppercase();
    if label.is_empty() {
        "?".to_string()
    } else {
        label
    }
}

/// `fontSize: Math.max(8, Math.floor(size * 0.42))`.
pub fn provider_icon_font_size(size: f64) -> f64 {
    (size * 0.42).floor().max(8.0)
}

/// The fallback badge's style values, in source order.
pub const PROVIDER_ICON_BADGE_BORDER: &str = "1px solid var(--border)";
pub const PROVIDER_ICON_BADGE_RADIUS: u32 = 4;
pub const PROVIDER_ICON_BADGE_COLOR: &str = "var(--text-dim)";
pub const PROVIDER_ICON_BADGE_WEIGHT: u32 = 700;
pub const PROVIDER_ICON_BADGE_LINE_HEIGHT: u32 = 1;

/// The svg's colour: `color: "var(--text-muted)"`.
pub const PROVIDER_ICON_SVG_COLOR: &str = "var(--text-muted)";

// TODO(untranslated): the JSX tree — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icons_are_found_by_id() {
        let anthropic = provider_icon("anthropic").unwrap();
        assert_eq!(anthropic.symbol, "anthropic");
        assert!(!anthropic.color);
        assert_eq!(provider_icon("google").unwrap().symbol, "google");
        assert!(provider_icon("google").unwrap().color);
        // Two ids may share a symbol.
        assert_eq!(provider_icon("openai-codex").unwrap().symbol, "openai");
        assert_eq!(provider_icon("moonshotai-cn").unwrap().symbol, "moonshot");
        assert_eq!(provider_icon("xiaomi-token-plan-cn").unwrap().symbol, "xiaomimimo");
        // pi's id before 1.0.3.
        assert_eq!(provider_icon("azure-openai-responses").unwrap().symbol, "azure");
        assert!(provider_icon("unknown-provider").is_none());
        assert_eq!(PROVIDER_ICONS.len(), 44);
    }
    #[test]
    fn fill_follows_colour() {
        assert_eq!(provider_icon_fill(&provider_icon("openai").unwrap()), Some("currentColor"));
        assert_eq!(provider_icon_fill(&provider_icon("deepseek").unwrap()), None);
        assert_eq!(provider_icon_href("openai"), "/provider-icons.svg#openai");
    }
    #[test]
    fn fallback_labels() {
        assert_eq!(provider_icon_label("my-provider"), "MP");
        assert_eq!(provider_icon_label("my_provider"), "MP");
        assert_eq!(provider_icon_label("solo"), "S");
        assert_eq!(provider_icon_label("a-b-c"), "AB");
        assert_eq!(provider_icon_label("--"), "?");
        assert_eq!(provider_icon_label(""), "?");
        assert_eq!(provider_icon_label("ünï"), "ÜN");
    }
    #[test]
    fn fallback_metrics() {
        assert_eq!(provider_icon_font_size(10.0), 8.0);
        assert_eq!(provider_icon_font_size(20.0), 8.0);
        assert_eq!(provider_icon_font_size(40.0), 16.0);
        assert_eq!(PROVIDER_ICON_BADGE_RADIUS, 4);
        assert_eq!(PROVIDER_ICON_BADGE_WEIGHT, 700);
        assert_eq!(PROVIDER_ICON_BADGE_LINE_HEIGHT, 1);
        assert_eq!(PROVIDER_ICON_SVG_COLOR, "var(--text-muted)");
        assert_eq!(PROVIDER_ICON_BADGE_BORDER, "1px solid var(--border)");
    }
}
