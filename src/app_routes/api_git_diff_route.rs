//! Translated from pi-web app/api/git/diff/route.ts (route core).

pub const ROUTE: &str = "app/api/git/diff/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum GitDiffGuard { Ok, CwdNotAbsolute, PathNotAbsolute, AccessDenied }
pub fn git_diff_guard(cwd:&str,file_path:&str,cwd_absolute:bool,path_absolute:bool,allowed:bool,existing_allowed:bool)->GitDiffGuard{
    if cwd.is_empty() || !cwd_absolute { return GitDiffGuard::CwdNotAbsolute; }
    if file_path.is_empty() || !path_absolute { return GitDiffGuard::PathNotAbsolute; }
    if !allowed || !existing_allowed { return GitDiffGuard::AccessDenied; }
    GitDiffGuard::Ok
}
#[cfg(test)]
mod api_git_diff_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(git_diff_guard("", "/x",false,true,true,true),GitDiffGuard::CwdNotAbsolute);
        assert_eq!(git_diff_guard("/repo","rel",true,false,true,true),GitDiffGuard::PathNotAbsolute);
        assert_eq!(git_diff_guard("/repo","/repo/x",true,true,true,false),GitDiffGuard::AccessDenied);
        assert_eq!(git_diff_guard("/repo","/repo/x",true,true,true,true),GitDiffGuard::Ok);
    }
}
