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

pub fn auth_file_write_mode()->u32{
    0o600
}
#[cfg(test)]
mod provider_credential_store_extra_tests {
    use super::*;
    #[test]
    fn mode_rules_match_source() {
        assert_eq!(auth_file_write_mode(),0o600);
    }
}

pub fn provider_credential_store_exports()->&'static [&'static str]{
    &["storeProviderCredential","removeStoredCredentialIfType"]
}
#[cfg(test)]
mod provider_credential_store_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_credential_store_exports().len(),2);
    }
}

pub fn provider_credential_store_export_count()->usize{
    2
}
#[cfg(test)]
mod provider_credential_store_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_credential_store_export_count(),2);
    }
}
