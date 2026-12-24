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

pub fn image_preview_trigger_label(preview_label:&str,alt:&str)->String{
    if alt.trim().is_empty() { preview_label.to_string() } else { format!("{preview_label}: {alt}") }
}
pub fn image_preview_key_closes(key:&str)->bool{ key=="Escape" }
pub fn image_preview_click_closes(clicked_backdrop:bool)->bool{ clicked_backdrop }
#[cfg(test)]
mod image_preview_extra_tests {
    use super::*;
    #[test]
    fn preview_rules_match_source() {
        assert_eq!(image_preview_trigger_label("Preview","cat"),"Preview: cat");
        assert_eq!(image_preview_trigger_label("Preview","  "),"Preview");
        assert!(image_preview_key_closes("Escape"));
        assert!(!image_preview_click_closes(false));
    }
}
