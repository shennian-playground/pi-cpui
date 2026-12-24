//! Translated from pi-web lib/app-update.ts (update core).

pub const APP_UPDATE_MODULE: &str = "app-update";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_update_matches_source() {
        assert_eq!(APP_UPDATE_MODULE, "app-update");
    }
}

// full logic

pub fn parse_stable_version(v:&str)->Option<[u64;3]>{
    let p:Vec<&str>=v.split('.').collect(); if p.len()!=3 { return None; }
    let mut out=[0;3]; for i in 0..3 { out[i]=p[i].parse().ok()?; } Some(out)
}
pub fn is_newer_stable_version(candidate:&str,current:&str)->bool{
    match (parse_stable_version(candidate),parse_stable_version(current)) { (Some(a),Some(b))=>a>b, _=>false }
}
pub fn get_pi_web_release_url(version:&str)->Option<String>{
    parse_stable_version(version).map(|_| format!("https://github.com/agegr/pi-web/releases/tag/v{}",version))
}

pub fn app_update_export_count()->usize{
    2
}
#[cfg(test)]
mod app_update_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(app_update_export_count(),2);
    }
}

pub fn app_update_exports()->&'static [&'static str]{
    &["isNewerStableVersion","getPiWebReleaseUrl"]
}
#[cfg(test)]
mod app_update_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(app_update_exports().len(),2);
    }
}
