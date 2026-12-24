//! Translated from pi-web lib/turn-views.ts, function by function:
//! `withAssistantBlocks(message, content, { omitUsage, omitStop })` — a copy
//! of the message with the given content, its `usage` cleared when
//! `omitUsage`, and its `stopReason`/`errorMessage` cleared when `omitStop`
//! ("how the message ended is said once, under the answer");
//! `getFinalAnswerViews(cache, message)` — the cached views when present; else
//! `splitFinalAssistantBlocks(message)`'s answer block; the `answer` is a copy
//! with just the answer blocks when the message has answer blocks, an
//! assistant error message, is truncated or is aborted, else null; the
//! `processEnd` is the index in `message.content` of the first answer block;
//! the `process` is a copy with `content.slice(0, processEnd < 0 ? undefined :
//! processEnd)` (keeping the original prefix so deferred thinking retains its
//! stored block indices), omitting usage and stop when there is an answer; the
//! views are cached per stored message, which is never mutated (MessageView is
//! memoized, and copies built afresh on each render defeat it, #1005); and
//! `keepWrittenFiles(views, next)` — the previous list while the turn still
//! wrote the same files (same length, every `filePath` equal at the same
//! index), else the new list stored on the views.
//!
//! Integration: `splitFinalAssistantBlocks`, `getAssistantErrorMessage`,
//! `isAssistantTruncated` and `isAssistantAborted` (lib/message-display.ts) are
//! passed in as callbacks; `WrittenFile` (lib/turn-written-files.ts) is the
//! file path here.

pub const MODULE: &str = "lib/turn-views.ts";

/// A content block as these views move it around: its kind and the original
/// index it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewBlock {
    pub kind: String,
    pub index: usize,
}

/// The assistant message fields the views copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewMessage {
    pub id: u64,
    pub content: Vec<ViewBlock>,
    pub usage: Option<String>,
    pub stop_reason: Option<String>,
    pub error_message: Option<String>,
    pub has_seven_blocks: bool,
}

/// What the chat shows of a turn's final assistant message, apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalAnswerViews {
    /// The answer under the process group; null when the turn has none.
    pub answer: Option<ViewMessage>,
    /// What the message did before its answer, inside the process group.
    pub process: ViewMessage,
    pub written_files: Option<Vec<String>>,
}

/// `withAssistantBlocks(message, content, options)`.
pub fn with_assistant_blocks(
    message: &ViewMessage,
    content: Vec<ViewBlock>,
    omit_usage: bool,
    omit_stop: bool,
) -> ViewMessage {
    let mut next = ViewMessage {
        content,
        ..message.clone()
    };
    if omit_usage {
        next.usage = None;
    }
    // How the message ended is said once, under the answer.
    if omit_stop {
        next.stop_reason = None;
        next.error_message = None;
    }
    next
}

/// `getFinalAnswerViews(cache, message)` with the message-display helpers and
/// the cache passed in: `cached` is `cache.get(message)`; `answer_block_indices`
/// is the answer blocks' positions in `message.content`
/// (`splitFinalAssistantBlocks`); `assistant_error` is
/// `getAssistantErrorMessage(message)`; `truncated`/`aborted` are the
/// message-display predicates; `store` is `cache.set(message, views)`.
pub fn get_final_answer_views(
    message: &ViewMessage,
    cached: Option<FinalAnswerViews>,
    answer_block_indices: impl Fn(&ViewMessage) -> Vec<usize>,
    assistant_error: impl Fn(&ViewMessage) -> Option<String>,
    truncated: impl Fn(&ViewMessage) -> bool,
    aborted: impl Fn(&ViewMessage) -> bool,
    store: impl FnOnce(FinalAnswerViews),
) -> FinalAnswerViews {
    if let Some(cached) = cached {
        return cached;
    }
    let indices = answer_block_indices(message);
    let answer_blocks: Vec<ViewBlock> = indices
        .iter()
        .filter_map(|index| message.content.get(*index).cloned())
        .collect();
    let has_answer = !answer_blocks.is_empty()
        || assistant_error(message).is_some()
        || truncated(message)
        || aborted(message);
    let answer = if has_answer {
        Some(with_assistant_blocks(message, answer_blocks, false, false))
    } else {
        None
    };
    let process_end = indices.first().copied();
    let process_content = match process_end {
        Some(end) => message.content[..end].to_vec(),
        None => message.content.clone(),
    };
    let omit = answer.is_some();
    let views = FinalAnswerViews {
        answer,
        process: with_assistant_blocks(message, process_content, omit, omit),
        written_files: None,
    };
    store(views.clone());
    views
}

/// `keepWrittenFiles(views, next)`: the list passed last time while the turn
/// still wrote the same files.
pub fn keep_written_files(
    views: &mut FinalAnswerViews,
    next: Vec<String>,
) -> Vec<String> {
    if let Some(previous) = &views.written_files {
        if previous.len() == next.len()
            && previous
                .iter()
                .zip(next.iter())
                .all(|(file, next_file)| file == next_file)
        {
            return previous.clone();
        }
    }
    views.written_files = Some(next.clone());
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> ViewMessage {
        ViewMessage {
            id: 1,
            content: vec![
                ViewBlock {
                    kind: "thinking".into(),
                    index: 0,
                },
                ViewBlock {
                    kind: "text".into(),
                    index: 1,
                },
            ],
            usage: Some("10".into()),
            stop_reason: Some("stop".into()),
            error_message: Some("boom".into()),
            has_seven_blocks: false,
        }
    }

    fn views_for(
        message: &ViewMessage,
        answer_indices: Vec<usize>,
        error: bool,
        truncated: bool,
        aborted: bool,
    ) -> FinalAnswerViews {
        let mut stored: Option<FinalAnswerViews> = None;
        let views = get_final_answer_views(
            message,
            None,
            |_| answer_indices.clone(),
            |_| error.then(|| "an error".to_string()),
            |_| truncated,
            |_| aborted,
            |value| stored = Some(value),
        );
        assert!(stored.is_some());
        views
    }

    #[test]
    fn the_block_copy_matches_source() {
        let message = message();
        // Without options: the content changes, the rest stays.
        let copy = with_assistant_blocks(&message, vec![], false, false);
        assert_eq!(copy.usage, message.usage);
        assert_eq!(copy.stop_reason, message.stop_reason);
        assert!(copy.content.is_empty());
        // With omitUsage: only usage cleared.
        let copy = with_assistant_blocks(&message, vec![], true, false);
        assert_eq!(copy.usage, None);
        assert_eq!(copy.stop_reason, message.stop_reason);
        // With omitStop: stopReason and errorMessage cleared.
        let copy = with_assistant_blocks(&message, vec![], false, true);
        assert_eq!(copy.usage, message.usage);
        assert_eq!(copy.stop_reason, None);
        assert_eq!(copy.error_message, None);
    }

    #[test]
    fn a_cached_view_is_returned_as_is() {
        let message = message();
        let cached = FinalAnswerViews {
            answer: None,
            process: message.clone(),
            written_files: None,
        };
        let views = get_final_answer_views(
            &message,
            Some(cached.clone()),
            |_| panic!("the cache hit: no split"),
            |_| panic!("the cache hit: no error check"),
            |_| panic!("the cache hit: no truncated check"),
            |_| panic!("the cache hit: no aborted check"),
            |_| panic!("the cache hit: not stored again"),
        );
        assert_eq!(views, cached);
    }

    #[test]
    fn the_answer_and_process_split_at_the_first_answer_block() {
        let message = message();
        let views = views_for(&message, vec![1], false, false, false);
        let answer = views.answer.unwrap();
        assert_eq!(answer.content.len(), 1);
        assert_eq!(answer.content[0].index, 1);
        // The answer keeps its usage and stop reason.
        assert_eq!(answer.usage, message.usage);
        assert_eq!(answer.stop_reason, message.stop_reason);
        // The process keeps the thinking block only, without usage and stop.
        assert_eq!(views.process.content.len(), 1);
        assert_eq!(views.process.content[0].index, 0);
        assert_eq!(views.process.usage, None);
        assert_eq!(views.process.stop_reason, None);
        assert_eq!(views.process.error_message, None);
    }

    #[test]
    fn an_error_truncated_or_aborted_message_still_has_an_answer() {
        let message = message();
        // No answer blocks, but an error.
        let views = views_for(&message, vec![], true, false, false);
        let answer = views.answer.unwrap();
        assert!(answer.content.is_empty());
        // The whole content is the process when there are no answer blocks.
        assert_eq!(views.process.content.len(), 2);
        // Truncated alone also gives an answer.
        let views = views_for(&message, vec![], false, true, false);
        assert!(views.answer.is_some());
        // Aborted alone too.
        let views = views_for(&message, vec![], false, false, true);
        assert!(views.answer.is_some());
    }

    #[test]
    fn a_plain_process_message_has_no_answer() {
        let message = message();
        let views = views_for(&message, vec![], false, false, false);
        assert_eq!(views.answer, None);
        // Without an answer the process keeps its usage and stop reason.
        assert_eq!(views.process.usage, message.usage);
        assert_eq!(views.process.stop_reason, message.stop_reason);
        assert_eq!(views.process.content.len(), 2);
    }

    #[test]
    fn the_written_files_are_kept_while_unchanged() {
        let message = message();
        let mut views = views_for(&message, vec![1], false, false, false);
        let first = keep_written_files(&mut views, vec!["a.ts".to_string()]);
        assert_eq!(first, vec!["a.ts".to_string()]);
        // Same list: the same value comes back.
        let again = keep_written_files(&mut views, vec!["a.ts".to_string()]);
        assert_eq!(again, first);
        // A different file: the new list is kept.
        let changed = keep_written_files(&mut views, vec!["b.ts".to_string()]);
        assert_eq!(changed, vec!["b.ts".to_string()]);
        assert_eq!(views.written_files, Some(vec!["b.ts".to_string()]));
        // A different length: the new list is kept.
        let longer = keep_written_files(
            &mut views,
            vec!["b.ts".to_string(), "c.ts".to_string()],
        );
        assert_eq!(longer.len(), 2);
    }
}
