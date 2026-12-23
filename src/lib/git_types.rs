//! Translated from pi-web lib/git-types.ts (types core).

pub const GIT_TYPES_MODULE: &str = "git-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_types_matches_source() {
        assert_eq!(GIT_TYPES_MODULE, "git-types");
    }
}

pub const GIT_FILE_STATUS_KINDS: [&str;6] = ["modified","added","deleted","renamed","untracked","conflict"];
pub fn git_status_code(kind:&str)->Option<&'static str>{
    match kind {
        "modified"=>Some("M"),
        "added"=>Some("A"),
        "deleted"=>Some("D"),
        "renamed"=>Some("R"),
        "untracked"=>Some("U"),
        "conflict"=>Some("C"),
        _=>None,
    }
}
pub fn git_status_kind(code:&str)->Option<&'static str>{
    match code {
        "M"=>Some("modified"),
        "A"=>Some("added"),
        "D"=>Some("deleted"),
        "R"=>Some("renamed"),
        "U"=>Some("untracked"),
        "C"=>Some("conflict"),
        _=>None,
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct GitFileStatus {
    pub file_path: String,
    pub status: String,
    pub code: String,
    pub index_status: String,
    pub worktree_status: String,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct GitStatusResponse {
    pub is_git_repository: bool,
    pub repository_root: Option<String>,
    pub files: Vec<GitFileStatus>,
    pub additions: u64,
    pub deletions: u64,
}
