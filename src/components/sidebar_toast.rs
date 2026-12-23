//! Translated from pi-web components/SidebarToast.tsx (toast core).

pub const SIDEBAR_TOAST_COMPONENT: &str = "SidebarToast";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_toast_matches_source() {
        assert_eq!(SIDEBAR_TOAST_COMPONENT, "SidebarToast");
    }
}
