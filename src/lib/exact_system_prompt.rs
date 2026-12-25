//! Translated from pi-web lib/exact-system-prompt.ts.
//!
//! Replace the whole system prompt of every agent run with the text
//! `getPrompt` returns, through a `before_agent_start` handler. Used for
//! Chat-only sessions and subagent profiles whose prompt mode replaces Pi's.
//!
//! TODO(untranslated): createExactSystemPromptExtension — the returned value is
//! an SDK `InlineExtension` whose `factory` registers `pi.on(...)`. The SDK
//! host object is unavailable; the hook's decision is translated.

pub const EXACT_SYSTEM_PROMPT_EXTENSION_NAME: &str = "pi-web-exact-system-prompt";

/// The `before_agent_start` answer: only a defined prompt overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeforeAgentStartResult {
    pub system_prompt: String,
}

/// Metadata of the SDK `InlineExtension`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineExtensionInfo {
    pub name: &'static str,
    pub hidden: bool,
}

pub const INLINE_EXTENSION_INFO: InlineExtensionInfo = InlineExtensionInfo {
    name: EXACT_SYSTEM_PROMPT_EXTENSION_NAME,
    hidden: true,
};

pub struct ExactSystemPromptExtension<'a> {
    get_prompt: Box<dyn Fn() -> Option<String> + 'a>,
}

impl<'a> ExactSystemPromptExtension<'a> {
    /// `before_agent_start`: read `getPrompt` on every run, so a session that
    /// reloads its context files sends the new contents next prompt.
    pub fn before_agent_start(&self) -> Option<BeforeAgentStartResult> {
        (self.get_prompt)().map(|system_prompt| BeforeAgentStartResult { system_prompt })
    }

    pub fn info(&self) -> InlineExtensionInfo {
        INLINE_EXTENSION_INFO
    }
}

/// `createExactSystemPromptExtension(getPrompt)`.
pub fn create_exact_system_prompt_extension<'a>(
    get_prompt: impl Fn() -> Option<String> + 'a,
) -> ExactSystemPromptExtension<'a> {
    ExactSystemPromptExtension { get_prompt: Box::new(get_prompt) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn extension_is_hidden_and_named() {
        let extension = create_exact_system_prompt_extension(|| Some("prompt".into()));
        let info = extension.info();
        assert_eq!(info.name, "pi-web-exact-system-prompt");
        assert!(info.hidden);
    }

    #[test]
    fn undefined_prompt_skips_the_override() {
        let extension = create_exact_system_prompt_extension(|| None);
        assert_eq!(extension.before_agent_start(), None);
    }

    #[test]
    fn defined_prompt_is_returned_verbatim() {
        let extension = create_exact_system_prompt_extension(|| Some("exact".into()));
        assert_eq!(
            extension.before_agent_start(),
            Some(BeforeAgentStartResult { system_prompt: "exact".into() })
        );
    }

    #[test]
    fn prompt_is_read_on_every_run() {
        let value = Rc::new(Cell::new(0));
        let value_in = value.clone();
        let extension = create_exact_system_prompt_extension(move || Some(format!("v{}", value_in.get())));
        assert_eq!(extension.before_agent_start().unwrap().system_prompt, "v0");
        value.set(1);
        assert_eq!(extension.before_agent_start().unwrap().system_prompt, "v1");
    }
}

#[cfg(test)]
mod exact_system_prompt_depth_tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn the_extension_is_hidden_and_named_once() {
        assert_eq!(EXACT_SYSTEM_PROMPT_EXTENSION_NAME, "pi-web-exact-system-prompt");
        let extension =
            create_exact_system_prompt_extension(|| Some("x".into()));
        assert_eq!(extension.info().name, "pi-web-exact-system-prompt");
        assert!(extension.info().hidden);
    }

    #[test]
    fn the_prompt_is_read_per_run() {
        // `before_agent_start` reads `getPrompt` on
        // every run, so a session that reloads its
        // context files sends the new contents next
        // prompt.
        let value = Rc::new(std::cell::RefCell::new("first".to_string()));
        let value_in = value.clone();
        let extension = create_exact_system_prompt_extension(move || {
            Some(value_in.borrow().clone())
        });
        assert_eq!(
            extension.before_agent_start().unwrap().system_prompt,
            "first"
        );
        *value.borrow_mut() = "second".into();
        assert_eq!(
            extension.before_agent_start().unwrap().system_prompt,
            "second"
        );
    }

    #[test]
    fn an_undefined_prompt_leaves_the_run_alone() {
        let extension = create_exact_system_prompt_extension(|| None);
        assert_eq!(extension.before_agent_start(), None);
    }
}
