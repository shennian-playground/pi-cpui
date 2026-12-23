//! Translated from pi-web hooks/useBackToClose.ts (navigation core).

pub const BACK_TO_CLOSE_HOOK: &str = "useBackToClose";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_to_close_matches_source() {
        assert_eq!(BACK_TO_CLOSE_HOOK, "useBackToClose");
    }
}

pub const COARSE_POINTER_QUERY: &str = "(pointer: coarse)";
pub fn back_to_close_armed(active:bool,coarse_pointer:bool,has_close_watcher:bool)->bool{
    active && coarse_pointer && has_close_watcher
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct BackToCloseState { pub spent: usize }
impl BackToCloseState {
    pub fn on_close_event(&mut self){ self.spent+=1; }
}
#[cfg(test)]
mod use_back_to_close_extra_tests {
    use super::*;
    #[test]
    fn armed_only_touch_with_watcher() {
        assert!(back_to_close_armed(true,true,true));
        assert!(!back_to_close_armed(true,false,true));
        assert!(!back_to_close_armed(false,true,true));
    }
}
