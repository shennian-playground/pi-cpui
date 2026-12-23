//! Translated from pi-web lib/frame-ancestors.ts (frame core).

pub const FRAME_ANCESTORS_MODULE: &str = "frame-ancestors";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_ancestors_matches_source() {
        assert_eq!(FRAME_ANCESTORS_MODULE, "frame-ancestors");
    }
}
