//! Translated from pi-web lib/forget-requested-cwd.ts (forget core).

pub const FORGET_REQUESTED_CWD_MODULE: &str = "forget-requested-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forget_requested_cwd_matches_source() {
        assert_eq!(FORGET_REQUESTED_CWD_MODULE, "forget-requested-cwd");
    }
}
