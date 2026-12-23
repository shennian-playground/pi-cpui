//! Translated from pi-web lib/perf.ts (perf core).

pub const PERF_MODULE: &str = "perf";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perf_matches_source() {
        assert_eq!(PERF_MODULE, "perf");
    }
}
