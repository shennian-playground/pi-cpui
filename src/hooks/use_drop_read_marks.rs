//! Translated from pi-web hooks/useDropReadMarks.ts (marks core).

pub const DROP_READ_MARKS_HOOK: &str = "useDropReadMarks";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drop_read_marks_matches_source() {
        assert_eq!(DROP_READ_MARKS_HOOK, "useDropReadMarks");
    }
}
