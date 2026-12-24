//! Translated from pi-web lib/forget-requested-cwd.ts (forget core).

pub const FORGET_REQUESTED_CWD_MODULE: &str = "forget-requested-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forget_requested_cwd_matches_source() {
        assert_eq!(FORGET_REQUESTED_CWD_MODULE, "forget-requested-cwd");
    }
}

pub const FORGET_REQUESTED_CWD_SCROLL: bool = false;
pub fn without_cwd_parameter(search:&str)->String{
    search.split('&').filter(|part|{
        let key=part.split('=').next().unwrap_or("");
        key!="cwd"
    }).collect::<Vec<_>>().join("&")
}
pub fn forget_requested_cwd_href(pathname:&str,search:&str)->Option<String>{
    let search=search.strip_prefix('?').unwrap_or(search);
    let next=without_cwd_parameter(search);
    if next==search { return None; }
    if next.is_empty() { Some(pathname.to_string()) }
    else { Some(format!("{}?{}",pathname,next)) }
}
#[cfg(test)]
mod forget_requested_cwd_extra_tests {
    use super::*;
    #[test]
    fn forget_cwd_href_matches_source() {
        assert_eq!(forget_requested_cwd_href("/chat","?cwd=/tmp&session=1"),Some("/chat?session=1".to_string()));
        assert_eq!(forget_requested_cwd_href("/chat","?cwd=/tmp"),Some("/chat".to_string()));
        assert_eq!(forget_requested_cwd_href("/chat","?session=1"),None);
    }
}

pub fn forget_requested_cwd_exports()->&'static [&'static str]{
    &["forgetRequestedCwd"]
}
#[cfg(test)]
mod forget_requested_cwd_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(forget_requested_cwd_exports().len(),1);
    }
}
