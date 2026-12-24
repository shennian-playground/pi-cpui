//! Translated from pi-web app/manifest.webmanifest/route.ts (route core).
//!
//! GET — the web app manifest, named by `PI_WEB_APP_NAME`.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/manifest.webmanifest/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MANIFEST_DYNAMIC: &str = "force-dynamic";

/// `process.env.PI_WEB_APP_NAME?.trim() || "Pi Web"`.
pub const MANIFEST_APP_NAME_ENV: &str = "PI_WEB_APP_NAME";
pub const MANIFEST_APP_NAME_DEFAULT: &str = "Pi Web";

/// `manifest_app_name(env_value)`.
pub fn manifest_app_name(env_value: Option<&str>) -> String {
    match env_value.map(|value| value.trim()).filter(|value| !value.is_empty()) {
        Some(value) => value.to_string(),
        None => MANIFEST_APP_NAME_DEFAULT.to_string(),
    }
}

/// The manifest's fields, in source order.
pub const MANIFEST_ID: &str = "/";
pub const MANIFEST_DESCRIPTION: &str = "Local web interface for the pi coding agent";
pub const MANIFEST_START_URL: &str = "/";
pub const MANIFEST_SCOPE: &str = "/";
pub const MANIFEST_DISPLAY: &str = "standalone";
pub const MANIFEST_BACKGROUND_COLOR: &str = "#ffffff";
pub const MANIFEST_THEME_COLOR: &str = "#1a1a1a";
pub const MANIFEST_CATEGORIES: [&str; 2] = ["developer", "productivity"];
pub const MANIFEST_LANG: &str = "en";

/// The icons, in source order: 192 then 512, both `purpose: "any"`.
pub const MANIFEST_ICONS: [(&str, &str, &str); 2] = [
    ("/icons/icon-192.png", "192x192", "image/png"),
    ("/icons/icon-512.png", "512x512", "image/png"),
];
pub const MANIFEST_ICON_PURPOSE: &str = "any";

/// `headers: { "content-type": "application/manifest+json" }`.
pub const MANIFEST_CONTENT_TYPE: &str = "application/manifest+json";

/// One manifest icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestIcon {
    pub src: String,
    pub sizes: String,
    pub icon_type: String,
    pub purpose: String,
}

/// The manifest, as the route answers it: `name` and `short_name` are the same
/// app name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub start_url: String,
    pub scope: String,
    pub display: String,
    pub background_color: String,
    pub theme_color: String,
    pub categories: Vec<String>,
    pub lang: String,
    pub icons: Vec<ManifestIcon>,
}

/// The manifest for an app name.
pub fn manifest(app_name: &str) -> Manifest {
    Manifest {
        id: MANIFEST_ID.to_string(),
        name: app_name.to_string(),
        short_name: app_name.to_string(),
        description: MANIFEST_DESCRIPTION.to_string(),
        start_url: MANIFEST_START_URL.to_string(),
        scope: MANIFEST_SCOPE.to_string(),
        display: MANIFEST_DISPLAY.to_string(),
        background_color: MANIFEST_BACKGROUND_COLOR.to_string(),
        theme_color: MANIFEST_THEME_COLOR.to_string(),
        categories: MANIFEST_CATEGORIES.iter().map(|value| value.to_string()).collect(),
        lang: MANIFEST_LANG.to_string(),
        icons: MANIFEST_ICONS
            .iter()
            .map(|(src, sizes, icon_type)| ManifestIcon {
                src: src.to_string(),
                sizes: sizes.to_string(),
                icon_type: icon_type.to_string(),
                purpose: MANIFEST_ICON_PURPOSE.to_string(),
            })
            .collect(),
    }
}

/// `Response.json(manifest, { headers: { "content-type": ... } })`.
pub fn manifest_headers() -> Vec<(String, String)> {
    vec![("content-type".to_string(), MANIFEST_CONTENT_TYPE.to_string())]
}

// TODO(untranslated): the Next `MetadataRoute.Manifest` type and Response.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn app_name_fallback() {
        assert_eq!(manifest_app_name(None), "Pi Web");
        assert_eq!(manifest_app_name(Some("  ")), "Pi Web");
        assert_eq!(manifest_app_name(Some(" Mine ")), "Mine");
        assert_eq!(MANIFEST_APP_NAME_ENV, "PI_WEB_APP_NAME");
    }
    #[test]
    fn manifest_fields() {
        let manifest = manifest("Mine");
        assert_eq!(manifest.id, "/");
        assert_eq!(manifest.name, "Mine");
        assert_eq!(manifest.short_name, "Mine");
        assert_eq!(manifest.description, "Local web interface for the pi coding agent");
        assert_eq!(manifest.start_url, "/");
        assert_eq!(manifest.scope, "/");
        assert_eq!(manifest.display, "standalone");
        assert_eq!(manifest.background_color, "#ffffff");
        assert_eq!(manifest.theme_color, "#1a1a1a");
        assert_eq!(manifest.categories, vec!["developer".to_string(), "productivity".to_string()]);
        assert_eq!(manifest.lang, "en");
        assert_eq!(manifest.icons.len(), 2);
        assert_eq!(manifest.icons[0].src, "/icons/icon-192.png");
        assert_eq!(manifest.icons[1].sizes, "512x512");
        assert_eq!(manifest.icons[0].purpose, "any");
        assert_eq!(manifest_headers()[0].1, "application/manifest+json");
        assert_eq!(MANIFEST_DYNAMIC, "force-dynamic");
    }
}
