//! Translated from pi-web components/DirectoryPicker.tsx (numeric layout).

pub const DIRECTORY_PICKER_WIDTH: f32 = 520.0;
pub const DIRECTORY_PICKER_HEIGHT: f32 = 620.0;
pub const DIRECTORY_PICKER_RADIUS: f32 = 10.0;
pub const DIRECTORY_PICKER_TITLE_SIZE: f32 = 15.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_picker_matches_source() {
        assert_eq!(DIRECTORY_PICKER_WIDTH, 520.0);
    }
}
