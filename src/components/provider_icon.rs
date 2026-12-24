//! Translated from pi-web components/ProviderIcon.tsx (icon core).

pub const PROVIDER_ICON_BORDER_RADIUS: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_icon_matches_source() {
        assert_eq!(PROVIDER_ICON_BORDER_RADIUS, 4.0);
    }
}

pub const PROVIDER_ICONS: [(&str,&str,bool);44] = [
    ("anthropic","anthropic",false),("openai","openai",false),("openai-codex","openai",false),
    ("google","google",true),("google-vertex","google",true),("google-ai-ultra","google",true),
    ("ant-ling","antgroup",true),("deepseek","deepseek",true),("groq","groq",false),
    ("llama.cpp","llama-cpp",false),("mistral","mistral",true),("moonshotai","moonshot",false),
    ("moonshotai-cn","moonshot",false),("moonshot","moonshot",false),("minimax","minimax",true),
    ("minimax-cn","minimax",true),("fireworks","fireworks",true),("huggingface","huggingface",true),
    ("cerebras","cerebras",true),("openrouter","openrouter",false),("xai","xai",false),
    ("cloudflare-ai-gateway","cloudflare",true),("cloudflare-workers-ai","cloudflare",true),
    ("vercel-ai-gateway","vercel",false),("github-copilot","githubcopilot",false),
    ("amazon-bedrock","aws",true),("azure","azure",true),("azure-openai-responses","azure",true),
    ("kimi-coding","kimi",true),("nvidia","nvidia",true),("opencode","opencode",false),
    ("opencode-go","opencode",false),("qwen","qwen",true),("xiaomi","xiaomimimo",false),
    ("xiaomi-token-plan-ams","xiaomimimo",false),("xiaomi-token-plan-cn","xiaomimimo",false),
    ("xiaomi-token-plan-sgp","xiaomimimo",false),("zai","zai",false),("zai-coding-cn","zai",false),
    ("zhipu","zhipu",true),("cohere","cohere",true),("perplexity","perplexity",true),
    ("together","together",true),("grok","grok",false),
];
pub fn provider_icon(id:&str)->Option<(&'static str,bool)>{
    PROVIDER_ICONS.iter().find(|(key,_,_)|*key==id).map(|(_,symbol,color)|(*symbol,*color))
}
pub fn provider_icon_label(id:&str)->String{
    let label:String=id.split(['-','_']).filter(|part|!part.is_empty()).take(2)
        .filter_map(|part|part.chars().next()).collect::<String>().to_uppercase();
    if label.is_empty() { "?".to_string() } else { label }
}
pub fn provider_icon_font_size(size:f32)->f32{ 8.0f32.max((size*0.42).floor()) }
#[cfg(test)]
mod provider_icon_extra_tests {
    use super::*;
    #[test]
    fn icons_and_label_match_source() {
        assert_eq!(provider_icon("openai-codex"),Some(("openai",false)));
        assert_eq!(provider_icon("google"),Some(("google",true)));
        assert_eq!(provider_icon("unknown"),None);
        assert_eq!(provider_icon_label("my-provider-x"),"MP");
        assert_eq!(provider_icon_label(""),"?");
    }
}
