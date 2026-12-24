//! Translated from pi-web components/ProjectWorktreePicker.tsx (numeric layout).

pub const PROJECT_MENU_MIN_WIDTH: f32 = 260.0;
pub const WORKTREE_MENU_MIN_WIDTH: f32 = 240.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_picker_matches_source() {
        assert_eq!(PROJECT_MENU_MIN_WIDTH, 260.0);
    }
}

pub fn worktree_display_path(path:&str,home_dir:Option<&str>)->String{
    match home_dir {
        Some(home) if !home.is_empty() && path.starts_with(home)=>format!("~{}", &path[home.len()..]),
        _=>path.to_string(),
    }
}
#[cfg(test)]
mod project_worktree_picker_extra_tests {
    use super::*;
    #[test]
    fn display_rules_match_source() {
        assert_eq!(worktree_display_path("/home/u/repo",Some("/home/u")),"~/repo");
        assert_eq!(worktree_display_path("/opt/repo",Some("/home/u")),"/opt/repo");
    }
}
