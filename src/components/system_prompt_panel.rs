//! Translated from pi-web components/SystemPromptPanel.tsx (panel core).
//!
//! The session's system prompt, or the reason it is not shown yet.

/// The component's name.
pub const SYSTEM_PROMPT_PANEL_COMPONENT: &str = "SystemPromptPanel";

/// The i18n keys the panel renders.
pub const SYSTEM_PROMPT_KEY_LABEL: &str = "system.prompt";
pub const SYSTEM_PROMPT_KEY_EMPTY: &str = "system.empty";
pub const SYSTEM_PROMPT_KEY_LOADING: &str = "system.loading";
pub const SYSTEM_PROMPT_KEY_LOAD: &str = "system.load";

/// The classes the panel renders.
pub const SYSTEM_PROMPT_SECTION_CLASS: &str = "system-prompt-panel";
pub const SYSTEM_PROMPT_SCROLL_CLASS: &str = "system-prompt-scroll";
pub const SYSTEM_PROMPT_TEXT_CLASS: &str = "system-prompt-text";
pub const SYSTEM_PROMPT_EMPTY_CLASS: &str = "system-prompt-empty";

/// What the scroll area shows: the prompt text, or one of the three empty
/// states — an empty prompt string is its own answer (`system.empty`), then
/// loading, then the load prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemPromptBody {
    Text,
    Empty,
    Loading,
    Load,
}

pub fn system_prompt_body(prompt: Option<&str>, loading: bool) -> SystemPromptBody {
    match prompt {
        Some("") => SystemPromptBody::Empty,
        Some(_) => SystemPromptBody::Text,
        None if loading => SystemPromptBody::Loading,
        None => SystemPromptBody::Load,
    }
}

/// The i18n key of the empty state, when the panel shows one.
pub fn system_prompt_empty_key(loading: bool, prompt_is_empty: bool) -> &'static str {
    if prompt_is_empty {
        SYSTEM_PROMPT_KEY_EMPTY
    } else if loading {
        SYSTEM_PROMPT_KEY_LOADING
    } else {
        SYSTEM_PROMPT_KEY_LOAD
    }
}

// TODO(untranslated): the JSX tree and `translate()` — React rendering is not
// translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_prompt_panel_matches_source() {
        assert_eq!(SYSTEM_PROMPT_PANEL_COMPONENT, "SystemPromptPanel");
    }
    #[test]
    fn body_choice() {
        assert_eq!(system_prompt_body(Some("prompt"), false), SystemPromptBody::Text);
        assert_eq!(system_prompt_body(Some("prompt"), true), SystemPromptBody::Text);
        // An empty prompt string wins over the loading state.
        assert_eq!(system_prompt_body(Some(""), true), SystemPromptBody::Empty);
        assert_eq!(system_prompt_body(None, true), SystemPromptBody::Loading);
        assert_eq!(system_prompt_body(None, false), SystemPromptBody::Load);
    }
    #[test]
    fn empty_keys() {
        assert_eq!(system_prompt_empty_key(false, true), "system.empty");
        assert_eq!(system_prompt_empty_key(true, false), "system.loading");
        assert_eq!(system_prompt_empty_key(false, false), "system.load");
        assert_eq!(SYSTEM_PROMPT_KEY_LABEL, "system.prompt");
        assert_eq!(SYSTEM_PROMPT_SECTION_CLASS, "system-prompt-panel");
        assert_eq!(SYSTEM_PROMPT_EMPTY_CLASS, "system-prompt-empty");
    }
}
