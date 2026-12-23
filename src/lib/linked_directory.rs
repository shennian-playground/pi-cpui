//! Translated from pi-web lib/linked-directory.ts (linked core).

pub const LINKED_DIRECTORY_MODULE: &str = "linked-directory";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linked_directory_matches_source() {
        assert_eq!(LINKED_DIRECTORY_MODULE, "linked-directory");
    }
}

pub fn is_path_within_roots(target:&str,roots:&[String])->bool{
    roots.iter().any(|root|{
        let root=root.trim_end_matches('/');
        target==root || target.starts_with(&format!("{}/",root))
    })
}
pub fn get_outside_link_target(link_path:&std::path::Path,real_roots:&[String])->Option<String>{
    let target=std::fs::canonicalize(link_path).ok()?;
    let target=target.to_string_lossy().into_owned();
    if is_path_within_roots(&target,real_roots) { None } else { Some(target) }
}
pub fn encloses_project_or_home(target:&str,real_roots:&[String],home:Option<&str>)->bool{
    let target_root=vec![target.to_string()];
    real_roots.iter().any(|candidate|is_path_within_roots(candidate,&target_root))
        || home.map(|home|is_path_within_roots(home,&target_root)).unwrap_or(false)
}
pub fn outside_link_candidate(entry_is_dir:bool,dirent_is_directory:bool)->bool{
    entry_is_dir && !dirent_is_directory
}
pub fn linked_directory_approval_error(link_within_roots:bool,parent_existing_within_roots:bool,link_exists:bool,is_symlink:bool,target_exists:bool,target_is_directory:bool,target_matches_expected:bool)->Option<(u16,&'static str)>{
    if !link_within_roots || !parent_existing_within_roots { return Some((403,"Access denied")); }
    if !link_exists { return Some((404,"Not found")); }
    if !is_symlink { return Some((400,"Not a linked directory")); }
    if !target_exists { return Some((404,"Link target not found")); }
    if !target_is_directory { return Some((400,"Not a linked directory")); }
    if !target_matches_expected { return Some((409,"Link target changed; refresh the file list")); }
    None
}
#[cfg(test)]
mod linked_directory_extra_tests {
    use super::*;
    #[test]
    fn approval_errors_match_source_order() {
        assert_eq!(linked_directory_approval_error(false,true,true,true,true,true,true),Some((403,"Access denied")));
        assert_eq!(linked_directory_approval_error(true,true,true,false,true,true,true),Some((400,"Not a linked directory")));
        assert_eq!(linked_directory_approval_error(true,true,true,true,true,true,false),Some((409,"Link target changed; refresh the file list")));
        assert_eq!(linked_directory_approval_error(true,true,true,true,true,true,true),None);
    }
}
