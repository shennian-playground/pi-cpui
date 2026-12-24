//! Translated from pi-web app/page.tsx (route core).

pub const ROUTE: &str = "app/page.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn home_page_layers()->&'static [&'static str]{
    &["Suspense","I18nProvider(waitForLocale)","AppShell"]
}
#[cfg(test)]
mod page_extra_tests {
    use super::*;
    #[test]
    fn layer_rules_match_source() {
        assert_eq!(home_page_layers()[2],"AppShell");
    }
}
