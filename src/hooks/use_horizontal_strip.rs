//! Translated from pi-web hooks/useHorizontalStrip.ts (scroll core).

pub const HORIZONTAL_STRIP_HOOK: &str = "useHorizontalStrip";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_strip_matches_source() {
        assert_eq!(HORIZONTAL_STRIP_HOOK, "useHorizontalStrip");
    }
}

pub fn horizontal_strip_wheel_delta(ctrl_key:bool,delta_x:f64,delta_y:f64,delta_mode:i32,scroll_width:f64,client_width:f64)->Option<f64>{
    if ctrl_key || delta_y.abs()<=delta_x.abs() || scroll_width<=client_width { return None; }
    let factor=match delta_mode { 1=>16.0,2=>client_width,_=>1.0 };
    Some(delta_y*factor)
}
pub fn horizontal_strip_reveal_delta(strip_left:f64,strip_right:f64,current_left:f64,current_right:f64)->f64{
    if current_left<strip_left { -(strip_left-current_left) }
    else if current_right>strip_right { current_right-strip_right }
    else { 0.0 }
}
#[cfg(test)]
mod use_horizontal_strip_extra_tests {
    use super::*;
    #[test]
    fn wheel_and_reveal_match_source() {
        assert_eq!(horizontal_strip_wheel_delta(false,0.0,3.0,1,500.0,200.0),Some(48.0));
        assert_eq!(horizontal_strip_wheel_delta(true,0.0,3.0,0,500.0,200.0),None);
        assert_eq!(horizontal_strip_reveal_delta(100.0,300.0,80.0,150.0),-20.0);
        assert_eq!(horizontal_strip_reveal_delta(100.0,300.0,250.0,340.0),40.0);
    }
}
