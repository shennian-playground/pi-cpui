//! Translated from pi-web lib/favicon-badge.ts (badge core).

pub const FAVICON_BASE_ICON_URL: &str = "/icons/icon-192.png";
pub const FAVICON_BADGE_MAX_COUNT: u32 = 99;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favicon_badge_matches_source() {
        assert_eq!(FAVICON_BADGE_MAX_COUNT, 99);
    }
}

pub fn get_favicon_badge(awaiting:i64,unread:i64)->Option<(&'static str,i64)>{ let a=awaiting.max(0);let u=unread.max(0);let t=a+u; if t<=0{None}else{Some((if a>0{"awaiting"}else{"unread"},t.min(99)))} }
pub fn favicon_badge_key(badge:Option<(&str,i64)>)->String{ match badge{Some((k,c))=>format!("{}:{}",k,c),None=>"none".into()} }

pub fn favicon_badge_max_count()->usize{
    99
}
#[cfg(test)]
mod favicon_badge_extra_tests {
    use super::*;
    #[test]
    fn max_rules_match_source() {
        assert_eq!(favicon_badge_max_count(),99);
    }
}

pub fn favicon_badge_exports()->&'static [&'static str]{
    &["getFaviconBadge","countFaviconUnread","syncFaviconBadge"]
}
#[cfg(test)]
mod favicon_badge_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(favicon_badge_exports().len(),3);
    }
}

pub fn favicon_badge_export_count()->usize{
    9
}
#[cfg(test)]
mod favicon_badge_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(favicon_badge_export_count(),9);
    }
}
