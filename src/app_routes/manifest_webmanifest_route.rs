//! Translated from pi-web app/manifest.webmanifest/route.ts (route core).

pub const ROUTE: &str = "app/manifest.webmanifest/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn manifest_app_name(env_value:Option<&str>)->String{
    match env_value.map(|value|value.trim()).filter(|value|!value.is_empty()) {
        Some(value)=>value.to_string(),
        None=>"Pi Web".to_string(),
    }
}
pub const MANIFEST_DESCRIPTION: &str = "Local web interface for the pi coding agent";
pub const MANIFEST_DISPLAY: &str = "standalone";
pub const MANIFEST_BACKGROUND_COLOR: &str = "#ffffff";
pub const MANIFEST_THEME_COLOR: &str = "#1a1a1a";
pub const MANIFEST_CATEGORIES: [&str;2] = ["developer","productivity"];
pub const MANIFEST_ICONS: [(&str,&str);2] = [("/icons/icon-192.png","192x192"),("/icons/icon-512.png","512x512")];
pub const MANIFEST_CONTENT_TYPE: &str = "application/manifest+json";
#[cfg(test)]
mod manifest_extra_tests {
    use super::*;
    #[test]
    fn app_name_fallback() {
        assert_eq!(manifest_app_name(None),"Pi Web");
        assert_eq!(manifest_app_name(Some("  ")),"Pi Web");
        assert_eq!(manifest_app_name(Some(" Mine ")),"Mine");
    }
}
