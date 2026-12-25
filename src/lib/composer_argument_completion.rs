//! Translated from pi-web lib/composer-argument-completion.ts.
//!
//! A slash command's argument completion in the composer: which text a
//! request completes, whether its answer is still current, and how a pick
//! replaces it.
//!
//! TODO(untranslated): replaceArgumentCompletion — the native `setRangeText`
//! and `afterNativeInput` callbacks live on the textarea host. The pure
//! replacement and snapshot computation are below.

use crate::lib::composer_textarea::replace_text_range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentCompletionTarget {
    pub command_name: String,
    pub prefix: String,
    pub start: usize,
    pub end: usize,
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `argumentCompletionSnapshotKey`: `JSON.stringify([value, start, end, draftKey])`.
pub fn argument_completion_snapshot_key(
    value: &str,
    start: usize,
    end: usize,
    draft_key: Option<&str>,
) -> String {
    let draft = draft_key.map(json_string).unwrap_or_else(|| "null".to_string());
    format!("[{},{},{},{}]", json_string(value), start, end, draft)
}

/// `argumentCompletionSnapshotIsCurrent`: a stored non-null snapshot equal to
/// the current one.
pub fn argument_completion_snapshot_is_current(
    stored_snapshot: Option<&str>,
    current_snapshot: Option<&str>,
) -> bool {
    stored_snapshot.is_some() && stored_snapshot == current_snapshot
}

/// `argumentCompletionIsSuppressed`.
pub fn argument_completion_is_suppressed(snapshot: &str, suppressed_snapshot: Option<&str>) -> bool {
    suppressed_snapshot == Some(snapshot)
}

/// `ownsArgumentCompletionRequest`: the request id and its abort controller
/// must both still be current. The controller is compared by identity token.
pub fn owns_argument_completion_request(
    request_id: u64,
    current_request_id: u64,
    controller: u64,
    current_controller: Option<u64>,
) -> bool {
    request_id == current_request_id && current_controller == Some(controller)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentCompletionEscapeInput {
    pub visible_results: bool,
    pub pending_request: bool,
    pub snapshot: Option<String>,
    pub suppressed_snapshot: Option<String>,
}

/// `argumentCompletionOwnsEscape`: visible results win, else a pending request
/// with a live snapshot that is not suppressed.
pub fn argument_completion_owns_escape(input: &ArgumentCompletionEscapeInput) -> bool {
    input.visible_results
        || (input.pending_request
            && input.snapshot.is_some()
            && input.suppressed_snapshot != input.snapshot)
}

/// `getArgumentCompletionTarget(value, caret)`: a slash word followed by a
/// space starts an argument; indices are character offsets.
pub fn get_argument_completion_target(value: &str, caret: usize) -> Option<ArgumentCompletionTarget> {
    let chars: Vec<char> = value.chars().collect();
    let caret = caret.min(chars.len());
    let before_caret: String = chars[..caret].iter().collect();
    let leading_trimmed = before_caret.trim_start();
    let leading_trim = before_caret.chars().count() - leading_trimmed.chars().count();
    if !leading_trimmed.starts_with('/') {
        return None;
    }
    let separator = leading_trimmed.chars().position(|character| character == ' ')?;
    // `if (separator <= 0) return null`: a leading space right after the slash
    // gives an empty command name, which the source still returns.
    if separator == 0 {
        return None;
    }
    let command_chars: Vec<char> = leading_trimmed.chars().collect();
    let command_name: String = command_chars[1..separator].iter().collect();
    let prefix: String = command_chars[separator + 1..].iter().collect();
    Some(ArgumentCompletionTarget {
        command_name,
        prefix,
        start: leading_trim + separator + 1,
        end: caret,
    })
}

/// The pure result of `replaceArgumentCompletion`: the new textarea value, the
/// caret after the replacement, and the snapshot the input handler would see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentCompletionReplacement {
    pub value: String,
    pub caret: usize,
    pub snapshot: String,
}

/// `replaceArgumentCompletion` over a textarea's value and selection.
pub fn replace_argument_completion(
    value: &str,
    selection_start: usize,
    selection_end: usize,
    target: &ArgumentCompletionTarget,
    replacement: &str,
    draft_key: Option<&str>,
) -> ArgumentCompletionReplacement {
    let next_value = replace_text_range(value, target.start, target.end, replacement);
    let caret = target.start + replacement.chars().count();
    let _ = (selection_start, selection_end);
    let snapshot = argument_completion_snapshot_key(&next_value, caret, caret, draft_key);
    ArgumentCompletionReplacement { value: next_value, caret, snapshot }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_key_uses_json_null_for_an_absent_draft() {
        assert_eq!(
            argument_completion_snapshot_key("a\"b", 1, 2, None),
            "[\"a\\\"b\",1,2,null]"
        );
        assert_eq!(
            argument_completion_snapshot_key("x", 0, 0, Some("d")),
            "[\"x\",0,0,\"d\"]"
        );
    }

    #[test]
    fn snapshot_currentness_requires_a_stored_snapshot() {
        assert!(!argument_completion_snapshot_is_current(None, None));
        assert!(!argument_completion_snapshot_is_current(None, Some("x")));
        assert!(argument_completion_snapshot_is_current(Some("x"), Some("x")));
        assert!(!argument_completion_snapshot_is_current(Some("x"), Some("y")));
        assert!(!argument_completion_snapshot_is_current(Some("x"), None));
    }

    #[test]
    fn suppression_is_exact_equality() {
        assert!(argument_completion_is_suppressed("x", Some("x")));
        assert!(!argument_completion_is_suppressed("x", None));
        assert!(!argument_completion_is_suppressed("x", Some("y")));
    }

    #[test]
    fn request_ownership_needs_both_id_and_controller() {
        assert!(owns_argument_completion_request(1, 1, 9, Some(9)));
        assert!(!owns_argument_completion_request(1, 2, 9, Some(9)));
        assert!(!owns_argument_completion_request(1, 1, 9, Some(8)));
        assert!(!owns_argument_completion_request(1, 1, 9, None));
    }

    #[test]
    fn escape_is_owned_by_visible_or_live_pending_completion() {
        let base = ArgumentCompletionEscapeInput {
            visible_results: false,
            pending_request: false,
            snapshot: None,
            suppressed_snapshot: None,
        };
        assert!(!argument_completion_owns_escape(&base));
        assert!(argument_completion_owns_escape(&ArgumentCompletionEscapeInput {
            visible_results: true,
            ..base.clone()
        }));
        assert!(!argument_completion_owns_escape(&ArgumentCompletionEscapeInput {
            pending_request: true,
            snapshot: None,
            ..base.clone()
        }));
        assert!(argument_completion_owns_escape(&ArgumentCompletionEscapeInput {
            pending_request: true,
            snapshot: Some("s".into()),
            ..base.clone()
        }));
        assert!(!argument_completion_owns_escape(&ArgumentCompletionEscapeInput {
            pending_request: true,
            snapshot: Some("s".into()),
            suppressed_snapshot: Some("s".into()),
            ..base
        }));
    }

    #[test]
    fn target_requires_a_slash_word_and_a_space() {
        assert_eq!(get_argument_completion_target("/cmd arg", 8), Some(ArgumentCompletionTarget {
            command_name: "cmd".into(),
            prefix: "arg".into(),
            start: 5,
            end: 8,
        }));
        assert_eq!(get_argument_completion_target("  /cmd ar", 9), Some(ArgumentCompletionTarget {
            command_name: "cmd".into(),
            prefix: "ar".into(),
            start: 7,
            end: 9,
        }));
        assert_eq!(get_argument_completion_target("/cmd ", 5).unwrap().prefix, "");
        assert_eq!(get_argument_completion_target("/cmd", 4), None);
        assert_eq!(get_argument_completion_target("cmd arg", 7), None);
        assert_eq!(get_argument_completion_target(" /x y", 5).unwrap().command_name, "x");
        // `separator <= 0` only rejects the bare "/": "/ x" has separator 1.
        assert_eq!(get_argument_completion_target("/ x", 3), Some(ArgumentCompletionTarget {
            command_name: String::new(),
            prefix: "x".into(),
            start: 2,
            end: 3,
        }));
    }

    #[test]
    fn target_uses_the_caret_not_the_whole_value() {
        let target = get_argument_completion_target("/cmd arg more", 8).unwrap();
        assert_eq!(target.prefix, "arg");
        assert_eq!(target.end, 8);
    }

    #[test]
    fn replacement_replaces_the_argument_range_and_snapshots_after_it() {
        let target = get_argument_completion_target("/cmd ar", 7).unwrap();
        let replaced = replace_argument_completion("/cmd ar", 7, 7, &target, "argument", Some("draft"));
        assert_eq!(replaced.value, "/cmd argument");
        assert_eq!(replaced.caret, 13);
        assert_eq!(replaced.snapshot, "[\"/cmd argument\",13,13,\"draft\"]");
    }
}

#[cfg(test)]
mod composer_argument_completion_depth_tests {
    use super::*;

    #[test]
    fn the_slash_alone_has_no_separator() {
        assert_eq!(get_argument_completion_target("/", 1), None);
        assert_eq!(get_argument_completion_target("/cmd", 4), None);
        assert_eq!(get_argument_completion_target("/ x", 3).unwrap().command_name, "");
    }

    #[test]
    fn leading_whitespace_shifts_the_start_but_not_the_prefix() {
        let target = get_argument_completion_target("\t  /cmd  ar", 11).unwrap();
        assert_eq!(target.command_name, "cmd");
        // `trimStart()` removes two tabs and two spaces, then "/cmd  ar"; the
        // separator is the first of the two spaces.
        assert_eq!(target.prefix, " ar");
        assert_eq!(target.start, 3 + 4 + 1);
        assert_eq!(target.end, 11);
    }

    #[test]
    fn a_caret_before_the_space_has_no_argument() {
        assert_eq!(get_argument_completion_target("/cmd arg", 3), None);
        assert_eq!(get_argument_completion_target("/cmd arg", 0), None);
        // A caret past the value clamps like `slice(0, caret)`.
        assert_eq!(get_argument_completion_target("/cmd ar", 999).unwrap().prefix, "ar");
    }

    #[test]
    fn replacement_keeps_the_text_before_and_after_the_range() {
        let target = ArgumentCompletionTarget {
            command_name: "cmd".into(),
            prefix: "ar".into(),
            start: 5,
            end: 7,
        };
        let replaced = replace_argument_completion("/cmd ar tail", 7, 7, &target, "answer", None);
        assert_eq!(replaced.value, "/cmd answer tail");
        assert_eq!(replaced.caret, 11);
        assert_eq!(replaced.snapshot, "[\"/cmd answer tail\",11,11,null]");
    }

    #[test]
    fn snapshot_escaping_covers_control_characters() {
        assert_eq!(
            argument_completion_snapshot_key("a\tb\nc", 0, 1, Some("d\\\"e")),
            "[\"a\\tb\\nc\",0,1,\"d\\\\\\\"e\"]"
        );
    }
}
