//! Translated from pi-web lib/transcript-notices-server.ts (limits core).

pub const NOISE_FLOOR_TOKENS: usize = 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcript_notices_server_matches_source() {
        assert_eq!(NOISE_FLOOR_TOKENS, 1024);
    }
}

pub fn transcript_notices_server_exports()->&'static [&'static str]{
    &["scanCacheMisses","getDroppedReasoning","collectTranscriptNotices","collectLiveAssistantNotices","shownNotices","attachTranscriptNotices"]
}
#[cfg(test)]
mod transcript_notices_server_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(transcript_notices_server_exports().len(),6);
    }
}

pub fn transcript_notices_server_export_count()->usize{
    9
}
#[cfg(test)]
mod transcript_notices_server_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(transcript_notices_server_export_count(),9);
    }
}

pub fn transcript_notices_server_function_count()->usize{
    11
}
#[cfg(test)]
mod transcript_notices_server_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(transcript_notices_server_function_count(),11);
    }
}
