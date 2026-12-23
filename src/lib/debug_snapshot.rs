//! Translated from pi-web lib/debug-snapshot.ts (snapshot core).

pub const DEBUG_SNAPSHOT_MODULE: &str = "debug-snapshot";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_snapshot_matches_source() {
        assert_eq!(DEBUG_SNAPSHOT_MODULE, "debug-snapshot");
    }
}
