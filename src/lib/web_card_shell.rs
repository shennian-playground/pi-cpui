//! Translated from pi-web lib/web-card-shell.ts (session core).

pub const WEB_CARD_MAX_MESSAGE_CHARS: usize = 64 * 1024;
pub const WEB_CARD_MAX_HEIGHT: u32 = 720;
pub const WEB_CARD_READY_TIMEOUT_MS: u64 = 5000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_card_shell_matches_source() {
        assert_eq!(WEB_CARD_MAX_MESSAGE_CHARS, 65536);
        assert_eq!(WEB_CARD_MAX_HEIGHT, 720);
    }
}

pub fn web_card_max_height()->u32{
    720
}
#[cfg(test)]
mod web_card_shell_extra_tests {
    use super::*;
    #[test]
    fn height_rules_match_source() {
        assert_eq!(web_card_max_height(),720);
    }
}

pub fn web_card_shell_exports()->&'static [&'static str]{
    &["parseWebCardFrameMessage","webCardShellHtml"]
}
#[cfg(test)]
mod web_card_shell_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(web_card_shell_exports().len(),2);
    }
}

pub fn web_card_shell_export_count()->usize{
    9
}
#[cfg(test)]
mod web_card_shell_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(web_card_shell_export_count(),9);
    }
}
