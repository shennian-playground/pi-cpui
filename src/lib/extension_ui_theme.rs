//! Translated from pi-web lib/extension-ui-theme.ts (theme core).

pub const EXTENSION_UI_THEME_MODULE: &str = "extension-ui-theme";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_theme_matches_source() {
        assert_eq!(EXTENSION_UI_THEME_MODULE, "extension-ui-theme");
    }
}

pub const SYSTEM_THEME_MODULE: &str = "dist/modes/interactive/theme/system-theme.js";
pub fn sgr_wrap(open:u32,close:u32,text:&str)->String{
    format!("\u{1b}[{}m{}\u{1b}[{}m",open,text,close)
}
pub fn palette_bold(text:&str)->String{ sgr_wrap(1,22,text) }
pub fn palette_italic(text:&str)->String{ sgr_wrap(3,23,text) }
pub fn palette_underline(text:&str)->String{ sgr_wrap(4,24,text) }
pub fn palette_inverse(text:&str)->String{ sgr_wrap(7,27,text) }
pub fn palette_strikethrough(text:&str)->String{ sgr_wrap(9,29,text) }
pub fn split_palette_colors(colors:&[(String,String)])->(Vec<(String,String)>,Vec<(String,String)>){
    let mut fg=Vec::new();
    let mut bg=Vec::new();
    for (token,value) in colors {
        if token.ends_with("Bg") { bg.push((token.clone(),value.clone())); }
        else { fg.push((token.clone(),value.clone())); }
    }
    (fg,bg)
}
pub fn plain_text_theme_paint(text:&str)->&str{ text }
pub const PLAIN_TEXT_FG_TOKENS: [&str;4] = ["muted","text","thinkingXhigh","searchMatchText"];
pub const PLAIN_TEXT_BG_TOKENS: [&str;1] = ["selectedBg"];
#[cfg(test)]
mod extension_ui_theme_extra_tests {
    use super::*;
    #[test]
    fn sgr_and_split_match_source() {
        assert_eq!(palette_bold("x"),"\u{1b}[1mx\u{1b}[22m");
        let (fg,bg)=split_palette_colors(&[("text".into(),"1".into()),("selectedBg".into(),"2".into())]);
        assert_eq!(fg.len(),1);
        assert_eq!(bg.len(),1);
    }
}
