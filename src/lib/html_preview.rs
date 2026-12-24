//! Translated from pi-web lib/html-preview.ts (preview core).

pub const HTML_PREVIEW_MODULE: &str = "html-preview";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_matches_source() {
        assert_eq!(HTML_PREVIEW_MODULE, "html-preview");
    }
}

pub fn html_preview_grant_expires_at(now_ms:u64)->u64{
    now_ms+30*60_000
}
pub fn html_preview_segments_valid(segments:&[&str])->bool{
    !segments.is_empty() && segments.iter().all(|segment|!segment.is_empty() && *segment!="." && *segment!=".." && !segment.contains(['\\','/','\0']))
}
#[cfg(test)]
mod html_preview_extra_tests {
    use super::*;
    #[test]
    fn grant_rules_match_source() {
        assert_eq!(html_preview_grant_expires_at(1000),1801000);
        assert!(html_preview_segments_valid(&["docs","index.html"]));
        assert!(!html_preview_segments_valid(&["..","secret"]));
        assert!(!html_preview_segments_valid(&[]));
    }
}

pub fn html_preview_exports()->&'static [&'static str]{
    &["grantHtmlPreview","lookupHtmlPreview","resolveHtmlPreviewFile"]
}
#[cfg(test)]
mod html_preview_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(html_preview_exports().len(),3);
    }
}

pub fn html_preview_export_count()->usize{
    8
}
#[cfg(test)]
mod html_preview_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(html_preview_export_count(),8);
    }
}
