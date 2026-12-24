//! Translated from pi-web app/api/subagents/settings/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/settings/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SubagentsSettingsGuard { Ok, Missing, EnabledNotBoolean, MaxConcurrentInvalid }
pub fn subagents_settings_guard(enabled_present:bool,enabled_is_boolean:bool,max_present:bool,max_value:Option<f64>)->SubagentsSettingsGuard{
    if !enabled_present && !max_present { return SubagentsSettingsGuard::Missing; }
    if enabled_present && !enabled_is_boolean { return SubagentsSettingsGuard::EnabledNotBoolean; }
    if max_present {
        match max_value {
            Some(value) if value.fract()==0.0 && value>=1.0 && value<=32.0=>{}
            _=>return SubagentsSettingsGuard::MaxConcurrentInvalid,
        }
    }
    SubagentsSettingsGuard::Ok
}
#[cfg(test)]
mod api_subagents_settings_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(subagents_settings_guard(false,false,false,None),SubagentsSettingsGuard::Missing);
        assert_eq!(subagents_settings_guard(true,false,false,None),SubagentsSettingsGuard::EnabledNotBoolean);
        assert_eq!(subagents_settings_guard(false,false,true,Some(33.0)),SubagentsSettingsGuard::MaxConcurrentInvalid);
        assert_eq!(subagents_settings_guard(true,true,true,Some(32.0)),SubagentsSettingsGuard::Ok);
    }
}
