//! Translated from pi-web hooks/useFilesPlacement.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilesPlacement {
    Below,
    Tab,
}

pub const FILES_PLACEMENT_STORAGE_KEY: &str = "pi-web:sidebar-files-placement";
pub const FILES_PLACEMENT_DEFAULT: FilesPlacement = FilesPlacement::Below;

pub fn parse_files_placement(raw: Option<&str>) -> FilesPlacement {
    if raw == Some("tab") { FilesPlacement::Tab } else { FILES_PLACEMENT_DEFAULT }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_matches_source() {
        assert_eq!(parse_files_placement(Some("tab")), FilesPlacement::Tab);
        assert_eq!(parse_files_placement(None), FilesPlacement::Below);
    }
}
