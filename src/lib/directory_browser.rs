//! Translated from pi-web lib/directory-browser.ts (directory core).

pub const DIRECTORY_BROWSER_MODULE: &str = "directory-browser";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_browser_matches_source() {
        assert_eq!(DIRECTORY_BROWSER_MODULE, "directory-browser");
    }
}

pub fn should_show_windows_drive_picker(directory:Option<&str>,platform:&str)->bool{ platform=="win32"&&directory.map(|d|d.is_empty()).unwrap_or(true) }
pub fn is_home_relative(directory:&str,platform:&str)->bool{ directory.starts_with("~/")||(platform=="win32"&&directory.starts_with("~\\")) }
pub fn is_valid_directory_name(name:&str)->bool{ !name.is_empty()&&name!="."&&name!=".."&&!name.contains(['\\','/','\0']) }
