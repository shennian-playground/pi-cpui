//! Translated from pi-web hooks/useGroupDrag.ts (timing core).

pub const DRAG_START_PX: f64 = 4.0;
pub const LONG_PRESS_MS: u64 = 350;
pub const LONG_PRESS_SLOP_PX: f64 = 8.0;
pub const AUTO_SCROLL_MAX_STEP: f64 = 14.0;
pub const GHOST_GAP_PX: f64 = 28.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_drag_matches_source() {
        assert_eq!(LONG_PRESS_MS, 350);
    }
}

pub fn group_drag_distance(x1:f64,y1:f64,x2:f64,y2:f64)->f64{
    (x2-x1).hypot(y2-y1)
}
pub fn group_drag_auto_scroll_edge(layout:&str)->f64{
    if layout=="mobile" {48.0} else {32.0}
}
pub fn group_drag_same_drop(a:Option<(&str,&str,f64)>,b:Option<(&str,&str,f64)>)->bool{
    a==b
}
#[cfg(test)]
mod use_group_drag_extra_tests {
    use super::*;
    #[test]
    fn drag_rules_match_source() {
        assert_eq!(group_drag_distance(0.0,0.0,3.0,4.0),5.0);
        assert_eq!(group_drag_auto_scroll_edge("mobile"),48.0);
        assert_eq!(group_drag_auto_scroll_edge("desktop"),32.0);
        assert!(group_drag_same_drop(Some(("a","before",10.0)),Some(("a","before",10.0))));
    }
}
