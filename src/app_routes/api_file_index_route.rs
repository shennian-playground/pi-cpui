//! Translated from pi-web app/api/file-index/route.ts (route core).

pub const ROUTE: &str = "app/api/file-index/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn file_index_guard(cwd_absolute:bool,path_allowed:bool,exists:bool,is_directory:bool,existing_allowed:bool)->&'static str{
    if !cwd_absolute {return "cwd-absolute";}
    if !path_allowed {return "access-denied";}
    if !exists {return "not-found";}
    if !is_directory {return "not-directory";}
    if !existing_allowed {return "access-denied";}
    "ok"
}
#[cfg(test)]
mod api_file_index_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(file_index_guard(false,true,true,true,true),"cwd-absolute");
        assert_eq!(file_index_guard(true,true,false,true,true),"not-found");
        assert_eq!(file_index_guard(true,true,true,true,true),"ok");
    }
}
