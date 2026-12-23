//! Translated from pi-web lib/composer-send.ts (pure decisions;
//! DOM/async lock handling stays in the component).

pub fn can_clear_builtin_command_input(message: &str, image_count: usize, submitted: &str) -> bool {
    image_count == 0 && message.trim() == submitted
}

#[derive(Clone, Debug, PartialEq)]
pub enum SendDecision {
    Nothing,
    BuiltinCommand,
    ShellBesideRun,
    QueueWhileStreaming,
    Send,
}

/// sendDraft's routing: empty does nothing, builtin slash first,
/// `!` runs beside a run, anything else queues while streaming.
pub fn send_decision(
    value: &str,
    image_count: usize,
    reference_count: usize,
    is_streaming: bool,
    builtin_handled: bool,
) -> SendDecision {
    let msg = value.trim();
    if msg.is_empty() && image_count == 0 && reference_count == 0 {
        return SendDecision::Nothing;
    }
    if builtin_handled {
        return SendDecision::BuiltinCommand;
    }
    if is_streaming && !(msg.starts_with('!') && image_count == 0) {
        return SendDecision::QueueWhileStreaming;
    }
    if is_streaming {
        return SendDecision::ShellBesideRun;
    }
    SendDecision::Send
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn send_matches_source() {
        assert_eq!(send_decision("  ", 0, 0, false, false), SendDecision::Nothing);
        assert_eq!(send_decision("hi", 0, 0, true, false), SendDecision::QueueWhileStreaming);
        assert_eq!(send_decision("!ls", 0, 0, true, false), SendDecision::ShellBesideRun);
        assert_eq!(send_decision("hi", 0, 0, false, false), SendDecision::Send);
        assert!(can_clear_builtin_command_input(" /help ", 0, "/help"));
        assert!(!can_clear_builtin_command_input("/help", 1, "/help"));
    }
}
