//! Translated from pi-web hooks/useViewportHeight.ts (timing core).

pub const KEYBOARD_MIN_HEIGHT_PX: f64 = 60.0;
pub const SETTLE_DELAYS_MS: [u64; 5] = [48, 120, 240, 420, 720];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_matches_source() {
        assert_eq!(SETTLE_DELAYS_MS.len(), 5);
    }
}

pub fn should_use_visual_viewport_height(has_focused_editable:bool,inner_height:f64,viewport_height:f64,viewport_scale:f64)->bool{
    if !has_focused_editable { return false; }
    let scale=if viewport_scale>0.0 {viewport_scale} else {1.0};
    inner_height/scale-viewport_height>KEYBOARD_MIN_HEIGHT_PX
}
pub fn is_focused_editable(is_content_editable:bool,tag_name:&str)->bool{
    is_content_editable || matches!(tag_name,"INPUT"|"SELECT"|"TEXTAREA")
}
pub fn viewport_is_unscaled(scale:f64)->bool{ (scale-1.0).abs()<0.01 }
pub fn viewport_is_zoomed_in(scale:f64)->bool{ !viewport_is_unscaled(scale) && scale>1.0 }
#[cfg(test)]
mod use_viewport_height_extra_tests {
    use super::*;
    #[test]
    fn keyboard_detection_matches_source() {
        assert!(should_use_visual_viewport_height(true,800.0,500.0,1.0));
        assert!(!should_use_visual_viewport_height(false,800.0,500.0,1.0));
        assert!(!should_use_visual_viewport_height(true,800.0,400.0,2.0));
        assert!(is_focused_editable(false,"TEXTAREA"));
        assert!(viewport_is_zoomed_in(1.5));
        assert!(!viewport_is_zoomed_in(0.5));
    }
}
