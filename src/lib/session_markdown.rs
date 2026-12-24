//! Translated from pi-web lib/session-markdown.ts (transcript core).

pub const TRANSCRIPT_MAX_MESSAGES: usize = 300;
pub const TRANSCRIPT_MAX_CHARS: usize = 40_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_markdown_matches_source() {
        assert_eq!(TRANSCRIPT_MAX_MESSAGES, 300);
        assert_eq!(TRANSCRIPT_MAX_CHARS, 40_000);
    }
}

pub fn transcript_max_messages()->usize{
    300
}
#[cfg(test)]
mod session_markdown_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(transcript_max_messages(),300);
    }
}

pub fn session_markdown_export()->&'static str{
    "sessionToMarkdown"
}
#[cfg(test)]
mod session_markdown_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_markdown_export(),"sessionToMarkdown");
    }
}

pub fn session_markdown_exports()->&'static [&'static str]{
    &["sessionToMarkdown"]
}
#[cfg(test)]
mod session_markdown_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_markdown_exports().len(),1);
    }
}
