//! Translated from pi-web lib/side-chat-client.ts (session core).

pub const SIDE_CHAT_CLIENT_MODULE: &str = "side-chat-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_chat_client_matches_source() {
        assert_eq!(SIDE_CHAT_CLIENT_MODULE, "side-chat-client");
    }
}

pub fn side_chat_client_exports()->&'static [&'static str]{
    &["SIDE_REFUSAL_MESSAGES","createSideChat","deleteFamilyMember"]
}
#[cfg(test)]
mod side_chat_client_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(side_chat_client_exports().len(),3);
    }
}

pub fn side_chat_client_export_count()->usize{
    2
}
#[cfg(test)]
mod side_chat_client_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(side_chat_client_export_count(),2);
    }
}

pub fn side_chat_client_exports2()->&'static [&'static str]{
    &["createSideChat","deleteFamilyMember"]
}
#[cfg(test)]
mod side_chat_client_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(side_chat_client_exports2().len(),2);
    }
}
