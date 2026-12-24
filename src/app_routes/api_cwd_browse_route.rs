//! Translated from pi-web app/api/cwd/browse/route.ts (route core).

pub const ROUTE: &str = "app/api/cwd/browse/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn cwd_browse_create_guard(allowed:bool,json_content_type:bool,parent_path:&str,name:&str)->&'static str{
    if !allowed { return "request-denied"; }
    if !json_content_type { return "content-type"; }
    if parent_path.trim().is_empty() { return "parent-required"; }
    if name.trim().is_empty() { return "name-required"; }
    "ok"
}
pub fn cwd_browse_error_status(code:&str)->u16{
    match code {
        "EEXIST"=>409,
        "ENOENT"=>404,
        "EACCES"|"EPERM"=>403,
        "EINVAL"|"ENAMETOOLONG"=>400,
        _=>500,
    }
}
#[cfg(test)]
mod api_cwd_browse_extra_tests {
    use super::*;
    #[test]
    fn browse_rules_match_source() {
        assert_eq!(cwd_browse_create_guard(true,true,"/tmp"," "),"name-required");
        assert_eq!(cwd_browse_error_status("EEXIST"),409);
        assert_eq!(cwd_browse_error_status("EACCES"),403);
    }
}
