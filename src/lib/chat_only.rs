//! Translated from pi-web lib/chat-only.ts.
//!
//! A chat-only resource loader: extensions, skills, prompt templates and
//! themes are off, context files stay on, and truthy placeholders stop the
//! loader from discovering configured prompt files.

pub const CHAT_ONLY_RESOURCE_LOADER_OPTIONS: ChatOnlyResourceLoaderOptions =
    ChatOnlyResourceLoaderOptions {
        no_extensions: true,
        no_skills: true,
        no_prompt_templates: true,
        no_themes: true,
        no_context_files: false,
        system_prompt: " ",
        append_system_prompt: &[" "],
    };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatOnlyResourceLoaderOptions {
    pub no_extensions: bool,
    pub no_skills: bool,
    pub no_prompt_templates: bool,
    pub no_themes: bool,
    pub no_context_files: bool,
    /// Truthy placeholder; the override below keeps it out of the prompt.
    pub system_prompt: &'static str,
    /// Truthy placeholder list; the override below keeps it out of the prompt.
    pub append_system_prompt: &'static [&'static str],
}

impl ChatOnlyResourceLoaderOptions {
    /// `systemPromptOverride: () => undefined`.
    pub fn system_prompt_override(&self) -> Option<String> {
        None
    }

    /// `appendSystemPromptOverride: () => []`.
    pub fn append_system_prompt_override(&self) -> Vec<String> {
        Vec::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextFileContent {
    pub path: String,
    pub content: String,
}

/// `contextFilesSystemPrompt`: preserve Pi's discovery order and include only
/// the context-file contents, joined by a blank line.
pub fn context_files_system_prompt(files: &[ContextFileContent]) -> String {
    files
        .iter()
        .map(|file| file.content.as_str())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_options_disable_everything_but_context_files() {
        let options = CHAT_ONLY_RESOURCE_LOADER_OPTIONS;
        assert!(options.no_extensions);
        assert!(options.no_skills);
        assert!(options.no_prompt_templates);
        assert!(options.no_themes);
        assert!(!options.no_context_files);
        assert_eq!(options.system_prompt, " ");
        assert_eq!(options.append_system_prompt, &[" "]);
        assert_eq!(options.system_prompt_override(), None);
        assert!(options.append_system_prompt_override().is_empty());
    }

    #[test]
    fn context_contents_join_with_a_blank_line_in_order() {
        let files = vec![
            ContextFileContent { path: "A.md".into(), content: "alpha".into() },
            ContextFileContent { path: "B.md".into(), content: "beta".into() },
        ];
        assert_eq!(context_files_system_prompt(&files), "alpha\n\nbeta");
    }

    #[test]
    fn empty_context_file_list_is_empty_text() {
        assert_eq!(context_files_system_prompt(&[]), "");
        let empty = vec![ContextFileContent { path: "E.md".into(), content: String::new() }];
        assert_eq!(context_files_system_prompt(&empty), "");
    }
}
