//! Translated from pi-web lib/clipboard.ts.
//!
//! Copying uses `navigator.clipboard.writeText` when present, else a hidden
//! textarea plus `document.execCommand("copy")`, whose boolean answer must be
//! honoured: a rejected copy must not report success. The DOM operations are
//! host code, so the decision flow is exposed with injected operations.
//!
//! TODO(untranslated): copyText — `navigator.clipboard`, `document.createElement`,
//! `execCommand`, `select`, `remove` and focus restoration are DOM host calls.
//! The integration supplies them through `copy_text_with`.

/// Why a copy failed. `execCommand` returned false, or the DOM threw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CopyError {
    /// `new Error("Copy was refused")`.
    Refused,
    /// A thrown error, carrying its message via `errorMessage`.
    Message(String),
}

impl CopyError {
    pub fn message(&self) -> &str {
        match self {
            CopyError::Refused => "Copy was refused",
            CopyError::Message(message) => message,
        }
    }
}

/// Which mechanism to try first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyStrategy {
    AsyncClipboard,
    TextareaFallback,
}

/// `navigator.clipboard?.writeText` exists.
pub fn copy_strategy(has_async_clipboard: bool) -> CopyStrategy {
    if has_async_clipboard {
        CopyStrategy::AsyncClipboard
    } else {
        CopyStrategy::TextareaFallback
    }
}

/// `copyText`'s decision flow with injected host operations.
///
/// * `write_text` is `navigator.clipboard.writeText`.
/// * `exec_copy` creates the textarea, selects it, runs `execCommand("copy")`
///   and removes it; it returns the command's boolean answer.
/// * `restore_focus` runs in the finally block.
pub fn copy_text_with(
    text: &str,
    has_async_clipboard: bool,
    write_text: impl FnOnce(&str) -> Result<(), String>,
    exec_copy: impl FnOnce(&str) -> Result<bool, String>,
    mut restore_focus: impl FnMut(),
) -> Result<(), CopyError> {
    match copy_strategy(has_async_clipboard) {
        CopyStrategy::AsyncClipboard => {
            let result = write_text(text).map_err(CopyError::Message);
            restore_focus();
            result
        }
        CopyStrategy::TextareaFallback => {
            let result = match exec_copy(text) {
                Ok(true) => Ok(()),
                Ok(false) => Err(CopyError::Refused),
                Err(message) => Err(CopyError::Message(message)),
            };
            restore_focus();
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_async_clipboard_when_available() {
        let mut fallback_used = false;
        let result = copy_text_with(
            "hi",
            true,
            |text| {
                assert_eq!(text, "hi");
                Ok(())
            },
            |_| {
                fallback_used = true;
                Ok(true)
            },
            || {},
        );
        assert_eq!(result, Ok(()));
        assert!(!fallback_used);
    }

    #[test]
    fn async_clipboard_failure_is_propagated() {
        let result = copy_text_with("x", true, |_| Err("denied".into()), |_| Ok(true), || {});
        assert_eq!(result, Err(CopyError::Message("denied".into())));
    }

    #[test]
    fn fallback_reports_a_refused_copy() {
        let result = copy_text_with("x", false, |_| Ok(()), |_| Ok(false), || {});
        assert_eq!(result, Err(CopyError::Refused));
        assert_eq!(result.unwrap_err().message(), "Copy was refused");
    }

    #[test]
    fn fallback_propagates_thrown_errors() {
        let result = copy_text_with("x", false, |_| Ok(()), |_| Err("nope".into()), || {});
        assert_eq!(result, Err(CopyError::Message("nope".into())));
    }

    #[test]
    fn focus_is_restored_on_every_branch() {
        for (async_clipboard, exec_ok) in [(true, false), (false, true), (false, false)] {
            let mut restored = false;
            let _ = copy_text_with("x", async_clipboard, |_| Ok(()), |_| Ok(exec_ok), || {
                restored = true;
            });
            assert!(restored);
        }
    }

    #[test]
    fn strategy_matches_clipboard_availability() {
        assert_eq!(copy_strategy(true), CopyStrategy::AsyncClipboard);
        assert_eq!(copy_strategy(false), CopyStrategy::TextareaFallback);
    }
}
