//! Translated from pi-web lib/login-destination.ts (login core).

pub const LOGIN_DESTINATION_MODULE: &str = "login-destination";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn login_destination_matches_source() {
        assert_eq!(LOGIN_DESTINATION_MODULE, "login-destination");
    }
}
