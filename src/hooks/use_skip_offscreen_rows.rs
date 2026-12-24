//! Translated from pi-web hooks/useSkipOffscreenRows.ts (timing core).

pub const NEAR_MARGIN: &str = "100% 0px";
pub const FAR_MARGIN: &str = "125% 0px";
pub const RESIZE_SETTLE_MS: u64 = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skip_rows_matches_source() {
        assert_eq!(RESIZE_SETTLE_MS, 200);
    }
}

pub fn content_block_size(height:f64,padding_top:f64,padding_bottom:f64,border_top:f64,border_bottom:f64)->f64{
    (height-padding_top-padding_bottom-border_top-border_bottom).max(0.0)
}
pub fn skip_offscreen_supported(has_scroller:bool,has_intersection_observer:bool,has_resize_observer:bool,supports_content_visibility:bool)->bool{
    has_scroller && has_intersection_observer && has_resize_observer && supports_content_visibility
}
#[cfg(test)]
mod use_skip_offscreen_rows_extra_tests {
    use super::*;
    #[test]
    fn skip_rules_match_source() {
        assert_eq!(content_block_size(100.0,10.0,10.0,1.0,1.0),78.0);
        assert_eq!(content_block_size(5.0,10.0,0.0,0.0,0.0),0.0);
        assert!(skip_offscreen_supported(true,true,true,true));
        assert!(!skip_offscreen_supported(true,true,false,true));
    }
}
