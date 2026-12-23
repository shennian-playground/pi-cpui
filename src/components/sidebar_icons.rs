//! Translated from pi-web components/SidebarIcons.tsx (numeric layout).

pub const SIDEBAR_ICON_SIZE: f32 = 13.0;
pub const SIDEBAR_ICON_STROKE: f32 = 2.0;
pub const MENTION_ICON_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_icons_matches_source() {
        assert_eq!(SIDEBAR_ICON_SIZE, 13.0);
    }
}
