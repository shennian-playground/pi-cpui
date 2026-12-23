//! Translated from pi-web lib/browser-notifications.ts (notify core).

pub const BROWSER_NOTIFICATIONS_MODULE: &str = "browser-notifications";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_notifications_matches_source() {
        assert_eq!(BROWSER_NOTIFICATIONS_MODULE, "browser-notifications");
    }
}
