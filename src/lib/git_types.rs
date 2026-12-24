//! Translated from pi-web lib/git-types.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitFileStatusKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Conflict,
}

impl GitFileStatusKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Modified => "modified",
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Renamed => "renamed",
            Self::Untracked => "untracked",
            Self::Conflict => "conflict",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitStatusCode {
    M,
    A,
    D,
    R,
    U,
    C,
}

impl GitStatusCode {
    pub fn id(self) -> &'static str {
        match self {
            Self::M => "M",
            Self::A => "A",
            Self::D => "D",
            Self::R => "R",
            Self::U => "U",
            Self::C => "C",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitFileStatus {
    pub file_path: String,
    pub status: GitFileStatusKind,
    pub code: GitStatusCode,
    pub index_status: String,
    pub worktree_status: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct GitStatusResponse {
    pub is_git_repository: bool,
    pub repository_root: Option<String>,
    pub files: Vec<GitFileStatus>,
    pub additions: u64,
    pub deletions: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct GitFileDiffResponse {
    pub supported: bool,
    pub status: Option<GitFileStatusKind>,
    pub patch: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_the_source_unions() {
        assert_eq!(GitFileStatusKind::Untracked.id(), "untracked");
        assert_eq!(GitFileStatusKind::Conflict.id(), "conflict");
        assert_eq!(GitStatusCode::M.id(), "M");
        assert_eq!(GitStatusCode::C.id(), "C");
    }

    #[test]
    fn responses_default_to_unsupported_and_empty() {
        assert!(!GitFileDiffResponse::default().supported);
        let status = GitStatusResponse::default();
        assert!(!status.is_git_repository);
        assert_eq!(status.repository_root, None);
        assert!(status.files.is_empty());
    }
}
