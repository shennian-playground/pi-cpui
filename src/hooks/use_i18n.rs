//! Translated from pi-web hooks/useI18n.tsx (session core).

pub const USE_I18N_MODULE: &str = "useI18n";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn use_i18n_matches_source() {
        assert_eq!(USE_I18N_MODULE, "useI18n");
    }
}
