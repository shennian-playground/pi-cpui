//! Global CPUI fonts, matched to what Chrome resolves for pi-web on this
//! system: Latin UI text = Arial, Han = Noto Sans CJK SC, mono = Noto Sans
//! Mono (the web's --font-noto-mono), via CDP CSS.getPlatformFontsForNode.

use cpui::{FontSet, FontSpec};

pub fn font_set() -> FontSet {
    let mut fonts = FontSet::default();
    // Settings font names (font:ui / font:mono in pi-cpui-settings.json)
    // lead the stacks; the matched defaults stay as fallback. Applied
    // at startup, like the web's CSS variables on reload.
    let cfg_text = |key: &str| -> Option<String> {
        let path = format!("{}/pi-cpui-settings.json", crate::agent_dir());
        let text = std::fs::read_to_string(path).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        value.get("texts")?.get(key)?.as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    fonts.ui = cfg_text("font:ui")
        .map(|name| vec![FontSpec::Name(name)])
        .unwrap_or_default();
    fonts.ui.push(FontSpec::Name("Arial".into()));
    fonts.ui.push(FontSpec::Name("Noto Sans CJK SC".into()));
    fonts.mono = cfg_text("font:mono")
        .map(|name| vec![FontSpec::Name(name)])
        .unwrap_or_default();
    fonts.mono.push(FontSpec::Name("Noto Sans Mono".into()));
    fonts.mono.push(FontSpec::Name("Noto Sans CJK SC".into()));
    fonts.cjk_language = Some("zh-CN".into());
    fonts
}
