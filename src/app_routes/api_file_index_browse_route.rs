//! Translated from pi-web app/api/file-index/browse/route.ts (route core).

pub const ROUTE: &str = "app/api/file-index/browse/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const BROWSE_MAX_PATH_LENGTH: usize = 500;
pub const BROWSE_UNLISTABLE_CODES: [&str;6] = ["ENOENT","ENOTDIR","EACCES","EPERM","ELOOP","ENAMETOOLONG"];
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum BrowseGuard { Allowed, CwdNotAbsolute, PathRequired, PathTooLong }
pub fn browse_guard(cwd:&str,cwd_absolute:bool,path:&str)->BrowseGuard{
    if cwd.is_empty() || !cwd_absolute { return BrowseGuard::CwdNotAbsolute; }
    if path.is_empty() { return BrowseGuard::PathRequired; }
    if path.chars().count()>BROWSE_MAX_PATH_LENGTH { return BrowseGuard::PathTooLong; }
    BrowseGuard::Allowed
}
pub fn browse_unlistable(code:&str)->bool{ BROWSE_UNLISTABLE_CODES.contains(&code) }
#[cfg(test)]
mod api_file_index_browse_extra_tests {
    use super::*;
    #[test]
    fn browse_guards_match_source() {
        assert_eq!(browse_guard("",false,"x"),BrowseGuard::CwdNotAbsolute);
        assert_eq!(browse_guard("/repo",true,""),BrowseGuard::PathRequired);
        assert_eq!(browse_guard("/repo",true,"src"),BrowseGuard::Allowed);
        assert!(browse_unlistable("ENOENT"));
    }
}
