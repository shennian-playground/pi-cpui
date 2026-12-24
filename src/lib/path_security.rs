//! Translated from pi-web lib/path-security.ts (path core).

pub const PATH_SECURITY_MODULE: &str = "path-security";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_security_matches_source() {
        assert_eq!(PATH_SECURITY_MODULE, "path-security");
    }
}

fn is_windows_absolute_path(path:&str)->bool{
    let bytes=path.as_bytes();
    (bytes.len()>=3 && bytes[0].is_ascii_alphabetic() && bytes[1]==b':' && (bytes[2]==b'\\' || bytes[2]==b'/'))
        || path.starts_with("\\\\")
}
fn normalize_lexical(path:&str,windows:bool)->String{
    let replaced=if windows {path.replace('/',"\\")} else {path.to_string()};
    let sep=if windows {'\\'} else {'/'};
    let mut parts:Vec<&str>=Vec::new();
    for part in replaced.split(sep) {
        match part {
            ""|"."=>{},
            ".."=>{parts.pop();},
            _=>parts.push(part),
        }
    }
    if windows {
        let prefix=if replaced.len()>=2 && replaced.as_bytes()[1]==b':' {
            &replaced[..2]
        } else {""};
        format!("{prefix}\\{}",parts.join("\\"))
    } else {
        format!("/{}",parts.join("/"))
    }
}
pub fn is_path_within_root(target:&str,root:&str)->bool{
    let windows=is_windows_absolute_path(target)||is_windows_absolute_path(root);
    let sep=if windows {'\\'} else {'/'};
    let normalized=normalize_lexical(target,windows);
    let normalized_root=normalize_lexical(root,windows);
    let comparable=if windows {normalized.to_lowercase()} else {normalized};
    let comparable_root=if windows {normalized_root.to_lowercase()} else {normalized_root};
    comparable==comparable_root || comparable.starts_with(&format!("{comparable_root}{sep}"))
}
pub fn is_path_within_roots(target:&str,roots:&[&str])->bool{
    roots.iter().any(|root|is_path_within_root(target,root))
}
pub fn has_parent_directory_segment(target:&str,is_windows_platform:bool)->bool{
    if is_windows_platform || is_windows_absolute_path(target) {
        target.split(['\\','/']).any(|part|part=="..")
    } else {
        target.split('/').any(|part|part=="..")
    }
}
pub fn has_windows_stream_segment(target:&str,is_windows_platform:bool)->bool{
    if !is_windows_platform && !is_windows_absolute_path(target) { return false; }
    let mut rest=target;
    for prefix in ["\\\\?\\","\\\\.\\","//?/","//./"] {
        if let Some(stripped)=rest.strip_prefix(prefix) { rest=stripped; break; }
    }
    let bytes=rest.as_bytes();
    if bytes.len()>=2 && bytes[0].is_ascii_alphabetic() && bytes[1]==b':' {
        rest=&rest[2..];
    }
    rest.contains(':')
}
#[cfg(test)]
mod path_security_extra_tests {
    use super::*;
    #[test]
    fn containment_matches_source() {
        assert!(is_path_within_roots("/repo/src",["/repo"].as_slice()));
        assert!(!is_path_within_roots("/repo2",["/repo"].as_slice()));
        assert!(is_path_within_root("C:\\Repo\\src","c:\\repo"));
        assert!(has_parent_directory_segment("/repo/../etc",false));
        assert!(has_windows_stream_segment("C:\\repo\\file::$DATA",false));
        assert!(!has_windows_stream_segment("/tmp/a:b",false));
    }
}
