//! Translated from pi-web lib/codemode-workers.ts (workers core).

pub const PI_WEB_CODEMODE_MAX_WORKERS: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_workers_matches_source() {
        assert_eq!(PI_WEB_CODEMODE_MAX_WORKERS, 8);
    }
}
