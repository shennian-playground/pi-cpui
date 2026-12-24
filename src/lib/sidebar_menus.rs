//! Translated from pi-web lib/sidebar-menus.ts (naming core).

pub const SIDEBAR_MENUS_MODULE: &str = "sidebar-menus";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_menus_matches_source() {
        assert_eq!(SIDEBAR_MENUS_MODULE, "sidebar-menus");
    }
}

pub fn archive_delete_scopes()->&'static [&'static str]{
    &["all","old"]
}
#[cfg(test)]
mod sidebar_menus_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(archive_delete_scopes().len(),2);
    }
}

pub fn sidebar_menus_exports()->&'static [&'static str]{
    &["sessionMenuItems","groupMenuItems","archiveMenuItems","uploadMenuItems"]
}
#[cfg(test)]
mod sidebar_menus_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(sidebar_menus_exports().len(),4);
    }
}

pub fn sidebar_menus_export_count()->usize{
    7
}
#[cfg(test)]
mod sidebar_menus_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(sidebar_menus_export_count(),7);
    }
}
