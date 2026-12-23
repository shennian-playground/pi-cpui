//! Translated from pi-web hooks/useEnterSendMode.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterSendMode {
    Enter,
    CtrlEnter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterSendChoice {
    Enter,
    CtrlEnter,
    Unset,
}

pub const ENTER_SEND_MODE_STORAGE_KEY: &str = "pi-enter-send-mode";

pub fn parse_enter_send_choice(raw: Option<&str>) -> EnterSendChoice {
    match raw {
        Some("enter") => EnterSendChoice::Enter,
        Some("ctrlEnter") => EnterSendChoice::CtrlEnter,
        _ => EnterSendChoice::Unset,
    }
}

pub fn effective_enter_send_mode(stored: EnterSendChoice, is_mobile: bool) -> EnterSendMode {
    match stored {
        EnterSendChoice::Enter => EnterSendMode::Enter,
        EnterSendChoice::CtrlEnter => EnterSendMode::CtrlEnter,
        EnterSendChoice::Unset => {
            if is_mobile { EnterSendMode::CtrlEnter } else { EnterSendMode::Enter }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enter_matches_source() {
        assert_eq!(effective_enter_send_mode(EnterSendChoice::Unset, true), EnterSendMode::CtrlEnter);
        assert_eq!(effective_enter_send_mode(EnterSendChoice::Unset, false), EnterSendMode::Enter);
        assert_eq!(effective_enter_send_mode(EnterSendChoice::Enter, true), EnterSendMode::Enter);
    }
}
