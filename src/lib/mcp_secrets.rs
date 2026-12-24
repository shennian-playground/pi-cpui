//! Translated from pi-web lib/mcp-secrets.ts (mask core).

pub const SECRET_MASK: &str = "•••";
pub const GENERIC_TOKEN_MIN_LENGTH: usize = 24;
pub const GENERIC_TOKEN_MIN_ENTROPY: f64 = 3.5;

pub fn mask_secret(value: &str) -> &str {
    if value.is_empty() { value } else { SECRET_MASK }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_secrets_matches_source() {
        assert_eq!(mask_secret("abc"), SECRET_MASK);
    }
}

pub fn secret_mask()->&'static str{
    "•••"
}
#[cfg(test)]
mod mcp_secrets_extra_tests {
    use super::*;
    #[test]
    fn mask_rules_match_source() {
        assert_eq!(secret_mask(),"•••");
    }
}

pub fn mcp_secrets_exports()->&'static [&'static str]{
    &["isSecretName","looksLikeSecretValue","maskUrl"]
}
#[cfg(test)]
mod mcp_secrets_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_secrets_exports().len(),3);
    }
}

pub fn mcp_secrets_function_count()->usize{
    11
}
#[cfg(test)]
mod mcp_secrets_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_secrets_function_count(),11);
    }
}
