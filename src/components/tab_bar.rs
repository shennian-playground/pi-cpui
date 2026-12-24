//! Translated from pi-web components/TabBar.tsx (numeric layout).

pub const TAB_GAP: f32 = 6.0;
pub const TAB_PADDING_LEFT: f32 = 12.0;
pub const TAB_PADDING_RIGHT: f32 = 6.0;
pub const TAB_FONT_SIZE: f32 = 12.0;
pub const TAB_ICON_SIZE: f32 = 13.0;
pub const TAB_CLOSE_SIZE: f32 = 24.0;
pub const TAB_CLOSE_RADIUS: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabbar_matches_source() {
        assert_eq!(TAB_FONT_SIZE, 12.0);
    }
}

pub fn tab_bar_next_index(key:&str,index:usize,count:usize)->Option<usize>{
    if count==0 {return None;}
    match key {
        "Home"=>Some(0),
        "End"=>Some(count-1),
        "ArrowRight"=>Some((index+1)%count),
        "ArrowLeft"=>Some((index+count-1)%count),
        _=>None,
    }
}
#[cfg(test)]
mod tab_bar_extra_tests {
    use super::*;
    #[test]
    fn tab_rules_match_source() {
        assert_eq!(tab_bar_next_index("ArrowRight",2,3),Some(0));
        assert_eq!(tab_bar_next_index("ArrowLeft",0,3),Some(2));
        assert_eq!(tab_bar_next_index("End",0,3),Some(2));
    }
}
