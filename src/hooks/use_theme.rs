//! Translated from pi-web hooks/useTheme.ts (storage core).

pub const THEME_STORAGE_KEY: &str = "pi-theme";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_matches_source() {
        assert_eq!(THEME_STORAGE_KEY, "pi-theme");
    }
}

pub const THEME_SERVER_PREFERENCE: &str = "auto";
pub const THEME_SERVER_THEME: &str = "light";
pub const THEME_TRANSITION_MS: u64 = 450;
pub const THEME_TRANSITION_EASING: &str = "cubic-bezier(0.22, 0.61, 0.36, 1)";
pub fn resolve_theme(preference:&str,system_dark:bool)->String{
    if preference=="auto" {
        if system_dark {"dark".into()} else {"light".into()}
    } else {
        preference.to_string()
    }
}
pub fn stored_theme_preference(value:Option<&str>,is_preference:bool)->String{
    if is_preference {
        if let Some(value)=value { return value.to_string(); }
    }
    "auto".into()
}
pub fn theme_sync_needed(preference:&str,current_theme:&str,system_dark:bool)->bool{
    preference=="auto" && resolve_theme(preference,system_dark)!=current_theme
}
pub fn theme_transition_radius(x:f64,y:f64,width:f64,height:f64)->f64{
    let dx=x.max(width-x);
    let dy=y.max(height-y);
    (dx*dx+dy*dy).sqrt()
}
#[cfg(test)]
mod use_theme_extra_tests {
    use super::*;
    #[test]
    fn theme_rules_match_source() {
        assert_eq!(resolve_theme("auto",true),"dark");
        assert_eq!(resolve_theme("pine",false),"pine");
        assert!(theme_sync_needed("auto","light",true));
        assert!(!theme_sync_needed("dark","light",true));
        assert!((theme_transition_radius(0.0,0.0,3.0,4.0)-5.0).abs()<0.001);
    }
}
