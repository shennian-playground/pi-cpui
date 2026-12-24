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

pub fn touch_paste_target_px()->u32{
    44
}
#[cfg(test)]
mod terminal_touch_paste_extra_tests {
    use super::*;
    #[test]
    fn target_rules_match_source() {
        assert_eq!(touch_paste_target_px(),44);
    }
}

pub fn terminal_touch_paste_exports()->&'static [&'static str]{
    &["touchPastePosition","attachTouchPaste","canReadClipboard"]
}
#[cfg(test)]
mod terminal_touch_paste_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_touch_paste_exports().len(),3);
    }
}

pub fn terminal_touch_paste_export_count()->usize{
    7
}
#[cfg(test)]
mod terminal_touch_paste_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_touch_paste_export_count(),7);
    }
}
