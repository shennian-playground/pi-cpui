//! Translated from pi-web components/BranchNavigator.tsx (numeric layout).

pub const BRANCH_ROW_HEIGHT: f32 = 24.0;
pub const BRANCH_GUTTER_WIDTH: f32 = 16.0;
pub const BRANCH_DOT_SIZE: f32 = 7.0;
pub const BRANCH_FONT_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branch_nav_matches_source() {
        assert_eq!(BRANCH_ROW_HEIGHT, 24.0);
    }
}
