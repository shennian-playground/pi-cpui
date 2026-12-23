//! Translated from pi-web components/TurnWrittenFiles.tsx (numeric layout).

pub const TURN_FILES_PADDING_Y: f32 = 2.0;
pub const TURN_FILES_PADDING_X: f32 = 8.0;
pub const TURN_FILES_FONT_SIZE: f32 = 12.0;
pub const TURN_FILES_RADIUS: f32 = 6.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_files_matches_source() {
        assert_eq!(TURN_FILES_FONT_SIZE, 12.0);
    }
}
