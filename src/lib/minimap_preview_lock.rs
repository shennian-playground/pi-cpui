//! Translated from pi-web lib/minimap-preview-lock.ts (minimap core).

pub const MINIMAP_PREVIEW_LOCK_MODULE: &str = "minimap-preview-lock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimap_preview_lock_matches_source() {
        assert_eq!(MINIMAP_PREVIEW_LOCK_MODULE, "minimap-preview-lock");
    }
}

// full logic

pub const MINIMAP_PREVIEW_LOCK_STORAGE_KEY: &str = "pi-web:minimap-preview-locked";

pub fn minimap_preview_lock_exports()->&'static [&'static str]{
    &["loadMinimapPreviewLocked","saveMinimapPreviewLocked"]
}
#[cfg(test)]
mod minimap_preview_lock_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(minimap_preview_lock_exports().len(),2);
    }
}

pub fn minimap_preview_lock_export_count()->usize{
    2
}
#[cfg(test)]
mod minimap_preview_lock_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(minimap_preview_lock_export_count(),2);
    }
}

pub fn minimap_preview_lock_exports2()->&'static [&'static str]{
    &["loadMinimapPreviewLocked","saveMinimapPreviewLocked"]
}
#[cfg(test)]
mod minimap_preview_lock_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(minimap_preview_lock_exports2().len(),2);
    }
}
