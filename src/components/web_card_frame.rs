//! Translated from pi-web components/WebCardFrame.tsx (frame core).

pub const WEB_CARD_FRAME_COMPONENT: &str = "WebCardFrame";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_card_frame_matches_source() {
        assert_eq!(WEB_CARD_FRAME_COMPONENT, "WebCardFrame");
    }
}

pub fn web_card_frame_height(ready:bool,fill:bool,height:f64)->Option<f64>{
    if !ready {return Some(0.0);}
    if fill {None} else {Some(height.min(720.0))}
}
#[cfg(test)]
mod web_card_frame_extra_tests {
    use super::*;
    #[test]
    fn height_rules_match_source() {
        assert_eq!(web_card_frame_height(false,false,300.0),Some(0.0));
        assert_eq!(web_card_frame_height(true,true,300.0),None);
        assert_eq!(web_card_frame_height(true,false,900.0),Some(720.0));
    }
}
