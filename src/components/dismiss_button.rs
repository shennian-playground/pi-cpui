//! Translated from pi-web components/DismissButton.tsx (numeric layout).

pub const DISMISS_BUTTON_SIZE: f32 = 24.0;
pub const DISMISS_BUTTON_RADIUS: f32 = 4.0;
pub const DISMISS_ICON_SIZE: f32 = 13.0;
pub const DISMISS_ICON_STROKE: f32 = 2.2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dismiss_matches_source() {
        assert_eq!(DISMISS_BUTTON_SIZE, 24.0);
        assert_eq!(DISMISS_ICON_SIZE, 13.0);
    }
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct DismissButtonSpec {
    pub size: f32,
    pub radius: f32,
    pub icon_size: f32,
    pub icon_stroke: f32,
    pub hovered: bool,
}
pub fn dismiss_button_spec(hovered:bool)->DismissButtonSpec{
    DismissButtonSpec{size:DISMISS_BUTTON_SIZE,radius:DISMISS_BUTTON_RADIUS,icon_size:DISMISS_ICON_SIZE,icon_stroke:DISMISS_ICON_STROKE,hovered}
}
pub fn dismiss_button_colors(hovered:bool)->(&'static str,&'static str){
    if hovered { ("var(--text-muted)","var(--bg-hover)") } else { ("var(--text-dim)","none") }
}
pub const DISMISS_ICON_PATHS: [&str;2] = ["m6 6 12 12","m18 6-12 12"];
#[cfg(test)]
mod dismiss_button_extra_tests {
    use super::*;
    #[test]
    fn hover_colors_match_source() {
        assert_eq!(dismiss_button_colors(true),("var(--text-muted)","var(--bg-hover)"));
        assert_eq!(dismiss_button_colors(false),("var(--text-dim)","none"));
    }
}
