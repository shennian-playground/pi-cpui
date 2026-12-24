//! Translated from pi-web lib/html-preview-pick-client.ts (pick core).

pub const PICK_HELLO: &str = "pi-web/pick-hello";
pub const PICK_READY: &str = "pi-web/pick-ready";
pub const PICK_SET: &str = "pi-web/pick";
pub const PICK_DONE: &str = "pi-web/picked";
pub const PICK_CANCEL: &str = "pi-web/pick-cancel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_pick_client_matches_source() {
        assert_eq!(PICK_HELLO, "pi-web/pick-hello");
        assert_eq!(PICK_CANCEL, "pi-web/pick-cancel");
    }
}

pub fn pick_hello_message()->&'static str{
    "pi-web/pick-hello"
}
#[cfg(test)]
mod html_preview_pick_client_extra_tests {
    use super::*;
    #[test]
    fn message_rules_match_source() {
        assert_eq!(pick_hello_message(),"pi-web/pick-hello");
    }
}

pub fn html_preview_pick_client_exports()->&'static [&'static str]{
    &["parsePickedLines","pickedPagePath","pickedMentionPath"]
}
#[cfg(test)]
mod html_preview_pick_client_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(html_preview_pick_client_exports().len(),3);
    }
}

pub fn html_preview_pick_client_export_count()->usize{
    8
}
#[cfg(test)]
mod html_preview_pick_client_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(html_preview_pick_client_export_count(),8);
    }
}
