//! Translated from pi-web app/layout.tsx (route core).
//!
//! The root layout: the Noto Sans Mono variable, the metadata and viewport the
//! browser reads, the manifest link, and the theme script that runs before the
//! first paint.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/layout.tsx";

/// The stylesheets the layout imports, in source order.
pub const LAYOUT_STYLESHEETS: [&str; 8] = [
    "katex/dist/katex.min.css",
    "./globals.css",
    "./settings.css",
    "./sidebar.css",
    "./sidebar-menu.css",
    "./debug-panel.css",
    "./system-panels.css",
    "./session-info.css",
];

/// `Noto_Sans_Mono({ subsets: ["latin", "cyrillic"], variable:
/// "--font-noto-mono", display: "swap" })`.
pub const FONT_SUBSETS: [&str; 2] = ["latin", "cyrillic"];
pub const FONT_VARIABLE: &str = "--font-noto-mono";
pub const FONT_DISPLAY: &str = "swap";

/// `metadata.title`.
pub const METADATA_TITLE: &str = "Pi Web";
/// `metadata.description`.
pub const METADATA_DESCRIPTION: &str = "Pi Web interface for the pi coding agent";
/// `metadata.applicationName`.
pub const METADATA_APPLICATION_NAME: &str = "Pi Web";

/// The icons, in source order: the 192 px favicon, then the 180 px apple touch
/// icon.
pub const METADATA_ICON: (&str, &str, &str) = ("/icons/icon-192.png", "192x192", "image/png");
pub const METADATA_APPLE_ICON: (&str, &str, &str) =
    ("/icons/apple-touch-icon.png", "180x180", "image/png");

/// `appleWebApp`.
pub const APPLE_WEB_APP_CAPABLE: bool = true;
pub const APPLE_WEB_APP_STATUS_BAR: &str = "black-translucent";

/// `formatDetection.telephone`.
pub const FORMAT_DETECTION_TELEPHONE: bool = false;

/// `viewport`.
pub const VIEWPORT_WIDTH: &str = "device-width";
pub const VIEWPORT_INITIAL_SCALE: f64 = 1.0;
pub const VIEWPORT_FIT: &str = "cover";
pub const VIEWPORT_INTERACTIVE_WIDGET: &str = "resizes-content";

/// `themeColor`, in source order: light, then dark.
pub const THEME_COLOR_LIGHT: &str = "#ffffff";
pub const THEME_COLOR_DARK: &str = "#1a1a1a";
pub const THEME_COLOR_MEDIA: [&str; 2] = ["(prefers-color-scheme: light)", "(prefers-color-scheme: dark)"];

/// `layout_theme_color(dark)`.
pub fn layout_theme_color(dark: bool) -> &'static str {
    if dark {
        THEME_COLOR_DARK
    } else {
        THEME_COLOR_LIGHT
    }
}

/// The `themeColor` entries: `[{ media, color }]`, light first.
pub fn theme_color_entries() -> Vec<(&'static str, &'static str)> {
    vec![
        (THEME_COLOR_MEDIA[0], THEME_COLOR_LIGHT),
        (THEME_COLOR_MEDIA[1], THEME_COLOR_DARK),
    ]
}

/// `metadata.title`.
pub fn layout_metadata_title() -> &'static str {
    METADATA_TITLE
}

/// The `<html>` attributes: `lang="en"`, `translate="no"`, and the classes
/// `notoSansMono.variable notranslate`.
pub const HTML_LANG: &str = "en";
pub const HTML_TRANSLATE: &str = "no";

/// The html class list: the font variable and `notranslate`.
pub fn html_classes() -> String {
    format!("{} notranslate", FONT_VARIABLE)
}

/// The `<head>` content, in source order: the manifest link (with
/// `crossOrigin="use-credentials"`), the google notranslate meta, and the theme
/// init script.
pub const MANIFEST_LINK_REL: &str = "manifest";
pub const MANIFEST_LINK_HREF: &str = "/manifest.webmanifest";
pub const MANIFEST_LINK_CROSS_ORIGIN: &str = "use-credentials";
pub const GOOGLE_META_NAME: &str = "google";
pub const GOOGLE_META_CONTENT: &str = "notranslate";

/// The `<body>` attributes: `translate="no"` and the class `notranslate`.
pub const BODY_TRANSLATE: &str = "no";
pub const BODY_CLASS: &str = "notranslate";

// TODO(untranslated): the JSX tree itself, the Noto_Sans_Mono font loader, and
// THEME_INIT_SCRIPT (lib/theme.ts) — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn theme_colors() {
        assert_eq!(layout_theme_color(true), "#1a1a1a");
        assert_eq!(layout_theme_color(false), "#ffffff");
        let entries = theme_color_entries();
        assert_eq!(entries[0], ("(prefers-color-scheme: light)", "#ffffff"));
        assert_eq!(entries[1], ("(prefers-color-scheme: dark)", "#1a1a1a"));
    }
    #[test]
    fn metadata_values() {
        assert_eq!(layout_metadata_title(), "Pi Web");
        assert_eq!(METADATA_DESCRIPTION, "Pi Web interface for the pi coding agent");
        assert_eq!(METADATA_APPLICATION_NAME, "Pi Web");
        assert_eq!(METADATA_ICON, ("/icons/icon-192.png", "192x192", "image/png"));
        assert_eq!(METADATA_APPLE_ICON, ("/icons/apple-touch-icon.png", "180x180", "image/png"));
        assert!(APPLE_WEB_APP_CAPABLE);
        assert_eq!(APPLE_WEB_APP_STATUS_BAR, "black-translucent");
        assert!(!FORMAT_DETECTION_TELEPHONE);
    }
    #[test]
    fn viewport_and_font() {
        assert_eq!(VIEWPORT_WIDTH, "device-width");
        assert_eq!(VIEWPORT_INITIAL_SCALE, 1.0);
        assert_eq!(VIEWPORT_FIT, "cover");
        assert_eq!(VIEWPORT_INTERACTIVE_WIDGET, "resizes-content");
        assert_eq!(FONT_SUBSETS, ["latin", "cyrillic"]);
        assert_eq!(FONT_VARIABLE, "--font-noto-mono");
        assert_eq!(FONT_DISPLAY, "swap");
    }
    #[test]
    fn document_attributes() {
        assert_eq!(HTML_LANG, "en");
        assert_eq!(HTML_TRANSLATE, "no");
        assert_eq!(html_classes(), "--font-noto-mono notranslate");
        assert_eq!(BODY_TRANSLATE, "no");
        assert_eq!(BODY_CLASS, "notranslate");
        assert_eq!(MANIFEST_LINK_REL, "manifest");
        assert_eq!(MANIFEST_LINK_HREF, "/manifest.webmanifest");
        assert_eq!(MANIFEST_LINK_CROSS_ORIGIN, "use-credentials");
        assert_eq!(GOOGLE_META_NAME, "google");
        assert_eq!(GOOGLE_META_CONTENT, "notranslate");
        assert_eq!(LAYOUT_STYLESHEETS.len(), 8);
        assert_eq!(LAYOUT_STYLESHEETS[0], "katex/dist/katex.min.css");
    }
}
