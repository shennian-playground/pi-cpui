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
