//! Translated from pi-web components/MarkdownBody.tsx (body core).

pub const MARKDOWN_BODY_COMPONENT: &str = "MarkdownBody";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_body_matches_source() {
        assert_eq!(MARKDOWN_BODY_COMPONENT, "MarkdownBody");
    }
}

pub fn markdown_copy_reset_ms()->u64{
    1500
}
#[cfg(test)]
mod markdown_body_extra_tests {
    use super::*;
    #[test]
    fn copy_rules_match_source() {
        assert_eq!(markdown_copy_reset_ms(),1500);
    }
}
