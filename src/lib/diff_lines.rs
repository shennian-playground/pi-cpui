//! Diff line classification; colors from pi-web globals.css
//! --diff-added-bg rgba(34,197,94,0.12), --diff-removed-bg rgba(248,113,113,0.13).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    Added,
    Removed,
    Context,
    Hunk,
    Header,
}

pub fn classify_diff_line(line: &str) -> DiffLineKind {
    if line.starts_with("@@") {
        DiffLineKind::Hunk
    } else if line.starts_with("+++") || line.starts_with("---") {
        DiffLineKind::Header
    } else if line.starts_with('+') {
        DiffLineKind::Added
    } else if line.starts_with('-') {
        DiffLineKind::Removed
    } else {
        DiffLineKind::Context
    }
}

pub fn diff_stats(patch: &str) -> (usize, usize) {
    let mut added = 0;
    let mut removed = 0;
    for line in patch.lines() {
        match classify_diff_line(line) {
            DiffLineKind::Added => added += 1,
            DiffLineKind::Removed => removed += 1,
            _ => {}
        }
    }
    (added, removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diff_matches_source() {
        let patch = "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n ctx";
        assert_eq!(diff_stats(patch), (1, 1));
        assert_eq!(classify_diff_line("@@ x"), DiffLineKind::Hunk);
    }
}
