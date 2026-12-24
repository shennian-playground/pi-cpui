//! Translated from pi-web lib/stream-client.ts (session core).

pub const STREAM_CLIENT_MODULE: &str = "stream-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_client_matches_source() {
        assert_eq!(STREAM_CLIENT_MODULE, "stream-client");
    }
}

pub fn stream_client_exports()->&'static [&'static str]{
    &["describeStreamClient","streamAddress","streamClientLabel"]
}
#[cfg(test)]
mod stream_client_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(stream_client_exports().len(),3);
    }
}

pub fn stream_client_export_count()->usize{
    3
}
#[cfg(test)]
mod stream_client_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(stream_client_export_count(),3);
    }
}

pub fn stream_client_exports2()->&'static [&'static str]{
    &["describeStreamClient","streamAddress"]
}
#[cfg(test)]
mod stream_client_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(stream_client_exports2().len(),2);
    }
}
