//! Translated from pi-web lib/top-panel-dismiss.ts (full logic).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TopPanel { Agents, Branches, System, Tools, Session, Debug }

pub fn closes_on_outside_press(panel: TopPanel) -> bool { panel != TopPanel::Debug }

pub fn is_press_outside<T: PartialEq>(composed_path: &[T], top_bar: Option<&T>) -> bool {
    match top_bar { Some(bar) => !composed_path.contains(bar), None => false }
}

#[derive(Clone, Debug, Default)]
pub struct EscapeEvent {
    pub key: String,
    pub default_prevented: bool,
    pub cancel_bubble: bool,
    pub is_composing: bool,
    pub key_code: Option<i32>,
}

pub fn should_close_top_panel_on_escape(event: &EscapeEvent, dialog_open: bool) -> bool {
    event.key == "Escape"
        && !event.default_prevented
        && !event.cancel_bubble
        && !event.is_composing
        && event.key_code != Some(229)
        && !dialog_open
}

pub fn escape_listener_decision(event: &EscapeEvent, dialog_open: bool, focus_in_top_bar: bool) -> Option<bool> {
    if !should_close_top_panel_on_escape(event, dialog_open) { return None; }
    Some(focus_in_top_bar)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn esc() -> EscapeEvent { EscapeEvent { key: "Escape".into(), ..Default::default() } }
    #[test]
    fn top_panel_dismiss_matches_source() {
        assert!(closes_on_outside_press(TopPanel::Agents));
        assert!(!closes_on_outside_press(TopPanel::Debug));
        assert!(is_press_outside(&[1, 2], Some(&3)));
        assert!(!is_press_outside(&[1, 2], Some(&2)));
        assert!(!is_press_outside(&[1], None::<&i32>));
        assert!(should_close_top_panel_on_escape(&esc(), false));
        assert!(!should_close_top_panel_on_escape(&esc(), true));
        let mut e = esc(); e.key_code = Some(229);
        assert!(!should_close_top_panel_on_escape(&e, false));
        assert_eq!(escape_listener_decision(&esc(), false, true), Some(true));
    }
}
