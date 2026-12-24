//! Translated from pi-web lib/bash-output.ts.
//!
//! Bash output files are served only from a temp root and only when their name
//! matches the log pattern. The async file helpers are translated to their
//! synchronous Rust equivalents; the path checks and byte limits are the same.

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const MAX_INLINE_BASH_OUTPUT_BYTES: u64 = 5 * 1024 * 1024;

/// `/^pi-bash-[A-Za-z0-9_-]+\.log$/`.
fn is_bash_output_file_name(name: &str) -> bool {
    let Some(stem) = name.strip_prefix("pi-bash-").and_then(|rest| rest.strip_suffix(".log")) else {
        return false;
    };
    !stem.is_empty()
        && stem
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// Lexical `path.resolve` equivalent (absolute + `.`/`..` collapsed). Node's
/// `resolve` does not touch the filesystem; this deliberately does not either.
fn resolve_path(path: &str) -> PathBuf {
    let path = Path::new(path);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(part) => out.push(part),
        }
    }
    out
}

/// `resolveBashOutputPath(filePath, tempRoot)`: `Some(resolvedPath)` only when
/// the resolved parent is exactly the resolved temp root and the basename is a
/// `pi-bash-*.log` name.
pub fn resolve_bash_output_path(file_path: &str, temp_root: &str) -> Option<String> {
    let resolved_path = resolve_path(file_path);
    let parent = resolved_path.parent()?;
    if parent != resolve_path(temp_root) {
        return None;
    }
    let name = resolved_path.file_name()?.to_string_lossy();
    if !is_bash_output_file_name(&name) {
        return None;
    }
    Some(resolved_path.to_string_lossy().into_owned())
}

#[cfg(target_os = "linux")]
const O_NOFOLLOW: i32 = 0o400000;
#[cfg(target_os = "macos")]
const O_NOFOLLOW: i32 = 0x0100;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const O_NOFOLLOW: i32 = 0;

/// `openRegularFileNoFollow(filePath)`: lstat first, then open with
/// `O_NOFOLLOW`, then fstat; each stage insists on a regular file.
pub fn open_regular_file_no_follow(file_path: &Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;

    const NOT_REGULAR: &str = "Bash output path is not a regular file";
    let path_info = std::fs::symlink_metadata(file_path)?;
    if !path_info.file_type().is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::Other, NOT_REGULAR));
    }

    let handle = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NOFOLLOW)
        .open(file_path)?;
    let file_info = handle.metadata()?;
    if !file_info.file_type().is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::Other, NOT_REGULAR));
    }
    Ok(handle)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadUtf8File {
    /// The file is larger than the limit; contains the on-disk size.
    TooLarge { size: u64 },
    /// UTF-8 text decoded with replacement characters, as Buffer.toString does.
    Content { content: String, size: u64 },
}

/// `readUtf8FileWithinLimit(filePath, maxBytes)`: refuse oversized files
/// before reading; otherwise read no more than the reported size.
pub fn read_utf8_file_within_limit(
    file_path: &Path,
    max_bytes: u64,
) -> std::io::Result<ReadUtf8File> {
    let mut handle = open_regular_file_no_follow(file_path)?;
    let file_info = handle.metadata()?;
    if file_info.len() > max_bytes {
        return Ok(ReadUtf8File::TooLarge { size: file_info.len() });
    }

    let mut buffer = vec![0u8; file_info.len() as usize];
    let mut bytes_read = 0usize;
    while bytes_read < buffer.len() {
        let read = handle.read(&mut buffer[bytes_read..])?;
        if read == 0 {
            break;
        }
        bytes_read += read;
    }
    buffer.truncate(bytes_read);
    Ok(ReadUtf8File::Content {
        content: String::from_utf8_lossy(&buffer).into_owned(),
        size: bytes_read as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_pattern_matches_source_regex() {
        assert!(is_bash_output_file_name("pi-bash-abc.log"));
        assert!(is_bash_output_file_name("pi-bash-a_B-9.log"));
        assert!(!is_bash_output_file_name("pi-bash-.log"));
        assert!(!is_bash_output_file_name("pi-bash-a.txt"));
        assert!(!is_bash_output_file_name("x-pi-bash-a.log"));
        assert!(!is_bash_output_file_name("pi-bash-a b.log"));
        assert!(!is_bash_output_file_name("pi-bash-a.log.log"));
    }

    #[test]
    fn resolve_accepts_only_direct_children_of_temp_root() {
        let root = "/tmp/pi-bash";
        assert_eq!(
            resolve_bash_output_path("/tmp/pi-bash/pi-bash-x1.log", root).as_deref(),
            Some("/tmp/pi-bash/pi-bash-x1.log")
        );
        assert_eq!(resolve_bash_output_path("/tmp/pi-bash/sub/pi-bash-x1.log", root), None);
        assert_eq!(resolve_bash_output_path("/tmp/other/pi-bash-x1.log", root), None);
        assert_eq!(resolve_bash_output_path("/tmp/pi-bash/notes.log", root), None);
        assert_eq!(resolve_bash_output_path("/tmp/pi-bash/pi-bash-x1.log", "/tmp"), None);
    }

    #[test]
    fn resolve_collapses_dot_and_parent_segments() {
        let root = "/tmp/pi-bash";
        assert!(resolve_bash_output_path("/tmp/pi-bash/../pi-bash/pi-bash-z.log", root).is_some());
        assert_eq!(resolve_bash_output_path("/tmp/pi-bash/../pi-bash/pi-bash-z.log", "/tmp/pi-bash/.."), None);
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-bash-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reads_utf8_within_limit() {
        let dir = temp_dir("read");
        let path = dir.join("pi-bash-a.log");
        std::fs::write(&path, "out\n").unwrap();
        assert_eq!(
            read_utf8_file_within_limit(&path, 100).unwrap(),
            ReadUtf8File::Content { content: "out\n".into(), size: 4 }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reports_too_large_without_reading() {
        let dir = temp_dir("large");
        let path = dir.join("pi-bash-b.log");
        std::fs::write(&path, "12345").unwrap();
        assert_eq!(
            read_utf8_file_within_limit(&path, 4).unwrap(),
            ReadUtf8File::TooLarge { size: 5 }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_non_regular_files() {
        let dir = temp_dir("dir");
        assert!(open_regular_file_no_follow(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_symlinks() {
        let dir = temp_dir("link");
        let target = dir.join("target.log");
        std::fs::write(&target, "x").unwrap();
        let link = dir.join("pi-bash-link.log");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(open_regular_file_no_follow(&link).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
