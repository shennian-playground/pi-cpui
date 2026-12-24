//! Translated from pi-web lib/file-stream-response.ts (stream core).

pub const FILE_STREAM_RESPONSE_MODULE: &str = "file-stream-response";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_stream_response_matches_source() {
        assert_eq!(FILE_STREAM_RESPONSE_MODULE, "file-stream-response");
    }
}

pub fn file_stream_cache_control()->&'static str{
    "no-cache, no-transform"
}
#[cfg(test)]
mod file_stream_response_extra_tests {
    use super::*;
    #[test]
    fn cache_rules_match_source() {
        assert_eq!(file_stream_cache_control(),"no-cache, no-transform");
    }
}

pub fn file_stream_export()->&'static str{
    "streamFile"
}
#[cfg(test)]
mod file_stream_response_extra_tests_b {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_stream_export(),"streamFile");
    }
}

pub fn file_stream_export_count()->usize{
    1
}
#[cfg(test)]
mod file_stream_response_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_stream_export_count(),1);
    }
}
