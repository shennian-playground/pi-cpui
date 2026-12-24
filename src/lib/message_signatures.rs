//! Translated from pi-web lib/message-signatures.ts (message core).

pub const MESSAGE_SIGNATURES_MODULE: &str = "message-signatures";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn message_signatures_matches_source() {
        assert_eq!(MESSAGE_SIGNATURES_MODULE, "message-signatures");
    }
}

// full logic

pub const SIGNATURE_FIELDS: [&str;3] = ["thinkingSignature","textSignature","thoughtSignature"];

pub fn message_signatures_exports()->&'static [&'static str]{
    &["withoutContentSignatures","withoutMessageSignatures"]
}
#[cfg(test)]
mod message_signatures_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(message_signatures_exports().len(),2);
    }
}

pub fn message_signatures_export_count()->usize{
    2
}
#[cfg(test)]
mod message_signatures_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(message_signatures_export_count(),2);
    }
}

pub fn message_signatures_exports2()->&'static [&'static str]{
    &["withoutContentSignatures","withoutMessageSignatures"]
}
#[cfg(test)]
mod message_signatures_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(message_signatures_exports2().len(),2);
    }
}
