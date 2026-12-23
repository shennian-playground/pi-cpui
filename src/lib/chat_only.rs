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
