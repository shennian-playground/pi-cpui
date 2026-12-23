//! Translated from pi-web lib/html-sandbox-polyfill.ts (polyfill core).

pub const HTML_SANDBOX_POLYFILL_MODULE: &str = "html-sandbox-polyfill";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_sandbox_polyfill_matches_source() {
        assert_eq!(HTML_SANDBOX_POLYFILL_MODULE, "html-sandbox-polyfill");
    }
}
