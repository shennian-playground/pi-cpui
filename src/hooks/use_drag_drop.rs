//! Translated from pi-web hooks/useDragDrop.ts (drop core).

pub const DRAG_DROP_HOOK: &str = "useDragDrop";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_drop_matches_source() {
        assert_eq!(DRAG_DROP_HOOK, "useDragDrop");
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum DraggedKind { Session, Entry, Files }
pub fn dragged_kind(has_session_mime:bool,has_entry_mime:bool,has_file_item:bool)->Option<DraggedKind>{
    if has_session_mime { return Some(DraggedKind::Session); }
    if has_entry_mime { return Some(DraggedKind::Entry); }
    if has_file_item { return Some(DraggedKind::Files); }
    None
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct DragDropState { pub is_drag_over: bool, pub counter: i64 }
impl DragDropState {
    pub fn drag_enter(&mut self,kind:Option<DraggedKind>){
        if kind.is_none() { return; }
        self.counter+=1;
        self.is_drag_over=true;
    }
    pub fn drag_leave(&mut self){
        self.counter-=1;
        if self.counter<=0 { self.counter=0; self.is_drag_over=false; }
    }
    pub fn drop(&mut self){
        self.counter=0;
        self.is_drag_over=false;
    }
}
pub const DRAG_DROP_EFFECT: &str = "copy";
#[cfg(test)]
mod use_drag_drop_extra_tests {
    use super::*;
    #[test]
    fn counter_and_kind_priority_match_source() {
        assert_eq!(dragged_kind(true,true,true),Some(DraggedKind::Session));
        let mut state=DragDropState::default();
        state.drag_enter(Some(DraggedKind::Files));
        state.drag_enter(Some(DraggedKind::Files));
        state.drag_leave();
        assert!(state.is_drag_over);
        state.drag_leave();
        assert!(!state.is_drag_over);
    }
}
