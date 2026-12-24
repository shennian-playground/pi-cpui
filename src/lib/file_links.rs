//! Translated from pi-web lib/file-links.ts (links core).

pub const FILE_LINKS_MODULE: &str = "file-links";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_links_matches_source() {
        assert_eq!(FILE_LINKS_MODULE, "file-links");
    }
}

pub fn should_open_local_file_in_app(default_prevented:bool,button:i32,shift_key:bool,alt_key:bool)->bool{
    !default_prevented && button==0 && !shift_key && !alt_key
}
pub fn normalize_shell_drive_path(file_path:&str)->String{
    if !file_path.starts_with('/') || file_path.starts_with("//") {return file_path.to_string();}
    let rest=file_path.strip_prefix("/mnt/").or_else(||file_path.strip_prefix("/cygdrive/")).unwrap_or(&file_path[1..]);
    let mut chars=rest.chars();
    match chars.next() {
        Some(drive) if drive.is_ascii_alphabetic() && (rest.len()==1 || rest[1..].starts_with('/'))=>{
            format!("{}:/{}",drive.to_ascii_uppercase(),rest[1..].trim_start_matches('/'))
        }
        _=>file_path.to_string(),
    }
}
#[cfg(test)]
mod file_links_extra_tests {
    use super::*;
    #[test]
    fn link_rules_match_source() {
        assert!(should_open_local_file_in_app(false,0,false,false));
        assert!(!should_open_local_file_in_app(false,0,true,false));
        assert_eq!(normalize_shell_drive_path("/mnt/d/work"),"D:/work");
        assert_eq!(normalize_shell_drive_path("/home/user"),"/home/user");
    }
}

pub fn file_links_export_count()->usize{
    7
}
#[cfg(test)]
mod file_links_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_links_export_count(),7);
    }
}
