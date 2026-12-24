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

pub fn is_windows_drive_root(directory:&str)->bool{
    let bytes=directory.as_bytes();
    bytes.len()>=2 && bytes[0].is_ascii_alphabetic() && bytes[1]==b':' && (bytes.len()==2 || (bytes.len()==3 && (bytes[2]==b'\\' || bytes[2]==b'/')))
}
#[cfg(test)]
mod directory_picker_extra_tests {
    use super::*;
    #[test]
    fn drive_rules_match_source() {
        assert!(is_windows_drive_root("C:"));
        assert!(is_windows_drive_root("c:\\"));
        assert!(!is_windows_drive_root("C:\\Users"));
    }
}
