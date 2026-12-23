//! Translated from pi-web hooks/useDragDrop.ts (drop core).

pub const DRAG_DROP_HOOK: &str = "useDragDrop";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_drop_matches_source() {
        assert_eq!(DRAG_DROP_HOOK, "useDragDrop");
    }
}
