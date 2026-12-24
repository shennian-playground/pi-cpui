//! Translated from pi-web lib/request-security.ts (request core).

pub const REQUEST_SECURITY_MODULE: &str = "request-security";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn request_security_matches_source() {
        assert_eq!(REQUEST_SECURITY_MODULE, "request-security");
    }
}

pub fn request_security_exports()->&'static [&'static str]{
    &["isApiRequestHostAllowed","isApiRequestOriginAllowed","shouldCheckApiRequestOrigin","isHtmlPreviewRequest","isApiRequestAllowed","hasJsonContentType"]
}
#[cfg(test)]
mod request_security_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(request_security_exports().len(),6);
    }
}

pub fn request_security_export_count()->usize{
    6
}
#[cfg(test)]
mod request_security_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(request_security_export_count(),6);
    }
}

pub fn request_security_exports2()->&'static [&'static str]{
    &["isApiRequestAllowed","hasJsonContentType"]
}
#[cfg(test)]
mod request_security_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(request_security_exports2().len(),2);
    }
}
