//! Translated from pi-web app/api/terminal/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn terminal_id_valid(id:Option<&str>)->bool{
    match id {
        None=>true,
        Some(id)=>id.len()==32 && id.bytes().all(|byte|byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
    }
}
pub fn terminal_create_size(cols:Option<f64>,rows:Option<f64>)->(f64,f64){
    (cols.unwrap_or(80.0),rows.unwrap_or(24.0))
}
#[cfg(test)]
mod api_terminal_extra_tests {
    use super::*;
    #[test]
    fn terminal_create_rules() {
        assert!(terminal_id_valid(None));
        assert!(terminal_id_valid(Some("0123456789abcdef0123456789abcdef")));
        assert!(!terminal_id_valid(Some("ABCDEF0123456789abcdef0123456789")));
        assert_eq!(terminal_create_size(None,None),(80.0,24.0));
    }
}
