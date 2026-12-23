//! Translated from pi-web lib/web-push.ts (session core).

pub const PUSH_OPTIONS_TTL: u64 = 2419200;
pub const PUSH_OPTIONS_URGENCY: &str = "high";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_push_matches_source() {
        assert_eq!(PUSH_OPTIONS_TTL, 2419200);
        assert_eq!(PUSH_OPTIONS_URGENCY, "high");
    }
}
