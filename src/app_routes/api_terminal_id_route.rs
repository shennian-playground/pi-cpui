//! Translated from pi-web app/api/terminal/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/[id]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const TERMINAL_ID_DYNAMIC: &str = "force-dynamic";
/// `export const runtime = "nodejs"`.
pub const TERMINAL_ID_RUNTIME: &str = "nodejs";

/// The input and resize bounds.
pub const TERMINAL_INPUT_MAX_BYTES: usize = 64 * 1024;
pub const TERMINAL_COLS_MIN: i64 = 2;
pub const TERMINAL_COLS_MAX: i64 = 1000;
pub const TERMINAL_ROWS_MIN: i64 = 1;
pub const TERMINAL_ROWS_MAX: i64 = 1000;
pub const TERMINAL_ROWS_FLOOR: i64 = 2;

/// The refusals.
pub const TERMINAL_EXPIRED: &str = "Terminal expired or closed";
pub const TERMINAL_EXPIRED_STATUS: u16 = 404;
pub const TERMINAL_NOT_FOUND_ERROR: &str = "Terminal not found";
pub const TERMINAL_COMMAND_INVALID: &str = "Invalid terminal command";
pub const TERMINAL_BAD_REQUEST: u16 = 400;
pub const TERMINAL_ERROR_STATUS: u16 = 500;

/// The GET answer: `{ id, cwd }` or the 404.
pub fn terminal_get_decision(found: bool) -> Result<(), (u16, &'static str)> {
    if found {
        Ok(())
    } else {
        Err((TERMINAL_EXPIRED_STATUS, TERMINAL_EXPIRED))
    }
}

/// `{ id, cwd }`.
pub fn terminal_info_body(id: &str, cwd: &str) -> Vec<(String, String)> {
    vec![
        ("id".to_string(), id.to_string()),
        ("cwd".to_string(), cwd.to_string()),
    ]
}

/// `{ success: true }`.
pub fn terminal_success_body() -> Vec<(String, bool)> {
    vec![("success".to_string(), true)]
}

/// The write/resize decision's success answer, or its 404.
pub fn terminal_write_result(found: bool) -> Result<Vec<(String, bool)>, (u16, &'static str)> {
    if found {
        Ok(terminal_success_body())
    } else {
        Err((TERMINAL_EXPIRED_STATUS, TERMINAL_NOT_FOUND_ERROR))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TerminalCommandDecision { Input, Resize, Invalid }
pub fn terminal_command_decision(kind:Option<&str>,data_len:Option<usize>,cols:Option<i64>,rows:Option<i64>)->TerminalCommandDecision{
    if kind==Some("input") && data_len.map(|len|len<=TERMINAL_INPUT_MAX_BYTES).unwrap_or(false) {
        return TerminalCommandDecision::Input;
    }
    if kind==Some("resize") {
        if let (Some(cols),Some(rows))=(cols,rows) {
            if (TERMINAL_COLS_MIN..=TERMINAL_COLS_MAX).contains(&cols) && (TERMINAL_ROWS_MIN..=TERMINAL_ROWS_MAX).contains(&rows) {
                return TerminalCommandDecision::Resize;
            }
        }
    }
    TerminalCommandDecision::Invalid
}
/// `typeof body.data === "string" && body.data.length <= 64 * 1024` —
/// JS `.length` counts UTF-16 code units.
pub fn terminal_input_length_ok(data: &str) -> bool {
    data.encode_utf16().count() <= TERMINAL_INPUT_MAX_BYTES
}

/// `Number.isInteger(body.cols)` within [2, 1000], `Number.isInteger(body.rows)`
/// within [1, 1000], then `resizeTerminal(id, cols, Math.max(2, rows))`.
pub fn terminal_resize_args(cols: i64, rows: i64) -> (i64, i64) {
    (cols, terminal_resize_rows(rows))
}

pub fn terminal_resize_rows(rows: i64) -> i64 { rows.max(TERMINAL_ROWS_FLOOR) }
#[cfg(test)]
mod api_terminal_id_extra_tests {
    use super::*;
    #[test]
    fn command_rules_match_source() {
        assert_eq!(terminal_command_decision(Some("input"),Some(65536),None,None),TerminalCommandDecision::Input);
        assert_eq!(terminal_command_decision(Some("input"),Some(65537),None,None),TerminalCommandDecision::Invalid);
        assert_eq!(terminal_command_decision(Some("resize"),None,Some(80),Some(1)),TerminalCommandDecision::Resize);
        assert_eq!(terminal_resize_rows(1), 2);
        assert!(terminal_input_length_ok(&"a".repeat(65_536)));
        assert!(!terminal_input_length_ok(&"a".repeat(65_537)));
        // A surrogate pair is two code units, as JS counts it.
        assert!(!terminal_input_length_ok(&"😀".repeat(32_769)));
        assert_eq!(terminal_resize_args(80, 1), (80, 2));
        assert_eq!(terminal_get_decision(false), Err((404, "Terminal expired or closed")));
        assert_eq!(terminal_get_decision(true), Ok(()));
        assert_eq!(terminal_info_body("t", "/w"), vec![("id".to_string(), "t".to_string()), ("cwd".to_string(), "/w".to_string())]);
        assert_eq!(terminal_write_result(true), Ok(vec![("success".to_string(), true)]));
        assert_eq!(terminal_write_result(false), Err((404, "Terminal not found")));
        assert_eq!(TERMINAL_INPUT_MAX_BYTES, 65_536);
        assert_eq!(TERMINAL_ID_DYNAMIC, "force-dynamic");
        assert_eq!(TERMINAL_ID_RUNTIME, "nodejs");
    }
}
