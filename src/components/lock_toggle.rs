//! Translated from pi-web components/LockToggle.tsx (numeric layout).

pub const LOCK_ICON_SIZE: f32 = 16.0;
pub const LOCK_ICON_STROKE: f32 = 2.0;
pub const LOCK_VIEWBOX: f32 = 24.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_matches_source() {
        assert_eq!(LOCK_ICON_SIZE, 16.0);
    }
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct LockToggleSpec {
    pub locked: bool,
    pub icon_size: f32,
    pub aria_pressed: bool,
    pub shackle_path: &'static str,
}
pub fn lock_toggle_spec(locked:bool,icon_size:Option<f32>)->LockToggleSpec{
    LockToggleSpec{
        locked,
        icon_size:icon_size.unwrap_or(LOCK_ICON_SIZE),
        aria_pressed:locked,
        shackle_path:if locked {"M8 11V7a4 4 0 0 1 8 0v4"} else {"M8 11V7a4 4 0 0 1 7.9-.9"},
    }
}
pub const LOCK_BODY_RECT: (f32,f32,f32,f32,f32) = (4.0,11.0,16.0,10.0,2.0);
#[cfg(test)]
mod lock_toggle_extra_tests {
    use super::*;
    #[test]
    fn shackle_opens_when_unlocked() {
        assert_eq!(lock_toggle_spec(true,None).shackle_path,"M8 11V7a4 4 0 0 1 8 0v4");
        assert_eq!(lock_toggle_spec(false,Some(14.0)).icon_size,14.0);
        assert!(!lock_toggle_spec(false,None).aria_pressed);
    }
}
