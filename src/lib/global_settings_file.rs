//! Translated from pi-web lib/global-settings-file.ts (settings core).

pub const GLOBAL_SETTINGS_FILE_MODULE: &str = "global-settings-file";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn global_settings_file_matches_source() {
        assert_eq!(GLOBAL_SETTINGS_FILE_MODULE, "global-settings-file");
    }
}

pub const GLOBAL_SETTINGS_FILE_NAME: &str = "settings.json";
pub const GLOBAL_SETTINGS_MODE: u32 = 0o600;
pub const GLOBAL_SETTINGS_JSON_INDENT: usize = 2;
pub const LOCK_REALPATH: bool = false;
pub const LOCK_RETRIES: usize = 10;
pub const LOCK_RETRY_FACTOR: usize = 2;
pub const LOCK_MIN_TIMEOUT_MS: u64 = 20;
pub const LOCK_MAX_TIMEOUT_MS: u64 = 500;
pub fn get_global_settings_path(agent_dir:&str)->String{
    format!("{}/{}",agent_dir.trim_end_matches('/'),GLOBAL_SETTINGS_FILE_NAME)
}
pub fn strip_settings_bom(text:&str)->&str{ text.strip_prefix('\u{feff}').unwrap_or(text) }
pub fn settings_text_is_empty(text:&str)->bool{ strip_settings_bom(text).is_empty() }
pub fn settings_parse_error(path:&str,reason:&str)->String{ format!("{}: {}",path,reason) }
pub const INVALID_SETTINGS_OBJECT_MESSAGE: &str = "Invalid settings.json: expected an object";
pub const INVALID_DEFAULT_TOOLS_MESSAGE: &str = "Invalid settings.json: defaultTools must be an array of strings";
pub fn default_tool_entries(entries:Option<&[Option<&str>]>)->Result<Option<Vec<String>>,&'static str>{
    let Some(entries)=entries else { return Ok(None) };
    let mut names=Vec::new();
    for entry in entries {
        match entry {
            Some(name)=>names.push(name.to_string()),
            None=>return Err(INVALID_DEFAULT_TOOLS_MESSAGE),
        }
    }
    Ok(Some(names))
}
#[cfg(test)]
mod global_settings_file_extra_tests {
    use super::*;
    #[test]
    fn global_settings_rules_match_source() {
        assert_eq!(get_global_settings_path("/home/u/.pi/agent/"),"/home/u/.pi/agent/settings.json");
        assert!(settings_text_is_empty("\u{feff}"));
        assert_eq!(default_tool_entries(Some(&[Some("+read"),Some("-bash")])).unwrap(),Some(vec!["+read".to_string(),"-bash".to_string()]));
        assert!(default_tool_entries(Some(&[None])).is_err());
    }
}
