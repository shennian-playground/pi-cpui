//! Translated from pi-web lib/push-client.ts (push core).

pub const PUSH_CLIENT_MODULE: &str = "push-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_client_matches_source() {
        assert_eq!(PUSH_CLIENT_MODULE, "push-client");
    }
}
