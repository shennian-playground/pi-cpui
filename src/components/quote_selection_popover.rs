//! Translated from pi-web components/QuoteSelectionPopover.tsx (numeric layout).

pub const QUOTE_POPOVER_RADIUS: f32 = 6.0;
pub const QUOTE_POPOVER_PADDING: f32 = 3.0;
pub const QUOTE_POPOVER_OPEN_PADDING: f32 = 12.0;
pub const QUOTE_POPOVER_OPEN_WIDTH: f32 = 420.0;
pub const QUOTE_BUTTON_HEIGHT: f32 = 35.0;
pub const QUOTE_BUTTON_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quote_matches_source() {
        assert_eq!(QUOTE_BUTTON_HEIGHT, 35.0);
    }
}

pub fn quote_popover_position(inner_width:f64,inner_height:f64,rect_left:f64,rect_width:f64,rect_bottom:f64)->(f64,f64){
    let top=(inner_height-44.0).min(rect_bottom+8.0);
    let left=64.0f64.max((inner_width-64.0).min(rect_left+rect_width/2.0));
    (top,left)
}
#[cfg(test)]
mod quote_selection_popover_extra_tests {
    use super::*;
    #[test]
    fn position_rules_match_source() {
        assert_eq!(quote_popover_position(800.0,600.0,100.0,50.0,200.0),(208.0,125.0));
        assert_eq!(quote_popover_position(800.0,600.0,0.0,10.0,590.0),(556.0,64.0));
    }
}
