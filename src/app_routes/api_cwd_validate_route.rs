//! Translated from pi-web app/api/cwd/validate/route.ts (route core).

pub const ROUTE: &str = "app/api/cwd/validate/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum CwdValidateGuard { Ok, PathRequired, Missing, StatError, NotDirectory }
pub fn cwd_validate_guard(cwd:&str,stat_code:Option<&str>,is_directory:bool)->CwdValidateGuard{
    if cwd.trim().is_empty() { return CwdValidateGuard::PathRequired; }
    match stat_code {
        Some("ENOENT")|Some("ENOTDIR")=>return CwdValidateGuard::Missing,
        Some(_)=>return CwdValidateGuard::StatError,
        None=>{}
    }
    if !is_directory { return CwdValidateGuard::NotDirectory; }
    CwdValidateGuard::Ok
}
#[cfg(test)]
mod api_cwd_validate_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(cwd_validate_guard(" ",None,true),CwdValidateGuard::PathRequired);
        assert_eq!(cwd_validate_guard("/x",Some("ENOENT"),true),CwdValidateGuard::Missing);
        assert_eq!(cwd_validate_guard("/x",None,false),CwdValidateGuard::NotDirectory);
        assert_eq!(cwd_validate_guard("/x",None,true),CwdValidateGuard::Ok);
    }
}
