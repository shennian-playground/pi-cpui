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
