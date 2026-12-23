//! Translated from pi-web components/ProviderIcon.tsx (icon core).

pub const PROVIDER_ICON_BORDER_RADIUS: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_icon_matches_source() {
        assert_eq!(PROVIDER_ICON_BORDER_RADIUS, 4.0);
    }
}
