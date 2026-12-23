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
