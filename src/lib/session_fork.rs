//! Translated from pi-web lib/session-fork.ts, function by function, as far as it
//! is not the SDK's file I/O.
//!
//! The sidebar's Fork: pi's `/clone` (a copy of the current branch, positioned at
//! its leaf) done on disk, so it never needs, starts or touches an AgentSession and
//! works while the source runs. Unlike `/clone`, the copy is named: the source's
//! title plus a short random suffix (session-fork-name.ts).
//!
//! `SessionManager.open()`/`forkFrom()`/`createBranchedSession()` are the SDK's; the
//! refusals, their order and their messages are translated here, so the host calls
//! these guards before it touches a file.

use crate::lib::session_family::SIDE_SESSION_NAME;
use crate::lib::session_fork_name::{fork_session_name, session_display_title};
use crate::lib::session_tool_selection::read_session_tool_selection;
use crate::lib::session_file_references_core::SessionEntryRecord;
use crate::lib::side_session::{read_side_relation, side_executable_tool_names};

/// `SessionForkRefusal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionForkRefusal {
    NotFound,
    Unsaved,
    Empty,
    Subagent,
    Side,
    CwdInvalid,
    CwdExists,
}

impl SessionForkRefusal {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionForkRefusal::NotFound => "not_found",
            SessionForkRefusal::Unsaved => "unsaved",
            SessionForkRefusal::Empty => "empty",
            SessionForkRefusal::Subagent => "subagent",
            SessionForkRefusal::Side => "side",
            SessionForkRefusal::CwdInvalid => "cwd-invalid",
            SessionForkRefusal::CwdExists => "cwd-exists",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            SessionForkRefusal::NotFound => "Session not found",
            SessionForkRefusal::Unsaved => {
                "This session has not been saved yet. Send a message before forking it."
            }
            SessionForkRefusal::Empty => "Nothing to fork: the session has no messages",
            SessionForkRefusal::Subagent => "A subagent session cannot be forked",
            SessionForkRefusal::Side => "A side chat cannot be forked",
            SessionForkRefusal::CwdInvalid => "Directory does not exist",
            SessionForkRefusal::CwdExists => "The session's folder still exists",
        }
    }
}

/// `class SessionForkError`: the refusal code and the message the route answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionForkError {
    pub code: SessionForkRefusal,
    pub message: String,
}

impl SessionForkError {
    pub fn new(code: SessionForkRefusal, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The refusal as `readForkSourceTitle()`'s callers report it.
    pub fn from_code(code: SessionForkRefusal) -> Self {
        Self::new(code, code.message())
    }

    pub fn name(&self) -> &'static str {
        "SessionForkError"
    }
}

/// The session list's first message for a session with no user text
/// (`scanSessionFileInfo()`).
pub const NO_USER_TEXT: &str = "(no messages)";

/// What `readForkSourceTitle()` answers: `undefined` (the file cannot be read),
/// `null` (nothing to keep) or a title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkSourceTitle {
    /// `undefined`: the file cannot be read (not written yet), or the title is
    /// blank.
    Undefined,
    /// `null`: the list's "(no messages)" placeholder is no title to keep, and the
    /// copy is left unnamed.
    Null,
    Title(String),
}

/// `readForkSourceTitle()`: the title the sidebar shows for the source, read as the
/// session list reads its row — the newest `session_info` name in the file, else its
/// first user message.
pub fn read_fork_source_title(scanned: Option<(&Option<String>, &str)>) -> ForkSourceTitle {
    let Some((name, first_message)) = scanned else {
        return ForkSourceTitle::Undefined;
    };
    let has_name = name.as_ref().is_some_and(|name| !name.is_empty());
    if !has_name && first_message == NO_USER_TEXT {
        return ForkSourceTitle::Null;
    }
    let title = session_display_title("", name.as_deref(), first_message);
    let trimmed = title.trim();
    if trimmed.is_empty() {
        ForkSourceTitle::Undefined
    } else {
        ForkSourceTitle::Title(trimmed.to_string())
    }
}

/// `forkSessionBranch()`'s name: the source's title (its id when blank), the four
/// random hex digits and whether the source is itself a fork. `source_title` `None`
/// is the source's `null` — the copy is left unnamed.
pub fn fork_branch_name(
    source_title: Option<&str>,
    session_id: &str,
    suffix: &str,
    source_is_fork: bool,
) -> Option<String> {
    let source_title = source_title?;
    let base = match source_title.trim() {
        "" => session_id.chars().take(12).collect::<String>(),
        title => title.to_string(),
    };
    Some(fork_session_name(&base, suffix, source_is_fork))
}

/// `copySessionBranch()`'s guards, in the source's order.
///
/// `source_exists` is `existsSync(sourcePath)`, `live` is `liveLeafId !== undefined`,
/// `leaf_id` the leaf the copy starts from, `leaf_entry_exists`
/// `manager.getEntry(leafId)`, `has_message` whether the branch holds a `message`
/// entry, `is_subagent` `readSubagentRun(branch, "", sourcePath)` and `side_parent`
/// `readSideRelation(branch)`.
pub fn validate_branch_fork(
    source_exists: bool,
    live: bool,
    leaf_id: Option<&str>,
    leaf_entry_exists: bool,
    is_subagent: bool,
    side_parent: Option<&str>,
    has_message: bool,
) -> Result<(), SessionForkError> {
    if !source_exists {
        return Err(SessionForkError::from_code(if live {
            SessionForkRefusal::Unsaved
        } else {
            SessionForkRefusal::NotFound
        }));
    }
    let Some(_leaf_id) = leaf_id else {
        return Err(SessionForkError::from_code(SessionForkRefusal::Empty));
    };
    // The wrapper's leaf is an entry not written yet.
    if !leaf_entry_exists {
        return Err(SessionForkError::from_code(SessionForkRefusal::Unsaved));
    }
    // A copy carrying a subagent's metadata would be read as that subagent and
    // folded, out of sight, into its parent's family.
    if is_subagent {
        return Err(SessionForkError::from_code(SessionForkRefusal::Subagent));
    }
    // The same read for a side chat: forking it would leak its parent's context
    // into a visible session (ADR 0007; promote is the intended path).
    if side_parent.is_some() {
        return Err(SessionForkError::from_code(SessionForkRefusal::Side));
    }
    if !has_message {
        return Err(SessionForkError::from_code(SessionForkRefusal::Empty));
    }
    Ok(())
}

/// `forkSessionIntoCwd()`'s guards, in the source's order.
pub fn validate_fork_into_cwd(
    source_exists: bool,
    target_is_directory: bool,
    target_cwd: &str,
    source_cwd: Option<&str>,
    source_cwd_exists: bool,
    is_subagent: bool,
    side_parent: Option<&str>,
    has_message: bool,
) -> Result<(), SessionForkError> {
    if !source_exists {
        return Err(SessionForkError::from_code(SessionForkRefusal::NotFound));
    }
    if !target_is_directory {
        return Err(SessionForkError::new(
            SessionForkRefusal::CwdInvalid,
            format!("Directory does not exist: {}", target_cwd),
        ));
    }
    if let Some(source_cwd) = source_cwd {
        if !source_cwd.is_empty() && source_cwd_exists {
            return Err(SessionForkError::new(
                SessionForkRefusal::CwdExists,
                format!("The session's folder still exists: {}", source_cwd),
            ));
        }
    }
    if is_subagent {
        return Err(SessionForkError::from_code(SessionForkRefusal::Subagent));
    }
    if side_parent.is_some() {
        return Err(SessionForkError::from_code(SessionForkRefusal::Side));
    }
    if !has_message {
        return Err(SessionForkError::from_code(SessionForkRefusal::Empty));
    }
    Ok(())
}

/// `createSideSession()`'s default name: `SIDE_SESSION_NAME`.
pub fn side_session_name() -> &'static str {
    SIDE_SESSION_NAME
}

/// The tool pin the copy keeps: the parent's newest pin, read from the whole file
/// (the copy holds one branch, so the pin is written again before the boundary).
pub fn copy_tool_selection(entries: &[SessionEntryRecord]) -> Option<Vec<String>> {
    read_session_tool_selection(entries)
}

/// `createSideSession()`'s permitted tools: the copy's pin, cut down to the side
/// chat's own tools.
pub fn copy_permitted_tools(
    tool_selection: Option<&[String]>,
    recorded: Option<&[String]>,
) -> Vec<String> {
    side_executable_tool_names(tool_selection, recorded)
}

/// `collectBranchSystemMessages()`: the branch's system messages, by index — they
/// carry the prompt and the tool loadout.
pub fn collect_branch_system_messages(branch: &[SessionEntryRecord]) -> Vec<usize> {
    branch
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            entry.entry_type == "message"
                && entry
                    .message
                    .as_ref()
                    .and_then(|message| message.role.as_deref())
                    == Some("system")
        })
        .map(|(index, _)| index)
        .collect()
}

/// The lines of a session file `createSideSession()` rewrites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideSessionFileParts {
    pub header: String,
    pub first: String,
    pub rest: Vec<String>,
}

/// The split `createSideSession()` does: `readFileSync(...).trimEnd().split("\n")`.
pub fn split_side_session_file(file_text: &str) -> Option<SideSessionFileParts> {
    let trimmed = file_text.trim_end();
    let mut lines = trimmed.split('\n');
    let header = lines.next()?.to_string();
    let first = lines.next()?.to_string();
    Some(SideSessionFileParts {
        header,
        first,
        rest: lines.map(str::to_string).collect(),
    })
}

/// The rewritten file: the header, the side metadata, the first entry (chained
/// under the metadata), the rest, then the pin and the boundary — as
/// `createSideSession()` writes it.
pub fn join_side_session_file(
    parts: &SideSessionFileParts,
    metadata_json: &str,
    first_json: &str,
    added_json: &[String],
) -> String {
    let mut lines: Vec<String> = vec![
        parts.header.clone(),
        metadata_json.to_string(),
        first_json.to_string(),
    ];
    lines.extend(parts.rest.iter().cloned());
    lines.extend(added_json.iter().cloned());
    format!("{}\n", lines.join("\n"))
}

// TODO(untranslated): forkSessionBranch / createSideSession / forkSessionIntoCwd —
// `SessionManager.open()/forkFrom()/createBranchedSession()/appendSessionInfo()`,
// `randomBytes(2).toString("hex")` and `randomUUID()` are the SDK's file I/O and
// Node's crypto. The guards, names, refusal messages and the side-chat file rewrite
// are above; `session_file_write::write_unflushed_session` writes a shell-only copy.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::session_file_references_core::MessageRecord;

    fn message_entry(role: &str) -> SessionEntryRecord {
        SessionEntryRecord {
            entry_type: "message".into(),
            custom_type: None,
            data: None,
            message: Some(MessageRecord {
                role: Some(role.into()),
                tool_name: None,
                details: None,
                nested_calls: Vec::new(),
                full_output_path: None,
                strings: Vec::new(),
            }),
            strings: Vec::new(),
        }
    }

    #[test]
    fn a_source_title_is_its_name_or_first_message_and_null_for_no_text() {
        assert_eq!(read_fork_source_title(None), ForkSourceTitle::Undefined);
        assert_eq!(
            read_fork_source_title(Some((&None, NO_USER_TEXT))),
            ForkSourceTitle::Null
        );
        assert_eq!(
            read_fork_source_title(Some((&None, "hello"))),
            ForkSourceTitle::Title("hello".into())
        );
        assert_eq!(
            read_fork_source_title(Some((&Some("Named".into()), "hello"))),
            ForkSourceTitle::Title("Named".into())
        );
        assert_eq!(
            read_fork_source_title(Some((&Some("   ".into()), "  "))),
            ForkSourceTitle::Undefined
        );
    }

    #[test]
    fn a_fork_name_keeps_the_source_title_and_adds_the_suffix() {
        assert_eq!(
            fork_branch_name(Some("Weekly sync"), "550e8400-e29b-41d4-a716-446655440000", "3f9a", false),
            Some("Weekly sync · 3f9a".to_string())
        );
        // A blank title falls back to the source's id.
        assert_eq!(
            fork_branch_name(Some("  "), "550e8400-e29b-41d4-a716-446655440000", "3f9a", false),
            Some("550e8400-e29 · 3f9a".to_string())
        );
        // A null title leaves the copy unnamed.
        assert_eq!(fork_branch_name(None, "id", "3f9a", false), None);
    }

    #[test]
    fn the_branch_guards_run_in_the_sources_order() {
        assert_eq!(
            validate_branch_fork(false, false, None, false, false, None, false).unwrap_err().code,
            SessionForkRefusal::NotFound
        );
        assert_eq!(
            validate_branch_fork(false, true, None, false, false, None, false).unwrap_err().code,
            SessionForkRefusal::Unsaved
        );
        assert_eq!(
            validate_branch_fork(true, true, None, false, false, None, true).unwrap_err().code,
            SessionForkRefusal::Empty
        );
        assert_eq!(
            validate_branch_fork(true, true, Some("e1"), false, false, None, true)
                .unwrap_err()
                .code,
            SessionForkRefusal::Unsaved
        );
        assert_eq!(
            validate_branch_fork(true, true, Some("e1"), true, true, None, true)
                .unwrap_err()
                .code,
            SessionForkRefusal::Subagent
        );
        assert_eq!(
            validate_branch_fork(true, true, Some("e1"), true, false, Some("root"), true)
                .unwrap_err()
                .code,
            SessionForkRefusal::Side
        );
        assert_eq!(
            validate_branch_fork(true, true, Some("e1"), true, false, None, false)
                .unwrap_err()
                .code,
            SessionForkRefusal::Empty
        );
        assert!(validate_branch_fork(true, true, Some("e1"), true, false, None, true).is_ok());
    }

    #[test]
    fn the_folder_guards_name_the_folder() {
        assert_eq!(
            validate_fork_into_cwd(false, true, "/new", None, false, false, None, true)
                .unwrap_err()
                .code,
            SessionForkRefusal::NotFound
        );
        let error = validate_fork_into_cwd(true, false, "/new", None, false, false, None, true).unwrap_err();
        assert_eq!(error.code, SessionForkRefusal::CwdInvalid);
        assert_eq!(error.message, "Directory does not exist: /new");
        let error =
            validate_fork_into_cwd(true, true, "/new", Some("/old"), true, false, None, true).unwrap_err();
        assert_eq!(error.code, SessionForkRefusal::CwdExists);
        assert_eq!(error.message, "The session's folder still exists: /old");
        // A folder that is gone lets the fork through.
        assert!(validate_fork_into_cwd(true, true, "/new", Some("/old"), false, false, None, true).is_ok());
        // A session with no cwd recorded is not refused for one.
        assert!(validate_fork_into_cwd(true, true, "/new", None, false, false, None, true).is_ok());
        assert_eq!(
            validate_fork_into_cwd(true, true, "/new", None, false, false, Some("root"), true)
                .unwrap_err()
                .code,
            SessionForkRefusal::Side
        );
        assert_eq!(
            validate_fork_into_cwd(true, true, "/new", None, false, false, None, false)
                .unwrap_err()
                .code,
            SessionForkRefusal::Empty
        );
    }

    #[test]
    fn the_refusal_codes_and_messages_match_the_source() {
        assert_eq!(SessionForkRefusal::NotFound.as_str(), "not_found");
        assert_eq!(SessionForkRefusal::CwdInvalid.as_str(), "cwd-invalid");
        assert_eq!(SessionForkRefusal::CwdExists.as_str(), "cwd-exists");
        assert_eq!(
            SessionForkError::from_code(SessionForkRefusal::Empty).message,
            "Nothing to fork: the session has no messages"
        );
        assert_eq!(
            SessionForkError::from_code(SessionForkRefusal::Unsaved).message,
            "This session has not been saved yet. Send a message before forking it."
        );
        assert_eq!(side_session_name(), "Side chat");
        assert_eq!(SessionForkError::from_code(SessionForkRefusal::Side).name(), "SessionForkError");
    }

    #[test]
    fn the_branchs_system_messages_are_found_by_index() {
        let branch = vec![
            message_entry("system"),
            message_entry("user"),
            message_entry("system"),
        ];
        assert_eq!(collect_branch_system_messages(&branch), vec![0, 2]);
        assert!(collect_branch_system_messages(&[]).is_empty());
    }

    #[test]
    fn a_side_chat_file_is_rewritten_in_the_sources_order() {
        let file = "header\nfirst\nsecond\nthird\n";
        let parts = split_side_session_file(file).unwrap();
        assert_eq!(parts.header, "header");
        assert_eq!(parts.first, "first");
        assert_eq!(parts.rest, vec!["second", "third"]);
        assert_eq!(
            join_side_session_file(&parts, "meta", "first-fixed", &["pin".to_string(), "boundary".to_string()]),
            "header\nmeta\nfirst-fixed\nsecond\nthird\npin\nboundary\n"
        );
        assert!(split_side_session_file("only-header\n").is_none());
    }
}
