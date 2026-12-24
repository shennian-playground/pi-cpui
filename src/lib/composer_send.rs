//! Translated from pi-web lib/composer-send.ts.
//!
//! What the composer does with its draft when it is sent: a built-in slash
//! command runs with the composer locked, a message goes to the agent, and
//! while a run streams it is steered or queued as a follow-up.
//!
//! TODO(untranslated): runLockedBuiltinCommand / builtinCommandFocusEffect /
//! sendDraft / queueDraft — promise awaiting, `document.activeElement`, focus
//! and the built-in command handler are host code. The routing decisions and
//! the queue/steer branches are translated here.

use crate::lib::composer_slash_commands::{
    can_run_builtin_slash_command_while_streaming, offers_builtin_slash_command_while_streaming,
};
use crate::lib::mcp_command::is_bare_mcp_command;
use crate::lib::session_reference_target::{with_session_references, SessionReferenceTarget};

pub fn can_clear_builtin_command_input(message: &str, image_count: usize, submitted_message: &str) -> bool {
    image_count == 0 && message.trim() == submitted_message
}

/// `runLockedBuiltinCommand`'s early gate: images, no slash, or no handler all
/// mean "not a built-in command".
pub fn is_locked_builtin_command(attached_image_count: usize, msg: &str, has_handler: bool) -> bool {
    attached_image_count == 0 && msg.starts_with('/') && has_handler
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendDecision {
    Nothing,
    BuiltinCommand,
    StopWhileStreaming,
    Send,
}

/// `sendDraft`'s routing. `builtin_allowed` includes both "not streaming" and
/// a stream-capable built-in or bare `/mcp`; `builtin_handled` is the
/// handler's answer.
pub fn send_decision(
    value: &str,
    image_count: usize,
    reference_count: usize,
    is_streaming: bool,
    builtin_allowed: bool,
    builtin_handled: bool,
) -> SendDecision {
    let msg = value.trim();
    if msg.is_empty() && image_count == 0 && reference_count == 0 {
        return SendDecision::Nothing;
    }
    if builtin_allowed && builtin_handled {
        return SendDecision::BuiltinCommand;
    }
    // A `!` command runs beside the run; anything else queues.
    if is_streaming && !(msg.starts_with('!') && image_count == 0) {
        return SendDecision::StopWhileStreaming;
    }
    SendDecision::Send
}

/// The source's `withSessionReferences(msg, references)` step.
pub fn outgoing_message(value: &str, references: &[SessionReferenceTarget]) -> String {
    with_session_references(value.trim(), references)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueMode {
    Steer,
    FollowUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueOutcome {
    Nothing,
    /// A shell command: send it, never steer it.
    SendShell,
    RunBuiltin,
    /// Run a bare `/mcp`; queue only when the handler did not handle it.
    RunBuiltinThenQueue(QueueMode),
    Queue(QueueMode),
}

/// `queueDraft`'s routing. `has_on_builtin` and `has_streaming_behavior` mirror
/// the optional callbacks.
pub fn queue_decision(
    value: &str,
    image_count: usize,
    reference_count: usize,
    mode: QueueMode,
    has_on_builtin: bool,
    has_streaming_behavior: bool,
) -> QueueOutcome {
    let text = value.trim();
    // `msg` in the source is `withSessionReferences(text, references)`; the
    // appended tokens only matter for the empty check and the command tests.
    let msg = text;
    if msg.is_empty() && image_count == 0 && reference_count == 0 {
        return QueueOutcome::Nothing;
    }
    if text.starts_with('!') && image_count == 0 {
        return QueueOutcome::SendShell;
    }
    let _ = has_streaming_behavior;
    if image_count == 0 && has_on_builtin && can_run_builtin_slash_command_while_streaming(msg) {
        return QueueOutcome::RunBuiltin;
    }
    if image_count == 0 && has_on_builtin && is_bare_mcp_command(msg) {
        return QueueOutcome::RunBuiltinThenQueue(mode);
    }
    QueueOutcome::Queue(mode)
}

/// Whether a message sent while streaming goes to the built-in handler first.
pub fn builtin_allowed_while_streaming(msg: &str, is_streaming: bool) -> bool {
    !is_streaming || offers_builtin_slash_command_while_streaming(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::session_reference_target::SessionReferenceTarget;

    #[test]
    fn clear_only_matches_the_submitted_text_without_images() {
        assert!(can_clear_builtin_command_input(" /help ", 0, "/help"));
        assert!(!can_clear_builtin_command_input("/help", 1, "/help"));
        assert!(!can_clear_builtin_command_input("/help x", 0, "/help"));
    }

    #[test]
    fn locked_gate_matches_source() {
        assert!(is_locked_builtin_command(0, "/compact", true));
        assert!(!is_locked_builtin_command(1, "/compact", true));
        assert!(!is_locked_builtin_command(0, "hi", true));
        assert!(!is_locked_builtin_command(0, "/compact", false));
    }

    #[test]
    fn send_routing_matches_source() {
        assert_eq!(send_decision("  ", 0, 0, false, false, false), SendDecision::Nothing);
        assert_eq!(send_decision("hi", 0, 1, false, false, false), SendDecision::Send);
        assert_eq!(send_decision("/copy", 0, 0, false, true, true), SendDecision::BuiltinCommand);
        assert_eq!(send_decision("/copy", 0, 0, false, true, false), SendDecision::Send);
        assert_eq!(send_decision("/copy", 0, 0, true, true, true), SendDecision::BuiltinCommand);
        assert_eq!(send_decision("hi", 0, 0, true, true, false), SendDecision::StopWhileStreaming);
        assert_eq!(send_decision("!ls", 0, 0, true, true, false), SendDecision::Send);
        assert_eq!(send_decision("!ls", 1, 0, true, true, false), SendDecision::StopWhileStreaming);
    }

    #[test]
    fn builtin_allowed_reflects_streaming_capability() {
        assert!(builtin_allowed_while_streaming("/compact", false));
        assert!(!builtin_allowed_while_streaming("/compact", true));
        assert!(builtin_allowed_while_streaming("/session", true));
        assert!(builtin_allowed_while_streaming("/mcp", true));
    }

    #[test]
    fn outgoing_message_appends_reference_tokens() {
        let reference = SessionReferenceTarget {
            id: "s1".into(),
            title: "One".into(),
            cwd: None,
            modified: None,
        };
        let message = outgoing_message("hello", &[reference]);
        assert!(message.starts_with("hello"));
        assert!(message.contains("#session:s1"));
        assert_eq!(outgoing_message("hi", &[]), "hi");
    }

    #[test]
    fn queue_routing_prefers_shell_then_builtins() {
        assert_eq!(queue_decision("", 0, 0, QueueMode::Steer, false, false), QueueOutcome::Nothing);
        assert_eq!(queue_decision("hi", 1, 0, QueueMode::Steer, false, false), QueueOutcome::Queue(QueueMode::Steer));
        assert_eq!(queue_decision("!ls", 0, 0, QueueMode::FollowUp, true, false), QueueOutcome::SendShell);
        assert_eq!(queue_decision("/session", 0, 0, QueueMode::Steer, true, false), QueueOutcome::RunBuiltin);
        assert_eq!(queue_decision("/session", 1, 0, QueueMode::Steer, true, false), QueueOutcome::Queue(QueueMode::Steer));
        assert_eq!(
            queue_decision("/mcp", 0, 0, QueueMode::FollowUp, true, false),
            QueueOutcome::RunBuiltinThenQueue(QueueMode::FollowUp)
        );
        assert_eq!(queue_decision("/compact", 0, 0, QueueMode::Steer, true, false), QueueOutcome::Queue(QueueMode::Steer));
        assert_eq!(queue_decision("/compact", 0, 0, QueueMode::Steer, false, false), QueueOutcome::Queue(QueueMode::Steer));
    }
}

#[cfg(test)]
mod composer_send_depth_tests {
    use super::*;

    #[test]
    fn a_reference_only_draft_is_not_empty() {
        // `if (!msg && !images.length) return;` sees `withSessionReferences()`,
        // which appends a token even for an emptied draft.
        assert_eq!(
            queue_decision("", 0, 1, QueueMode::Steer, false, false),
            QueueOutcome::Queue(QueueMode::Steer)
        );
        assert_eq!(
            queue_decision("   ", 0, 2, QueueMode::FollowUp, false, false),
            QueueOutcome::Queue(QueueMode::FollowUp)
        );
        assert_eq!(
            queue_decision("", 0, 0, QueueMode::FollowUp, false, false),
            QueueOutcome::Nothing
        );
    }

    #[test]
    fn send_treats_a_shell_command_with_images_as_an_ordinary_message() {
        // `!(msg.startsWith("!") && !attachedImages.length)`.
        assert_eq!(
            send_decision("!ls", 1, 0, true, true, false),
            SendDecision::StopWhileStreaming
        );
        assert_eq!(
            send_decision("!ls", 0, 0, true, true, false),
            SendDecision::Send
        );
        // A built-in wins even while streaming.
        assert_eq!(
            send_decision("/session", 0, 0, true, true, true),
            SendDecision::BuiltinCommand
        );
        // Only reference chips count as content.
        assert_eq!(
            send_decision("", 0, 1, false, false, false),
            SendDecision::Send
        );
    }

    #[test]
    fn queue_runs_builtins_before_shells_are_considered() {
        // The source tests `!` first, then the built-in, then `/mcp`.
        assert_eq!(
            queue_decision("!ls", 0, 0, QueueMode::Steer, true, true),
            QueueOutcome::SendShell
        );
        assert_eq!(
            queue_decision("/mcp", 0, 0, QueueMode::Steer, false, true),
            QueueOutcome::Queue(QueueMode::Steer)
        );
        assert_eq!(
            queue_decision("/mcp", 0, 0, QueueMode::Steer, true, true),
            QueueOutcome::RunBuiltinThenQueue(QueueMode::Steer)
        );
        assert_eq!(
            queue_decision("/session", 0, 0, QueueMode::FollowUp, true, true),
            QueueOutcome::RunBuiltin
        );
    }

    #[test]
    fn images_block_every_builtin_branch() {
        for value in ["/session", "/mcp", "/help"] {
            assert_eq!(
                queue_decision(value, 1, 0, QueueMode::Steer, true, false),
                QueueOutcome::Queue(QueueMode::Steer)
            );
        }
        assert!(!is_locked_builtin_command(1, "/compact", true));
        assert!(!can_clear_builtin_command_input("/x", 1, "/x"));
    }
}
