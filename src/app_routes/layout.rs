//! Translated from pi-web app/layout.tsx (route core).

pub const ROUTE: &str = "app/layout.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn layout_theme_color(dark:bool)->&'static str{
    if dark {"#1a1a1a"} else {"#ffffff"}
}
pub fn layout_metadata_title()->&'static str{
    "Pi Web"
}
#[cfg(test)]
mod layout_extra_tests {
    use super::*;
    #[test]
    fn layout_rules_match_source() {
        assert_eq!(layout_theme_color(true),"#1a1a1a");
        assert_eq!(layout_theme_color(false),"#ffffff");
        assert_eq!(layout_metadata_title(),"Pi Web");
    }
}
