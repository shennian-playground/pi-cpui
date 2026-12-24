//! Translated from pi-web components/MobileMinimap.tsx (minimap core).

pub const MOBILE_MINIMAP_ICON_SIZE: f32 = 16.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mobile_minimap_matches_source() {
        assert_eq!(MOBILE_MINIMAP_ICON_SIZE, 16.0);
    }
}

pub fn mobile_minimap_center_scroll_top(item_offset_top:f64,body_client_height:f64,item_offset_height:f64)->f64{
    (item_offset_top-(body_client_height-item_offset_height)/2.0).max(0.0)
}
#[cfg(test)]
mod mobile_minimap_extra_tests {
    use super::*;
    #[test]
    fn center_rule_matches_source() {
        assert_eq!(mobile_minimap_center_scroll_top(500.0,600.0,100.0),250.0);
        assert_eq!(mobile_minimap_center_scroll_top(100.0,600.0,100.0),0.0);
    }
}
