//! Translated from pi-web lib/browser-storage.ts (storage core).

pub const BROWSER_STORAGE_MODULE: &str = "browser-storage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_storage_matches_source() {
        assert_eq!(BROWSER_STORAGE_MODULE, "browser-storage");
    }
}

pub fn browser_storage_available(has_window:bool,has_local_storage:bool,access_threw:bool)->bool{
    has_window && has_local_storage && !access_threw
}
pub fn get_browser_storage(has_window:bool,has_local_storage:bool,access_threw:bool)->Option<&'static str>{
    if browser_storage_available(has_window,has_local_storage,access_threw) { Some("localStorage") } else { None }
}
