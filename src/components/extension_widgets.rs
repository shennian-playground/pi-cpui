//! Translated from pi-web components/ExtensionWidgets.tsx (widgets core).

pub const EXTENSION_WIDGETS_COMPONENT: &str = "ExtensionWidgets";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_widgets_matches_source() {
        assert_eq!(EXTENSION_WIDGETS_COMPONENT, "ExtensionWidgets");
    }
}

pub fn next_expanded_widget_key(current:Option<&str>,requested:&str)->Option<String>{
    if current==Some(requested) {None} else {Some(requested.to_string())}
}
pub fn default_expanded_widget_index(line_counts:&[usize])->Option<usize>{
    line_counts.iter().position(|count|*count>1 && *count<=3)
}
#[cfg(test)]
mod extension_widgets_extra_tests {
    use super::*;
    #[test]
    fn widget_rules_match_source() {
        assert_eq!(next_expanded_widget_key(Some("a"),"a"),None);
        assert_eq!(next_expanded_widget_key(Some("a"),"b").as_deref(),Some("b"));
        assert_eq!(default_expanded_widget_index(&[1,4,2]),Some(2));
    }
}
