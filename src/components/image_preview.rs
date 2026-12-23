//! Translated from pi-web components/ImagePreview.tsx (numeric layout).

pub const IMAGE_PREVIEW_CLOSE_ICON_SIZE: f32 = 16.0;
pub const IMAGE_PREVIEW_CLOSE_ICON_STROKE: f32 = 2.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_preview_matches_source() {
        assert_eq!(IMAGE_PREVIEW_CLOSE_ICON_SIZE, 16.0);
    }
}
