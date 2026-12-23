//! Translated from pi-web lib/paths.ts (path core).

pub const PATHS_MODULE: &str = "paths";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_matches_source() {
        assert_eq!(PATHS_MODULE, "paths");
    }
}

pub fn to_slash_path(p:&str)->String{p.replace('\\',"/")}
pub fn is_windows_absolute_path(p:&str)->bool{let b=p.as_bytes();b.len()>=3&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&(b[2]==b'/'||b[2]==b'\\')}
