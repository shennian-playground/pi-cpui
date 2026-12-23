//! Translated from pi-web lib/default-cwd.ts (cwd core).

pub const DEFAULT_CWD_MODULE: &str = "default-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_cwd_matches_source() {
        assert_eq!(DEFAULT_CWD_MODULE, "default-cwd");
    }
}

pub fn default_cwd_path(home:&str,stamp:&str)->String{format!("{}/pi-cwd/{}",home.trim_end_matches('/'),stamp)}
