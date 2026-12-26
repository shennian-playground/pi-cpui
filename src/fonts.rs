//! Global CPUI fonts, matched to what Chrome resolves for pi-web on this
//! system: Latin UI text = Arial, Han = Noto Sans CJK SC, mono = Noto Sans
//! Mono (the web's --font-noto-mono), via CDP CSS.getPlatformFontsForNode.

use cpui::{FontSet, FontSpec};

pub fn font_set() -> FontSet {
    let mut fonts = FontSet::default();
    fonts.ui = vec![
        FontSpec::Name("Arial".into()),
        FontSpec::Name("Noto Sans CJK SC".into()),
    ];
    fonts.mono = vec![
        FontSpec::Name("Noto Sans Mono".into()),
        FontSpec::Name("Noto Sans CJK SC".into()),
    ];
    fonts.cjk_language = Some("zh-CN".into());
    fonts
}
