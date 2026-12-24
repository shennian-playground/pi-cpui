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

pub const TURN_FILES_GAP: f32 = 6.0;
pub const TURN_FILES_MARGIN_TOP: f32 = 6.0;
pub const TURN_FILES_BUTTON_GAP: f32 = 4.0;
pub const TURN_FILES_ICON_SIZE: f32 = 12.0;
pub const TURN_FILES_LABEL_KEY: &str = "chat.filesWritten";
pub const TURN_FILES_OPEN_KEY: &str = "chat.openWrittenFile";
pub fn turn_written_files_visible(file_count:usize)->bool{ file_count>0 }
pub fn turn_written_file_name(file_path:&str)->&str{
    file_path.rsplit('/').next().unwrap_or(file_path)
}
#[cfg(test)]
mod turn_written_files_extra_tests {
    use super::*;
    #[test]
    fn empty_list_renders_nothing() {
        assert!(!turn_written_files_visible(0));
        assert!(turn_written_files_visible(2));
        assert_eq!(turn_written_file_name("/a/b/c.rs"),"c.rs");
    }
}
