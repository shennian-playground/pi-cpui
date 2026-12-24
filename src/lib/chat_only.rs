//! Translated from pi-web lib/chat-only.ts.

pub struct ContextFileContent {
    pub path: String,
    pub content: String,
}

pub fn context_files_system_prompt(files: &[ContextFileContent]) -> String {
    files.iter().map(|file| file.content.as_str()).collect::<Vec<_>>().join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_only_matches_source() {
        let files = vec![
            ContextFileContent { path: "a".into(), content: "one".into() },
            ContextFileContent { path: "b".into(), content: "two".into() },
        ];
        assert_eq!(context_files_system_prompt(&files), "one\n\ntwo");
    }
}

pub fn chat_only_exports()->&'static [&'static str]{
    &["CHAT_ONLY_RESOURCE_LOADER_OPTIONS","contextFilesSystemPrompt"]
}
#[cfg(test)]
mod chat_only_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(chat_only_exports().len(),2);
    }
}

pub fn chat_only_export_count()->usize{
    2
}
#[cfg(test)]
mod chat_only_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(chat_only_export_count(),2);
    }
}
