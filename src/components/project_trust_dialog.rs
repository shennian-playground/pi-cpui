//! Translated from pi-web components/ProjectTrustDialog.tsx (numeric layout).

pub const PROJECT_TRUST_ICON_SIZE: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trust_matches_source() {
        assert_eq!(PROJECT_TRUST_ICON_SIZE, 20.0);
    }
}
