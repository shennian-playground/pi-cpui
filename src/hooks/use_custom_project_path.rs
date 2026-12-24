//! Translated from pi-web hooks/useCustomProjectPath.ts (storage core).

pub const LAST_CUSTOM_CWD_STORAGE_KEY: &str = "pi-web:last-custom-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_path_matches_source() {
        assert!(LAST_CUSTOM_CWD_STORAGE_KEY.contains("custom"));
    }
}

pub fn custom_path_commit_path(candidate:Option<&str>,value:&str,validating:bool)->Option<String>{
    let path=candidate.unwrap_or(value).trim();
    if path.is_empty() || validating { None } else { Some(path.to_string()) }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum CustomPathResponse { Ok, Error }
pub fn custom_path_response(ok:bool,error:Option<&str>,cwd:Option<&str>,project_root:Option<&str>,project_key:Option<&str>)->CustomPathResponse{
    if !ok || error.is_some() || cwd.is_none() || project_root.is_none() || project_key.is_none() {
        CustomPathResponse::Error
    } else {
        CustomPathResponse::Ok
    }
}
#[cfg(test)]
mod use_custom_project_path_extra_tests {
    use super::*;
    #[test]
    fn commit_rules_match_source() {
        assert_eq!(custom_path_commit_path(Some(" /repo "), "", false),Some("/repo".into()));
        assert_eq!(custom_path_commit_path(None,"  ",false),None);
        assert_eq!(custom_path_commit_path(None,"/repo",true),None);
        assert_eq!(custom_path_response(true,None,Some("/repo"),Some("/repo"),Some("key")),CustomPathResponse::Ok);
        assert_eq!(custom_path_response(true,None,Some("/repo"),None,Some("key")),CustomPathResponse::Error);
    }
}
