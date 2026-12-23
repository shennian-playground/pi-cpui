//! Translated from pi-web lib/git-status.ts (status core).

pub const GIT_STATUS_MODULE: &str = "git-status";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_status_matches_source() {
        assert_eq!(GIT_STATUS_MODULE, "git-status");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct GitPorcelainEntry {
    pub path: String,
    pub original_path: Option<String>,
    pub index_status: String,
    pub worktree_status: String,
}
pub fn uses_rename_path(index_status:&str,worktree_status:&str)->bool{
    matches!(index_status,"R"|"C") || matches!(worktree_status,"R"|"C")
}
pub fn parse_git_porcelain_v1(output:&str)->Vec<GitPorcelainEntry>{
    let records:Vec<&str>=output.split('\0').collect();
    let mut entries=Vec::new();
    let mut i=0;
    while i<records.len() {
        let record=records[i];
        let chars:Vec<char>=record.chars().collect();
        if record.is_empty() || chars.len()<4 || chars[2]!=' ' { i+=1; continue; }
        let index_status=chars[0].to_string();
        let worktree_status=chars[1].to_string();
        let path:String=chars[3..].iter().collect();
        let mut entry=GitPorcelainEntry{path,original_path:None,index_status:index_status.clone(),worktree_status:worktree_status.clone()};
        if uses_rename_path(&index_status,&worktree_status) {
            i+=1;
            if i<records.len() && !records[i].is_empty() { entry.original_path=Some(records[i].to_string()); }
        }
        entries.push(entry);
        i+=1;
    }
    entries
}
pub const CONFLICT_STATUSES: [&str;7] = ["DD","AU","UD","UA","DU","AA","UU"];
pub fn classify_git_status(index_status:&str,worktree_status:&str)->(&'static str,&'static str){
    let pair=format!("{}{}",index_status,worktree_status);
    if pair=="??" { return ("untracked","U"); }
    if CONFLICT_STATUSES.contains(&pair.as_str()) || pair.contains('U') { return ("conflict","C"); }
    if pair.contains('D') { return ("deleted","D"); }
    if pair.contains('R') || pair.contains('C') { return ("renamed","R"); }
    if pair.contains('A') { return ("added","A"); }
    ("modified","M")
}
#[cfg(test)]
mod git_status_extra_tests {
    use super::*;
    #[test]
    fn porcelain_parse_and_classify_match_source() {
        let entries=parse_git_porcelain_v1(" M a.txt\0R  new.txt\0old.txt\0?? b.txt\0");
        assert_eq!(entries.len(),3);
        assert_eq!(entries[1].original_path,Some("old.txt".to_string()));
        assert_eq!(classify_git_status("?","?"),("untracked","U"));
        assert_eq!(classify_git_status("U","U"),("conflict","C"));
        assert_eq!(classify_git_status(" ","M"),("modified","M"));
    }
}
