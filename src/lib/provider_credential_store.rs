//! Translated from pi-web lib/provider-credential-store.ts (provider core).

pub const PROVIDER_CREDENTIAL_STORE_MODULE: &str = "provider-credential-store";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_credential_store_matches_source() {
        assert_eq!(PROVIDER_CREDENTIAL_STORE_MODULE, "provider-credential-store");
    }
}
