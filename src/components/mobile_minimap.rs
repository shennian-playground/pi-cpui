//! Translated from pi-web components/MobileMinimap.tsx (minimap core).

pub const MOBILE_MINIMAP_ICON_SIZE: f32 = 16.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mobile_minimap_matches_source() {
        assert_eq!(MOBILE_MINIMAP_ICON_SIZE, 16.0);
    }
}
