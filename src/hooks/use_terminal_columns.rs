//! Translated from pi-web hooks/useTerminalColumns.ts (layout core).

pub const TERMINAL_COLUMNS_HOOK: &str = "useTerminalColumns";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_columns_matches_source() {
        assert_eq!(TERMINAL_COLUMNS_HOOK, "useTerminalColumns");
    }
}

pub fn terminal_available_width(bounds_width:f64,bounds_padding_left:f64,bounds_padding_right:f64,panel_width:f64,node_width:f64,node_offset_width:f64,node_client_width:f64,border_left:f64,border_right:f64,padding_left:f64,padding_right:f64)->f64{
    let room=bounds_width-bounds_padding_left-bounds_padding_right-panel_width;
    let scrollbar=node_offset_width-node_client_width-border_left-border_right;
    node_width-scrollbar-padding_left-padding_right-border_left-border_right+room.max(0.0)
}
pub fn terminal_columns(available:f64,cell_width:f64)->Option<i64>{
    if available<=0.0 || cell_width<=0.0 { return None; }
    Some((available/cell_width).floor() as i64)
}
#[cfg(test)]
mod use_terminal_columns_extra_tests {
    use super::*;
    #[test]
    fn columns_floor_available_over_cell() {
        assert_eq!(terminal_columns(805.0,8.0),Some(100));
        assert_eq!(terminal_columns(0.0,8.0),None);
        let available=terminal_available_width(1000.0,10.0,10.0,600.0,600.0,600.0,600.0,0.0,0.0,0.0,0.0);
        assert_eq!(available,980.0);
    }
}
