//! Translated from pi-web components/SidebarIcons.tsx (numeric layout).

pub const SIDEBAR_ICON_SIZE: f32 = 13.0;
pub const SIDEBAR_ICON_STROKE: f32 = 2.0;
pub const MENTION_ICON_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_icons_matches_source() {
        assert_eq!(SIDEBAR_ICON_SIZE, 13.0);
    }
}

pub fn sidebar_icon_names()->&'static [&'static str]{
    &["plus","more","archive","restore","pin","pin-off","chevron","branch","fork","open-in-new-tab","trash","pencil","dot","dot-outline","check","close","folder","file","folder-plus","folder-open","terminal","clock","search","upload","download","copy","refresh","changes","eye"]
}
#[cfg(test)]
mod sidebar_icons_extra_tests {
    use super::*;
    #[test]
    fn icon_rules_match_source() {
        assert_eq!(sidebar_icon_names().len(),29);
        assert_eq!(sidebar_icon_names()[0],"plus");
    }
}
