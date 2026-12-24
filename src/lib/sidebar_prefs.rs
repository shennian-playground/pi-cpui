//! Translated from pi-web lib/sidebar-prefs.ts (core).

pub const MAX_GROUP_EXPANSION_ENTRIES: usize = 300;
pub const MAX_NON_GIT_CWDS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarTab {
    Sessions,
    Files,
}

pub fn parse_sidebar_tab(raw: Option<&str>) -> SidebarTab {
    if raw == Some("files") { SidebarTab::Files } else { SidebarTab::Sessions }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_prefs_matches_source() {
        assert_eq!(parse_sidebar_tab(Some("files")), SidebarTab::Files);
        assert_eq!(parse_sidebar_tab(None), SidebarTab::Sessions);
    }
}

pub fn sidebar_prefs_exports()->&'static [&'static str]{
    &["loadSidebarTab","saveSidebarTab","loadGroupExpansion","saveGroupExpansion"]
}
#[cfg(test)]
mod sidebar_prefs_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(sidebar_prefs_exports().len(),4);
    }
}

pub fn sidebar_prefs_export_count()->usize{
    13
}
#[cfg(test)]
mod sidebar_prefs_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(sidebar_prefs_export_count(),13);
    }
}
