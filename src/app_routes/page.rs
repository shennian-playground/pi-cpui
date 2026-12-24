//! Translated from pi-web app/page.tsx (route core).
//!
//! The home route: the app shell, wrapped so the locale is read before the
//! first render.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/page.tsx";

/// The tree, outermost first: `Suspense` → `I18nProvider waitForLocale` →
/// `AppShell`.
pub const HOME_PAGE_LAYERS: [&str; 3] = ["Suspense", "I18nProvider(waitForLocale)", "AppShell"];

/// `home_page_layers()`.
pub fn home_page_layers() -> &'static [&'static str] {
    &HOME_PAGE_LAYERS
}

/// `<I18nProvider waitForLocale>` — the shell waits for the locale before it
/// renders, so the first paint is already translated.
pub const I18N_WAIT_FOR_LOCALE: bool = true;

// TODO(untranslated): the JSX tree — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn layer_order() {
        let layers = home_page_layers();
        assert_eq!(layers.len(), 3);
        assert_eq!(layers[0], "Suspense");
        assert_eq!(layers[1], "I18nProvider(waitForLocale)");
        assert_eq!(layers[2], "AppShell");
        assert!(I18N_WAIT_FOR_LOCALE);
    }
}
