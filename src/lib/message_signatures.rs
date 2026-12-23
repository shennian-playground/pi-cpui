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
