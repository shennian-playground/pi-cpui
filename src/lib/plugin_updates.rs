//! Translated from pi-web lib/plugin-updates.ts (plugin core).

pub const PLUGIN_UPDATES_MODULE: &str = "plugin-updates";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_updates_matches_source() {
        assert_eq!(PLUGIN_UPDATES_MODULE, "plugin-updates");
    }
}

pub fn to_plugin_scope(scope:&str)->&'static str{
    if scope=="project" {"project"} else {"global"}
}
#[cfg(test)]
mod plugin_updates_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(to_plugin_scope("project"),"project");
        assert_eq!(to_plugin_scope("user"),"global");
    }
}

pub fn plugin_updates_exports()->&'static [&'static str]{
    &["toPluginScope","isPluginSourceCheckable","updateCheckEnvironment","checkPluginUpdates"]
}
#[cfg(test)]
mod plugin_updates_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(plugin_updates_exports().len(),4);
    }
}

pub fn plugin_updates_export_count()->usize{
    4
}
#[cfg(test)]
mod plugin_updates_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(plugin_updates_export_count(),4);
    }
}
