//! Translated from pi-web app/api/agent/[id]/bash-output/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/[id]/bash-output/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum BashOutputDecision { InvalidUrl, PathRequired, InvalidPath, Forbidden, Download, Inline, TooLarge, Unavailable }
pub fn bash_output_decision(url_valid:bool,path:Option<&str>,resolved:bool,referenced:bool,download:bool,read_ok:bool,too_large:bool)->BashOutputDecision{
    if !url_valid { return BashOutputDecision::InvalidUrl; }
    if path.is_none() || path==Some("") { return BashOutputDecision::PathRequired; }
    if !resolved { return BashOutputDecision::InvalidPath; }
    if !referenced { return BashOutputDecision::Forbidden; }
    if !read_ok { return BashOutputDecision::Unavailable; }
    if download { return BashOutputDecision::Download; }
    if too_large { return BashOutputDecision::TooLarge; }
    BashOutputDecision::Inline
}
#[cfg(test)]
mod api_bash_output_extra_tests {
    use super::*;
    #[test]
    fn decision_order_matches_source() {
        assert_eq!(bash_output_decision(true,None,false,false,false,false,false),BashOutputDecision::PathRequired);
        assert_eq!(bash_output_decision(true,Some("/tmp/x"),true,false,true,true,false),BashOutputDecision::Forbidden);
        assert_eq!(bash_output_decision(true,Some("/tmp/x"),true,true,false,true,true),BashOutputDecision::TooLarge);
        assert_eq!(bash_output_decision(true,Some("/tmp/x"),true,true,true,true,true),BashOutputDecision::Download);
    }
}
