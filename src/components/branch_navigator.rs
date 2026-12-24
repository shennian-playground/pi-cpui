//! Translated from pi-web components/BranchNavigator.tsx (numeric layout).

pub const BRANCH_ROW_HEIGHT: f32 = 24.0;
pub const BRANCH_GUTTER_WIDTH: f32 = 16.0;
pub const BRANCH_DOT_SIZE: f32 = 7.0;
pub const BRANCH_FONT_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branch_nav_matches_source() {
        assert_eq!(BRANCH_ROW_HEIGHT, 24.0);
    }
}

pub fn row_entry_labels(entry_ids:&[&str],labels:&[(&str,&str)])->Vec<String>{
    entry_ids.iter().filter_map(|id|labels.iter().find(|(key,_)|key==id).map(|(_,label)|label.to_string())).filter(|label|!label.is_empty()).collect()
}
#[cfg(test)]
mod branch_navigator_extra_tests {
    use super::*;
    #[test]
    fn label_rules_match_source() {
        assert_eq!(row_entry_labels(&["a","b","c"],&[("b","two"),("a","one")]),vec!["one","two"]);
    }
}
