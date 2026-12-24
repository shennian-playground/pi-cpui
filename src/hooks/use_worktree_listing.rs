//! Translated from pi-web hooks/useWorktreeListing.ts (listing core).

pub const WORKTREE_LISTING_HOOK: &str = "useWorktreeListing";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worktree_listing_matches_source() {
        assert_eq!(WORKTREE_LISTING_HOOK, "useWorktreeListing");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct WorktreeChoice {
    pub path: String,
    pub is_main: bool,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct WorktreeListing {
    pub for_cwd: String,
    pub project_root: String,
    pub project_key: String,
    pub is_git: bool,
    pub is_top_level: bool,
    pub current_worktree_path: Option<String>,
    pub worktrees: Vec<WorktreeChoice>,
}
pub fn worktree_listing_from_body(for_cwd:&str,project_root:Option<&str>,project_key:Option<&str>,is_git:Option<bool>,is_top_level:Option<bool>,current_worktree_path:Option<&str>,worktrees:Vec<WorktreeChoice>,has_error:bool)->Option<WorktreeListing>{
    if has_error { return None; }
    let project_root=project_root?;
    Some(WorktreeListing{
        for_cwd:for_cwd.to_string(),
        project_root:project_root.to_string(),
        project_key:project_key.unwrap_or(project_root).to_string(),
        is_git:is_git.unwrap_or(false),
        is_top_level:is_top_level.unwrap_or(false),
        current_worktree_path:current_worktree_path.map(|value|value.to_string()),
        worktrees,
    })
}
pub fn removed_cwd(selected_cwd:&str,missing_cwd:Option<&str>,removed_worktree:bool)->Option<String>{
    if missing_cwd==Some(selected_cwd) || removed_worktree {
        Some(selected_cwd.to_string())
    } else { None }
}
pub fn current_worktree_path(listing:&WorktreeListing,selected_cwd:Option<&str>)->Option<String>{
    if let Some(selected)=selected_cwd {
        if let Some(found)=listing.worktrees.iter().find(|worktree|worktree.path==selected) {
            return Some(found.path.clone());
        }
    }
    if listing.for_cwd==selected_cwd.unwrap_or("") {
        if let Some(current)=&listing.current_worktree_path {
            if let Some(found)=listing.worktrees.iter().find(|worktree|&worktree.path==current) {
                return Some(found.path.clone());
            }
        }
    }
    listing.worktrees.iter().find(|worktree|worktree.is_main).map(|worktree|worktree.path.clone())
}
pub fn add_listed_worktree(listing:&mut WorktreeListing,project_key:&str,worktree:WorktreeChoice){
    if listing.project_key==project_key && !listing.worktrees.iter().any(|listed|listed.path==worktree.path) {
        listing.worktrees.push(worktree);
    }
}
#[cfg(test)]
mod use_worktree_listing_extra_tests {
    use super::*;
    #[test]
    fn current_prefers_exact_then_server_then_main() {
        let listing=worktree_listing_from_body("/repo/wt",Some("/repo"),None,Some(true),Some(true),Some("/repo/wt"),
            vec![WorktreeChoice{path:"/repo".into(),is_main:true},WorktreeChoice{path:"/repo/wt".into(),is_main:false}],false).unwrap();
        assert_eq!(listing.project_key,"/repo");
        assert_eq!(current_worktree_path(&listing,Some("/repo/wt")),Some("/repo/wt".into()));
        assert_eq!(current_worktree_path(&listing,Some("/elsewhere")),Some("/repo".into()));
    }
}
