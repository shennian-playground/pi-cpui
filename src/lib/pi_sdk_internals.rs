//! Translated from pi-web lib/pi-sdk-internals.ts (naming core).

pub const SDK_PACKAGE: &str = "@earendil-works/pi-coding-agent";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_sdk_internals_matches_source() {
        assert_eq!(SDK_PACKAGE, "@earendil-works/pi-coding-agent");
    }
}
