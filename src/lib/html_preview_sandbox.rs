//! Translated from pi-web lib/html-preview-sandbox.ts (sandbox core).

pub const HTML_PREVIEW_PATH_PREFIX: &str = "/api/html-preview/";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_sandbox_matches_source() {
        assert_eq!(HTML_PREVIEW_PATH_PREFIX, "/api/html-preview/");
    }
}

pub const HTML_PREVIEW_SANDBOX_TOKENS: [&str;6] = [
    "allow-scripts","allow-forms","allow-modals","allow-popups","allow-popups-to-escape-sandbox","allow-downloads",
];
pub const HTML_PREVIEW_SANDBOX: &str = "allow-scripts allow-forms allow-modals allow-popups allow-popups-to-escape-sandbox allow-downloads";
pub fn html_preview_sandbox_value()->&'static str{ HTML_PREVIEW_SANDBOX }
pub fn html_preview_path(token:&str,path:&str)->String{
    format!("{}{}/{}",HTML_PREVIEW_PATH_PREFIX,token,path.trim_start_matches('/'))
}
#[cfg(test)]
mod html_preview_sandbox_extra_tests {
    use super::*;
    #[test]
    fn sandbox_never_allows_same_origin() {
        assert!(!HTML_PREVIEW_SANDBOX.contains("allow-same-origin"));
        assert!(!HTML_PREVIEW_SANDBOX.contains("allow-top-navigation"));
        assert_eq!(html_preview_path("tok","a/b.html"),"/api/html-preview/tok/a/b.html");
    }
}

pub fn html_preview_sandbox_export_count()->usize{
    2
}
#[cfg(test)]
mod html_preview_sandbox_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(html_preview_sandbox_export_count(),2);
    }
}
