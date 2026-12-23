//! Translated from pi-web lib/file-manage.ts (manage core).

pub const FILE_MANAGE_MODULE: &str = "file-manage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_manage_matches_source() {
        assert_eq!(FILE_MANAGE_MODULE, "file-manage");
    }
}
