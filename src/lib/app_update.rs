//! Translated from pi-web lib/app-update.ts (update core).

pub const APP_UPDATE_MODULE: &str = "app-update";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_update_matches_source() {
        assert_eq!(APP_UPDATE_MODULE, "app-update");
    }
}
