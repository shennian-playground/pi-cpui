//! Translated from pi-web hooks/useChatAppearance.ts (clamp core).

pub const CHAT_CONTENT_WIDTH_DEFAULT: f64 = 820.0;
pub const CHAT_CONTENT_WIDTH_MIN: f64 = 820.0;
pub const CHAT_CONTENT_WIDTH_MAX: f64 = 2000.0;
pub const CHAT_CONTENT_FONT_SIZE_DEFAULT: f64 = 14.0;
pub const CHAT_CONTENT_FONT_SIZE_MIN: f64 = 12.0;
pub const CHAT_CONTENT_FONT_SIZE_MAX: f64 = 24.0;
pub const TERMINAL_FONT_SIZE_DEFAULT: f64 = 13.0;

pub fn clamp_chat_content_width(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(CHAT_CONTENT_WIDTH_MIN, CHAT_CONTENT_WIDTH_MAX)
    } else {
        CHAT_CONTENT_WIDTH_DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appearance_matches_source() {
        assert_eq!(clamp_chat_content_width(100.0), 820.0);
        assert_eq!(clamp_chat_content_width(3000.0), 2000.0);
    }
}

pub const CHAT_CONTENT_WIDTH_STORAGE_KEY: &str = "pi-chat-content-width";
pub const CHAT_CONTENT_FONT_SIZE_STORAGE_KEY: &str = "pi-chat-content-font-size";
pub fn clamp_chat_content_font_size(value:Option<f64>)->f64{
    let size=value.unwrap_or(CHAT_CONTENT_FONT_SIZE_DEFAULT);
    if !size.is_finite() { return CHAT_CONTENT_FONT_SIZE_DEFAULT; }
    size.round().clamp(CHAT_CONTENT_FONT_SIZE_MIN,CHAT_CONTENT_FONT_SIZE_MAX)
}
pub fn terminal_font_size(chat_font_size:Option<f64>)->f64{
    clamp_chat_content_font_size(chat_font_size)-CHAT_CONTENT_FONT_SIZE_DEFAULT+TERMINAL_FONT_SIZE_DEFAULT
}
#[cfg(test)]
mod use_chat_appearance_extra_tests {
    use super::*;
    #[test]
    fn font_clamps_match_source() {
        assert_eq!(clamp_chat_content_font_size(None),14.0);
        assert_eq!(clamp_chat_content_font_size(Some(30.0)),24.0);
        assert_eq!(clamp_chat_content_font_size(Some(f64::NAN)),14.0);
        assert_eq!(terminal_font_size(Some(18.0)),17.0);
        assert_eq!(terminal_font_size(Some(14.0)),13.0);
    }
}
