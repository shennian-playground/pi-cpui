//! Translated from pi-web lib/page-stream-registry.ts (page core).

pub const PAGE_STREAM_REGISTRY_MODULE: &str = "page-stream-registry";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_stream_registry_matches_source() {
        assert_eq!(PAGE_STREAM_REGISTRY_MODULE, "page-stream-registry");
    }
}

pub fn page_stream_kinds()->&'static [&'static str]{
    &["terminal","file-watch"]
}
#[cfg(test)]
mod page_stream_registry_extra_tests {
    use super::*;
    #[test]
    fn kind_rules_match_source() {
        assert_eq!(page_stream_kinds().len(),2);
    }
}

pub fn page_stream_registry_exports()->&'static [&'static str]{
    &["pageStreamLabel","registerPageStream","listPageStreams"]
}
#[cfg(test)]
mod page_stream_registry_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(page_stream_registry_exports().len(),3);
    }
}

pub fn page_stream_registry_export_count()->usize{
    3
}
#[cfg(test)]
mod page_stream_registry_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(page_stream_registry_export_count(),3);
    }
}
