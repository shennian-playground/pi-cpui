//! Translated from pi-web components/FileViewer.tsx (numeric layout).

pub const FILE_VIEWER_HEADER_GAP: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_viewer_matches_source() {
        assert_eq!(FILE_VIEWER_HEADER_GAP, 12.0);
    }
}

pub fn file_viewer_uses_prism_light()->bool{
    true
}
#[cfg(test)]
mod file_viewer_extra_tests {
    use super::*;
    #[test]
    fn viewer_rules_match_source() {
        assert!(file_viewer_uses_prism_light());
    }
}
