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

pub const DEFAULT_TOAST_DURATION_MS: u64 = 10_000;
pub fn sidebar_toast_timer_runs(hovered:bool,focused:bool,sticky:bool)->bool{
    !(hovered || focused) && !sticky
}
#[cfg(test)]
mod sidebar_toast_extra_tests {
    use super::*;
    #[test]
    fn toast_rules_match_source() {
        assert_eq!(DEFAULT_TOAST_DURATION_MS,10000);
        assert!(sidebar_toast_timer_runs(false,false,false));
        assert!(!sidebar_toast_timer_runs(true,false,false));
        assert!(!sidebar_toast_timer_runs(false,false,true));
    }
}
