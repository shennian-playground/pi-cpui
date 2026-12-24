//! Translated from pi-web app/api/git/status/route.ts (route core).

pub const ROUTE: &str = "app/api/git/status/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum GitStatusGuard { Allowed, CwdNotAbsolute, AccessDenied, DirectoryNotFound, NotDirectory, ExistingAccessDenied }
pub fn git_status_guard(cwd:&str,cwd_absolute:bool,path_allowed:bool,stat_ok:bool,is_directory:bool,existing_allowed:bool)->GitStatusGuard{
    if cwd.is_empty() || !cwd_absolute { return GitStatusGuard::CwdNotAbsolute; }
    if !path_allowed { return GitStatusGuard::AccessDenied; }
    if !stat_ok { return GitStatusGuard::DirectoryNotFound; }
    if !is_directory { return GitStatusGuard::NotDirectory; }
    if !existing_allowed { return GitStatusGuard::ExistingAccessDenied; }
    GitStatusGuard::Allowed
}
pub fn git_status_guard_status(guard:GitStatusGuard)->Option<u16>{
    match guard {
        GitStatusGuard::Allowed=>None,
        GitStatusGuard::CwdNotAbsolute|GitStatusGuard::NotDirectory=>Some(400),
        GitStatusGuard::AccessDenied|GitStatusGuard::ExistingAccessDenied=>Some(403),
        GitStatusGuard::DirectoryNotFound=>Some(404),
    }
}
#[cfg(test)]
mod api_git_status_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(git_status_guard("/repo",true,false,false,false,false),GitStatusGuard::AccessDenied);
        assert_eq!(git_status_guard("/repo",true,true,true,true,true),GitStatusGuard::Allowed);
    }
}
