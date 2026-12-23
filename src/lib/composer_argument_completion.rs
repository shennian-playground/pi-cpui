//! Translated from pi-web lib/composer-argument-completion.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct ArgumentCompletionTarget {
    pub command_name: String,
    pub prefix: String,
    pub start: usize,
    pub end: usize,
}

pub fn argument_completion_snapshot_is_current(stored: Option<&str>, current: Option<&str>) -> bool {
    stored.is_some() && stored == current
}

pub fn argument_completion_is_suppressed(snapshot: &str, suppressed: Option<&str>) -> bool {
    Some(snapshot) == suppressed
}

pub fn argument_completion_owns_escape(
    visible_results: bool,
    pending_request: bool,
    snapshot: Option<&str>,
    suppressed_snapshot: Option<&str>,
) -> bool {
    visible_results || (pending_request && snapshot.is_some() && suppressed_snapshot != snapshot)
}

pub fn argument_completion_target(value: &str, caret: usize) -> Option<ArgumentCompletionTarget> {
    let before: String = value.chars().take(caret).collect();
    let leading_trim = before.len() - before.trim_start().len();
    let command_text = before.trim_start();
    if !command_text.starts_with('/') {
        return None;
    }
    let separator = command_text.find(' ')?;
    if separator == 0 {
        return None;
    }
    Some(ArgumentCompletionTarget {
        command_name: command_text[1..separator].to_string(),
        prefix: command_text[separator + 1..].to_string(),
        start: leading_trim + separator + 1,
        end: caret,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argument_matches_source() {
        let target = argument_completion_target("/model gpt", 10).unwrap();
        assert_eq!(target.command_name, "model");
        assert_eq!(target.prefix, "gpt");
        assert!(argument_completion_target("hello", 5).is_none());
        assert!(argument_completion_owns_escape(true, false, None, None));
    }
}
