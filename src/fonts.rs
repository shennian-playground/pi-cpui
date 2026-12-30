//! Global CPUI fonts, matched to what Chrome resolves for pi-web on this
//! system: Latin UI text = Arial, Han = Noto Sans CJK SC, mono = Noto Sans
//! Mono (the web's --font-noto-mono), via CDP CSS.getPlatformFontsForNode.

use cpui::{FontSet, FontSpec, FontWeight, FontWeights};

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
    // Weight sliders (ui-weight / mono-weight, 0..1) map to the
    // CSS font-weight scale 100..900; applied at startup.
    let cfg_value = |key: &str| -> Option<f64> {
        let path = format!("{}/pi-cpui-settings.json", crate::agent_dir());
        let text = std::fs::read_to_string(path).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        value.get("values")?.get(key)?.as_f64()
    };
    if let Some(pct) = cfg_value("ui-weight") {
        let w = (100.0 + pct.clamp(0.0, 1.0) * 800.0).round() as u16;
        fonts.weights = FontWeights::uniform(FontWeight(w));
    } else {
        // Chrome renders the same stack heavier than CPUI at 400
        // (bright-pixel coverage 8.12% vs 7.63% on the same reply);
        // 450 lands the stroke weight on the web's.
        fonts.weights = FontWeights::uniform(FontWeight(450));
    }
    fonts.cjk_language = Some("zh-CN".into());
    fonts
}
