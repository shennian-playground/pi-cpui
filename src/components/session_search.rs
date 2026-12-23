//! Translated from pi-web components/SessionSearch.tsx (numeric layout).

pub const SESSION_SEARCH_TITLE_GAP: f32 = 6.0;
pub const SESSION_SEARCH_META_MARGIN_TOP: f32 = 4.0;
pub const SESSION_SEARCH_META_GAP: f32 = 8.0;
pub const SESSION_SEARCH_META_FONT_SIZE: f32 = 10.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_matches_source() {
        assert_eq!(SESSION_SEARCH_META_FONT_SIZE, 10.0);
    }
}
