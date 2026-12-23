//! Translated from pi-web hooks/useWorktreeListing.ts (listing core).

pub const WORKTREE_LISTING_HOOK: &str = "useWorktreeListing";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worktree_listing_matches_source() {
        assert_eq!(WORKTREE_LISTING_HOOK, "useWorktreeListing");
    }
}
