//! Translated from pi-web lib/terminal-touch-paste.ts (session core).

pub const TOUCH_PASTE_CLASS: &str = "touch-paste";
pub const TOUCH_PASTE_HELD_CLASS: &str = "touch-paste-held";
pub const TOUCH_PASTE_TARGET_PX: u32 = 44;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_touch_paste_matches_source() {
        assert_eq!(TOUCH_PASTE_CLASS, "touch-paste");
        assert_eq!(TOUCH_PASTE_TARGET_PX, 44);
    }
}
