//! Translated from pi-web hooks/useScrollbarVisibility.ts (timing core).

pub const HIDE_DELAY_MS: u64 = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrollbar_visibility_matches_source() {
        assert_eq!(HIDE_DELAY_MS, 500);
    }
}

pub const SCROLLBAR_VISIBLE_CLASS: &str = "scrollbar-visible";
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ScrollbarEvent { PointerEnter, PointerLeave, Scroll, Dispose }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ScrollbarVisibilityState {
    pub visible: bool,
    pub hide_timer_pending: bool,
    pub disposed: bool,
}
impl Default for ScrollbarVisibilityState {
    fn default()->Self{ Self{visible:false,hide_timer_pending:false,disposed:false} }
}
pub fn scrollbar_visibility_transition(state:ScrollbarVisibilityState,event:ScrollbarEvent)->ScrollbarVisibilityState{
    let mut next=state;
    match event {
        ScrollbarEvent::PointerEnter=>{ next.visible=true; next.hide_timer_pending=false; }
        ScrollbarEvent::PointerLeave=>{ next.hide_timer_pending=true; }
        ScrollbarEvent::Scroll=>{ next.visible=true; next.hide_timer_pending=true; }
        ScrollbarEvent::Dispose=>{ next.disposed=true; next.hide_timer_pending=false; next.visible=false; }
    }
    next
}
pub fn scrollbar_hide_due(state:ScrollbarVisibilityState)->ScrollbarVisibilityState{
    ScrollbarVisibilityState{visible:false,hide_timer_pending:false,..state}
}
#[cfg(test)]
mod use_scrollbar_visibility_extra_tests {
    use super::*;
    #[test]
    fn show_hide_transitions_match_source() {
        let state=scrollbar_visibility_transition(ScrollbarVisibilityState::default(),ScrollbarEvent::Scroll);
        assert!(state.visible && state.hide_timer_pending);
        let hidden=scrollbar_hide_due(state);
        assert!(!hidden.visible);
        assert_eq!(HIDE_DELAY_MS,500);
    }
}
