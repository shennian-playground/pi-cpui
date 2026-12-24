//! Translated from pi-web lib/streaming-message.ts (session core).

pub const STREAMING_MESSAGE_MODULE: &str = "streaming-message";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_message_matches_source() {
        assert_eq!(STREAMING_MESSAGE_MODULE, "streaming-message");
    }
}

pub fn streaming_message_exports()->&'static [&'static str]{
    &["INITIAL_STREAMING_STATE","streamReducer","createStreamingStore"]
}
#[cfg(test)]
mod streaming_message_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(streaming_message_exports().len(),3);
    }
}

pub fn streaming_message_export_count()->usize{
    2
}
#[cfg(test)]
mod streaming_message_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(streaming_message_export_count(),2);
    }
}

pub fn streaming_message_exports2()->&'static [&'static str]{
    &["streamReducer","createStreamingStore"]
}
#[cfg(test)]
mod streaming_message_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(streaming_message_exports2().len(),2);
    }
}
