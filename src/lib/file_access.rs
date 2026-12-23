//! Translated from pi-web lib/file-access.ts (access core).

pub const FILE_ACCESS_MODULE: &str = "file-access";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_access_matches_source() {
        assert_eq!(FILE_ACCESS_MODULE, "file-access");
    }
}

pub const ALLOWED_ROOTS_TTL_MS: i64 = 5_000;
pub fn normalize_slashes(path:&str)->String{ path.replace('\\',"/") }
pub fn collect_allowed_file_roots(sessions:&[(Option<&str>,Option<&str>)],additional_roots:&[&str])->Vec<String>{
    let mut roots:Vec<String>=Vec::new();
    let mut add=|root:String,roots:&mut Vec<String>|{
        if !roots.contains(&root) { roots.push(root); }
    };
    for (cwd,project_root) in sessions {
        if let Some(cwd)=cwd { if !cwd.is_empty() { add(normalize_slashes(cwd),&mut roots); } }
        if let Some(project_root)=project_root { if !project_root.is_empty() { add(normalize_slashes(project_root),&mut roots); } }
    }
    for root in additional_roots { add(root.to_string(),&mut roots); }
    roots
}
pub fn allowed_roots_cache_fresh(expires_at:i64,now:i64)->bool{ expires_at>now }
pub fn is_path_within_roots(target:&str,allowed_roots:&[String])->bool{
    let target=normalize_slashes(target);
    allowed_roots.iter().any(|root|{
        let root=normalize_slashes(root);
        let root=root.trim_end_matches('/');
        target==root || target.starts_with(&format!("{}/",root))
    })
}
pub fn cwd_access_refusal(has_cwd:bool,is_allowed:bool)->Option<(u16,&'static str)>{
    if !has_cwd { return Some((400,"cwd required")); }
    if !is_allowed { return Some((403,"Access denied")); }
    None
}
#[cfg(test)]
mod file_access_extra_tests {
    use super::*;
    #[test]
    fn allowed_roots_and_refusal_match_source() {
        let roots=collect_allowed_file_roots(&[(Some("/a"),Some("/repo")),(None,None)],&["/extra"]);
        assert_eq!(roots,vec!["/a","/repo","/extra"]);
        assert!(is_path_within_roots("/a/b",&roots));
        assert!(!is_path_within_roots("/ab",&roots));
        assert_eq!(cwd_access_refusal(false,false),Some((400,"cwd required")));
        assert_eq!(cwd_access_refusal(true,false),Some((403,"Access denied")));
    }
}
