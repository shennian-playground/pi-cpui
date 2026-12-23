//! Translated from pi-web components/MermaidBlock.tsx (numeric layout).

pub const MERMAID_ICON_SIZE: f32 = 13.0;
pub const MERMAID_FONT_SIZE: f32 = 12.5;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mermaid_matches_source() {
        assert_eq!(MERMAID_ICON_SIZE, 13.0);
    }
}
