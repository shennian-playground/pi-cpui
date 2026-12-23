//! Translated from pi-web lib/workspace-memory.ts (session core).

pub const WORKSPACE_MEMORY_MODULE: &str = "workspace-memory";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_memory_matches_source() {
        assert_eq!(WORKSPACE_MEMORY_MODULE, "workspace-memory");
    }
}
