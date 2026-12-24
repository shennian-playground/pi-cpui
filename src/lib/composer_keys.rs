//! Translated from pi-web lib/composer-keys.ts.
//!
//! What a key pressed in the composer does: the decision alone, made from the
//! key and the composer's state. Menus take their keys first (argument
//! completions, history, slash commands, @ files, # sessions, in that order),
//! then the composer's own: history on ArrowUp in an empty draft, Esc to stop
//! the run, the send shortcut. An IME composition never loses its Enter.

use crate::lib::composer_menus::cycle_list_index;
use crate::lib::composer_slash_commands::{submits_slash_command_on_enter, SlashCommandPaletteItem};

/// Enter just after an IME composition ends still belongs to it (Safari sends
/// it after `compositionend`).
pub const COMPOSITION_END_ENTER_GRACE_MS: u64 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerKeyEvent {
    pub key: String,
    pub shift_key: bool,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    /// An IME composition is under way (the event's own flag, its keyCode 229,
    /// or the composer's).
    pub is_composing: bool,
}

/// A list menu: whether it shows, its selected row, and how many rows it has.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ComposerListMenu {
    pub open: bool,
    pub index: i64,
    pub items: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterSendMode {
    Enter,
    CtrlEnter,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerSlashMenu {
    pub open: bool,
    pub selected: Option<SlashCommandPaletteItem>,
}

pub struct ComposerKeyState {
    pub now: u64,
    pub last_composition_end_at: u64,
    /// A phone keyboard: its Enter breaks lines, so menus take only the send
    /// shortcut.
    pub is_mobile: bool,
    pub enter_send_mode: EnterSendMode,
    pub is_streaming: bool,
    /// An extension's dialog is open: it hides the menus, which must not take
    /// keys then.
    pub extension_ui_open: bool,
    /// An extension waits on the person: Esc answers it, not the run.
    pub extension_ui_waiting: bool,
    pub can_steer: bool,
    pub can_follow_up: bool,
    pub can_abort: bool,
    /// Asked only on Esc: an argument completion (results shown or a request
    /// under way) takes it.
    pub argument_completion_owns_escape: bool,
    pub argument_completions: ComposerListMenu,
    pub history: ComposerListMenu,
    pub slash: ComposerSlashMenu,
    pub at: ComposerListMenu,
    pub hash: ComposerListMenu,
    /// The draft, for an exact slash command's one-Enter send and the
    /// empty-draft history key.
    pub value: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueMode {
    Steer,
    FollowUp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComposerKeyAction {
    /// Not the composer's: the textarea does what it does.
    Native,
    /// Swallowed: Enter just after a composition ended.
    Prevent,
    DismissArgumentCompletion,
    SelectArgumentCompletion { index: usize },
    ApplyArgumentCompletion { index: usize },
    SelectHistory { index: usize },
    CloseHistory,
    ApplyHistory { index: usize },
    OpenHistory,
    MoveSlash { direction: SlashDirection },
    CloseSlash,
    ApplySlash,
    /// An exact command the send shortcut submits as it is.
    SendSlash,
    SelectAt { index: usize },
    CloseAt,
    ApplyAt { index: usize },
    SelectHash { index: usize },
    CloseHash,
    ApplyHash { index: usize },
    Abort,
    Send,
    Queue { mode: QueueMode },
}

fn slash_direction(key: &str) -> Option<SlashDirection> {
    match key {
        "ArrowDown" => Some(SlashDirection::Down),
        "ArrowUp" => Some(SlashDirection::Up),
        "ArrowRight" => Some(SlashDirection::Right),
        "ArrowLeft" => Some(SlashDirection::Left),
        _ => None,
    }
}

/// `composerKeyAction(event, state)`.
pub fn composer_key_action(event: &ComposerKeyEvent, state: &ComposerKeyState) -> ComposerKeyAction {
    let key = event.key.as_str();
    let enter_key = key == "Enter" && !event.shift_key;
    let send_shortcut = match state.enter_send_mode {
        EnterSendMode::CtrlEnter => enter_key && (event.ctrl_key || event.meta_key),
        EnterSendMode::Enter => enter_key,
    };
    // Popup menus and the IME guard take plain Enter in either send mode on a
    // desktop keyboard. On a phone they take the send shortcut.
    let accept_shortcut = if state.is_mobile { send_shortcut } else { enter_key };
    let recently_composed = state.now.saturating_sub(state.last_composition_end_at) < COMPOSITION_END_ENTER_GRACE_MS;

    if accept_shortcut && (event.is_composing || recently_composed) {
        return if recently_composed {
            ComposerKeyAction::Prevent
        } else {
            ComposerKeyAction::Native
        };
    }

    if key == "Escape"
        && !event.is_composing
        && !state.extension_ui_open
        && state.argument_completion_owns_escape
    {
        return ComposerKeyAction::DismissArgumentCompletion;
    }

    let menus_take_keys = !state.extension_ui_open && !event.is_composing;
    let accepts = key == "Tab" || accept_shortcut;

    let argument = &state.argument_completions;
    if argument.items > 0 && menus_take_keys {
        if key == "ArrowDown" || key == "ArrowUp" {
            let delta = if key == "ArrowDown" { 1 } else { -1 };
            let count = argument.items as i64;
            return ComposerKeyAction::SelectArgumentCompletion {
                index: (((argument.index + delta) % count + count) % count) as usize,
            };
        }
        if accepts && (argument.index as usize) < argument.items {
            return ComposerKeyAction::ApplyArgumentCompletion { index: argument.index as usize };
        }
    }

    let history = &state.history;
    if history.open && menus_take_keys {
        if key == "ArrowDown" {
            return ComposerKeyAction::SelectHistory {
                index: (history.index + 1).min((history.items as i64 - 1).max(0)).max(0) as usize,
            };
        }
        if key == "ArrowUp" {
            return ComposerKeyAction::SelectHistory { index: (history.index - 1).max(0) as usize };
        }
        if key == "Escape" {
            return ComposerKeyAction::CloseHistory;
        }
        if accepts && (history.index as usize) < history.items {
            return ComposerKeyAction::ApplyHistory { index: history.index as usize };
        }
    }

    // A loading menu can be dismissed, but cannot navigate until it has rows.
    if state.slash.open && menus_take_keys {
        let selected = state.slash.selected.as_ref();
        if let (Some(direction), Some(_)) = (slash_direction(key), selected) {
            return ComposerKeyAction::MoveSlash { direction };
        }
        if key == "Escape" {
            return ComposerKeyAction::CloseSlash;
        }
        if key == "Tab" && selected.is_some() {
            return ComposerKeyAction::ApplySlash;
        }
        if accept_shortcut {
            if let Some(selected) = selected {
                return if send_shortcut
                    && submits_slash_command_on_enter(&state.value, selected, state.is_streaming)
                {
                    ComposerKeyAction::SendSlash
                } else {
                    ComposerKeyAction::ApplySlash
                };
            }
        }
    }

    // The @ file menu and the # session menu skip a composition, so IME
    // candidate navigation is never taken from it.
    let at = &state.at;
    if at.open && menus_take_keys {
        if key == "ArrowDown" {
            return ComposerKeyAction::SelectAt {
                index: cycle_list_index(at.index, at.items as i64, 1),
            };
        }
        if key == "ArrowUp" {
            return ComposerKeyAction::SelectAt {
                index: cycle_list_index(at.index, at.items as i64, -1),
            };
        }
        if key == "Escape" {
            return ComposerKeyAction::CloseAt;
        }
        if accepts && (at.index as usize) < at.items {
            return ComposerKeyAction::ApplyAt { index: at.index as usize };
        }
    }

    let hash = &state.hash;
    if hash.open && menus_take_keys {
        if key == "Escape" {
            return ComposerKeyAction::CloseHash;
        }
        if (hash.index as usize) < hash.items {
            if key == "ArrowDown" {
                return ComposerKeyAction::SelectHash {
                    index: cycle_list_index(hash.index, hash.items as i64, 1),
                };
            }
            if key == "ArrowUp" {
                return ComposerKeyAction::SelectHash {
                    index: cycle_list_index(hash.index, hash.items as i64, -1),
                };
            }
            if accepts {
                return ComposerKeyAction::ApplyHash { index: hash.index as usize };
            }
        }
    }

    if key == "ArrowUp"
        && !event.is_composing
        && !state.is_streaming
        && history.items > 0
        && state.value.trim().is_empty()
    {
        return ComposerKeyAction::OpenHistory;
    }

    // Esc stops the agent when no menu or IME composition is active and no
    // extension UI waits on the person.
    if key == "Escape"
        && !event.is_composing
        && state.is_streaming
        && state.can_abort
        && !state.extension_ui_waiting
    {
        return ComposerKeyAction::Abort;
    }

    if send_shortcut {
        if state.is_streaming && (state.can_steer || state.can_follow_up) {
            let follow_up = (event.alt_key && state.can_follow_up) || !state.can_steer;
            return ComposerKeyAction::Queue {
                mode: if follow_up { QueueMode::FollowUp } else { QueueMode::Steer },
            };
        }
        return ComposerKeyAction::Send;
    }
    ComposerKeyAction::Native
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::composer_slash_commands::{SlashCommandSource, SlashCommandPaletteItem};

    fn event(key: &str) -> ComposerKeyEvent {
        ComposerKeyEvent {
            key: key.into(),
            shift_key: false,
            alt_key: false,
            ctrl_key: false,
            meta_key: false,
            is_composing: false,
        }
    }

    fn menu(open: bool, index: i64, items: usize) -> ComposerListMenu {
        ComposerListMenu { open, index, items }
    }

    fn state() -> ComposerKeyState {
        ComposerKeyState {
            now: 10_000,
            last_composition_end_at: 0,
            is_mobile: false,
            enter_send_mode: EnterSendMode::Enter,
            is_streaming: false,
            extension_ui_open: false,
            extension_ui_waiting: false,
            can_steer: false,
            can_follow_up: false,
            can_abort: false,
            argument_completion_owns_escape: false,
            argument_completions: menu(false, 0, 0),
            history: menu(false, 0, 0),
            slash: ComposerSlashMenu { open: false, selected: None },
            at: menu(false, 0, 0),
            hash: menu(false, 0, 0),
            value: String::new(),
        }
    }

    fn slash_item(name: &str, streaming: bool) -> SlashCommandPaletteItem {
        SlashCommandPaletteItem {
            name: name.into(),
            description: String::new(),
            source: SlashCommandSource::Builtin,
            available_while_streaming: streaming,
            source_info_path: None,
        }
    }

    #[test]
    fn plain_enter_sends_normally() {
        assert_eq!(composer_key_action(&event("Enter"), &state()), ComposerKeyAction::Send);
    }

    #[test]
    fn composition_enter_is_guarded() {
        let mut composing = event("Enter");
        composing.is_composing = true;
        assert_eq!(composer_key_action(&composing, &state()), ComposerKeyAction::Native);
        let mut recent = state();
        recent.last_composition_end_at = recent.now - 50;
        assert_eq!(composer_key_action(&event("Enter"), &recent), ComposerKeyAction::Prevent);
        let mut old = state();
        old.last_composition_end_at = old.now - COMPOSITION_END_ENTER_GRACE_MS;
        assert_eq!(composer_key_action(&event("Enter"), &old), ComposerKeyAction::Send);
    }

    #[test]
    fn ctrl_enter_mode_requires_a_modifier() {
        let mut ctrl_mode = state();
        ctrl_mode.enter_send_mode = EnterSendMode::CtrlEnter;
        assert_eq!(composer_key_action(&event("Enter"), &ctrl_mode), ComposerKeyAction::Native);
        let mut with_ctrl = event("Enter");
        with_ctrl.ctrl_key = true;
        assert_eq!(composer_key_action(&with_ctrl, &ctrl_mode), ComposerKeyAction::Send);
        let mut with_meta = event("Enter");
        with_meta.meta_key = true;
        assert_eq!(composer_key_action(&with_meta, &ctrl_mode), ComposerKeyAction::Send);
    }

    #[test]
    fn escape_dismisses_argument_completion_first() {
        let mut value = state();
        value.argument_completion_owns_escape = true;
        assert_eq!(
            composer_key_action(&event("Escape"), &value),
            ComposerKeyAction::DismissArgumentCompletion
        );
    }

    #[test]
    fn argument_menu_cycles_and_applies() {
        let mut value = state();
        value.argument_completions = menu(true, 2, 3);
        assert_eq!(
            composer_key_action(&event("ArrowDown"), &value),
            ComposerKeyAction::SelectArgumentCompletion { index: 0 }
        );
        assert_eq!(
            composer_key_action(&event("ArrowUp"), &value),
            ComposerKeyAction::SelectArgumentCompletion { index: 1 }
        );
        assert_eq!(
            composer_key_action(&event("Enter"), &value),
            ComposerKeyAction::ApplyArgumentCompletion { index: 2 }
        );
        assert_eq!(composer_key_action(&event("Tab"), &value), ComposerKeyAction::ApplyArgumentCompletion { index: 2 });
    }

    #[test]
    fn history_menu_takes_arrows_escape_and_accepts() {
        let mut value = state();
        value.history = menu(true, 1, 3);
        assert_eq!(
            composer_key_action(&event("ArrowDown"), &value),
            ComposerKeyAction::SelectHistory { index: 2 }
        );
        assert_eq!(
            composer_key_action(&event("ArrowUp"), &value),
            ComposerKeyAction::SelectHistory { index: 0 }
        );
        assert_eq!(composer_key_action(&event("Escape"), &value), ComposerKeyAction::CloseHistory);
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::ApplyHistory { index: 1 });
    }

    #[test]
    fn slash_menu_moves_and_applies_or_sends_exact() {
        let mut value = state();
        value.slash = ComposerSlashMenu { open: true, selected: Some(slash_item("copy", true)) };
        assert_eq!(
            composer_key_action(&event("ArrowDown"), &value),
            ComposerKeyAction::MoveSlash { direction: SlashDirection::Down }
        );
        assert_eq!(composer_key_action(&event("Tab"), &value), ComposerKeyAction::ApplySlash);
        // Not typed in full: Enter completes it.
        value.value = "/cop".into();
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::ApplySlash);
        value.value = "/copy".into();
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::SendSlash);
        value.is_streaming = true;
        value.slash.selected = Some(slash_item("compact", false));
        value.value = "/compact".into();
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::ApplySlash);
    }

    #[test]
    fn at_and_hash_menus_cycle_and_close() {
        let mut value = state();
        value.at = menu(true, 1, 3);
        assert_eq!(composer_key_action(&event("ArrowDown"), &value), ComposerKeyAction::SelectAt { index: 2 });
        assert_eq!(composer_key_action(&event("ArrowUp"), &value), ComposerKeyAction::SelectAt { index: 0 });
        assert_eq!(composer_key_action(&event("Escape"), &value), ComposerKeyAction::CloseAt);
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::ApplyAt { index: 1 });

        let mut hash = state();
        hash.hash = menu(true, 0, 0);
        assert_eq!(composer_key_action(&event("Escape"), &hash), ComposerKeyAction::CloseHash);
        hash.hash = menu(true, 0, 2);
        assert_eq!(composer_key_action(&event("ArrowUp"), &hash), ComposerKeyAction::SelectHash { index: 1 });
        assert_eq!(composer_key_action(&event("Enter"), &hash), ComposerKeyAction::ApplyHash { index: 0 });
    }

    #[test]
    fn empty_draft_arrow_up_opens_history() {
        let mut value = state();
        value.history = menu(false, 0, 2);
        assert_eq!(composer_key_action(&event("ArrowUp"), &value), ComposerKeyAction::OpenHistory);
        value.is_streaming = true;
        assert_eq!(composer_key_action(&event("ArrowUp"), &value), ComposerKeyAction::Native);
        value.is_streaming = false;
        value.value = "x".into();
        assert_eq!(composer_key_action(&event("ArrowUp"), &value), ComposerKeyAction::Native);
    }

    #[test]
    fn escape_aborts_only_when_allowed() {
        let mut value = state();
        value.is_streaming = true;
        value.can_abort = true;
        assert_eq!(composer_key_action(&event("Escape"), &value), ComposerKeyAction::Abort);
        value.extension_ui_waiting = true;
        assert_eq!(composer_key_action(&event("Escape"), &value), ComposerKeyAction::Native);
        value.extension_ui_waiting = false;
        value.can_abort = false;
        assert_eq!(composer_key_action(&event("Escape"), &value), ComposerKeyAction::Native);
    }

    #[test]
    fn streaming_enter_queues_steer_or_follow_up() {
        let mut value = state();
        value.is_streaming = true;
        value.can_steer = true;
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::Queue { mode: QueueMode::Steer });
        let mut alt = event("Enter");
        alt.alt_key = true;
        value.can_follow_up = true;
        assert_eq!(composer_key_action(&alt, &value), ComposerKeyAction::Queue { mode: QueueMode::FollowUp });
        let mut only_follow_up = state();
        only_follow_up.is_streaming = true;
        only_follow_up.can_follow_up = true;
        assert_eq!(
            composer_key_action(&event("Enter"), &only_follow_up),
            ComposerKeyAction::Queue { mode: QueueMode::FollowUp }
        );
    }

    #[test]
    fn extension_ui_blocks_menus_but_not_send() {
        let mut value = state();
        value.extension_ui_open = true;
        value.history = menu(true, 0, 3);
        value.at = menu(true, 0, 3);
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::Send);
    }

    #[test]
    fn mobile_menus_take_only_the_send_shortcut() {
        let mut value = state();
        value.is_mobile = true;
        value.enter_send_mode = EnterSendMode::CtrlEnter;
        value.slash = ComposerSlashMenu { open: true, selected: Some(slash_item("copy", true)) };
        value.value = "/copy".into();
        assert_eq!(composer_key_action(&event("Enter"), &value), ComposerKeyAction::Native);
        let mut with_ctrl = event("Enter");
        with_ctrl.ctrl_key = true;
        assert_eq!(composer_key_action(&with_ctrl, &value), ComposerKeyAction::SendSlash);
    }
}
