//! Translated from pi-web hooks/useResizablePanel.ts (storage core).

pub fn parse_stored_width(stored: Option<&str>) -> Option<i64> {
    stored?.trim().parse::<i64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resizable_matches_source() {
        assert_eq!(parse_stored_width(Some("260")), Some(260));
        assert_eq!(parse_stored_width(Some("x")), None);
    }
}

pub fn effective_max_width(max_width:f64,min_width:f64,available_max:f64)->f64{
    max_width.min(min_width.max(available_max))
}
pub fn resizable_commit_writes(source:&str,persist_clamp:bool,changed:bool)->(bool,bool){
    if source=="fit" && (!persist_clamp || !changed) {
        return (false,false);
    }
    (true,source=="user")
}
#[cfg(test)]
mod use_resizable_panel_extra_tests {
    use super::*;
    #[test]
    fn resizable_rules_match_source() {
        assert_eq!(effective_max_width(480.0,180.0,300.0),300.0);
        assert_eq!(effective_max_width(480.0,180.0,100.0),180.0);
        assert_eq!(resizable_commit_writes("fit",false,true),(false,false));
        assert_eq!(resizable_commit_writes("user",true,true),(true,true));
        assert_eq!(resizable_commit_writes("restore",true,false),(true,false));
    }
}
