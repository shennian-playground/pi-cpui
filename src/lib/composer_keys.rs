//! Translated from pi-web lib/composer-keys.ts (decision core;
//! menu-specific actions collapse to Menu variants for now).

pub const COMPOSITION_END_ENTER_GRACE_MS: f64 = 100.0;

#[derive(Clone, Debug, Default)]
pub struct ComposerKeyEvent {
    pub key: String,
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub is_composing: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ComposerKeyState {
    pub now: f64,
    pub last_composition_end_at: f64,
    pub is_mobile: bool,
    pub ctrl_enter_mode: bool,
    pub is_streaming: bool,
    pub extension_ui_open: bool,
    pub extension_ui_waiting: bool,
    pub can_steer: bool,
    pub can_follow_up: bool,
    pub can_abort: bool,
    pub history_items: usize,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposerKeyAction {
    Native,
    Prevent,
    OpenHistory,
    Abort,
    Send,
    QueueSteer,
    QueueFollowup,
}

pub fn composer_key_action(event: &ComposerKeyEvent, state: &ComposerKeyState) -> ComposerKeyAction {
    let enter_key = event.key == "Enter" && !event.shift;
    let send_shortcut = if state.ctrl_enter_mode {
        enter_key && (event.ctrl || event.meta)
    } else {
        enter_key
    };
    let accept_shortcut = if state.is_mobile { send_shortcut } else { enter_key };
    let recently_composed = state.now - state.last_composition_end_at < COMPOSITION_END_ENTER_GRACE_MS;
    if accept_shortcut && (event.is_composing || recently_composed) {
        return if recently_composed { ComposerKeyAction::Prevent } else { ComposerKeyAction::Native };
    }
    if event.key == "ArrowUp"
        && !event.is_composing
        && !state.is_streaming
        && state.history_items > 0
        && state.value.trim().is_empty()
    {
        return ComposerKeyAction::OpenHistory;
    }
    if event.key == "Escape"
        && !event.is_composing
        && state.is_streaming
        && state.can_abort
        && !state.extension_ui_waiting
    {
        return ComposerKeyAction::Abort;
    }
    if send_shortcut {
        if state.is_streaming && (state.can_steer || state.can_follow_up) {
            return if (event.alt && state.can_follow_up) || !state.can_steer {
                ComposerKeyAction::QueueFollowup
            } else {
                ComposerKeyAction::QueueSteer
            };
        }
        return ComposerKeyAction::Send;
    }
    ComposerKeyAction::Native
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_match_source() {
        let enter = ComposerKeyEvent { key: "Enter".into(), ..Default::default() };
        let state = ComposerKeyState { now: 10_000.0, ..Default::default() };
        assert_eq!(composer_key_action(&enter, &state), ComposerKeyAction::Send);
        let streaming = ComposerKeyState { is_streaming: true, can_steer: true, can_follow_up: true, ..state.clone() };
        assert_eq!(composer_key_action(&enter, &streaming), ComposerKeyAction::QueueSteer);
        let alt = ComposerKeyEvent { alt: true, ..enter.clone() };
        assert_eq!(composer_key_action(&alt, &streaming), ComposerKeyAction::QueueFollowup);
        let esc = ComposerKeyEvent { key: "Escape".into(), ..Default::default() };
        let abortable = ComposerKeyState { can_abort: true, ..streaming.clone() };
        assert_eq!(composer_key_action(&esc, &abortable), ComposerKeyAction::Abort);
        let ime = ComposerKeyState { last_composition_end_at: 9_950.0, ..state.clone() };
        assert_eq!(composer_key_action(&enter, &ime), ComposerKeyAction::Prevent);
    }
}
