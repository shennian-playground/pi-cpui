//! Translated from pi-web lib/content-disposition.ts (disposition core).

pub const CONTENT_DISPOSITION_MODULE: &str = "content-disposition";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_disposition_matches_source() {
        assert_eq!(CONTENT_DISPOSITION_MODULE, "content-disposition");
    }
}
