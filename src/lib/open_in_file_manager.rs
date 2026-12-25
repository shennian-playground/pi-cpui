//! Translated from pi-web lib/open-in-file-manager.ts, function by function:
//! `FILE_MANAGER_BY_PLATFORM` (`win32 → explorer.exe`, `darwin → open`,
//! `linux → xdg-open`), `isFileManagerSupported` (the platform is in that
//! map), `wslDistroName` (`env.WSL_DISTRO_NAME?.trim() ?? ""`),
//! `fileManagerPlatform` (`platform === "linux" && wslDistroName(env)` →
//! `"win32"`, else the platform — inside WSL `process.platform` is linux but
//! `xdg-open` is usually missing while Explorer arrives through WSL's
//! interop PATH), `windowsPathForWsl` (`/mnt/c/dev` → `C:\dev`, everything
//! else `\\wsl$\<distro>` + the path with `/` → `\`, a bare `/` becoming
//! `\`; trailing slashes are trimmed first and an empty result is `/`),
//! `fileManagerCommand` (`{ command, args: [target] }`, or null when the
//! platform is unsupported), `fileManagerRevealCommand` (darwin: `open -R
//! target`; win32: `explorer.exe /select, target` — the path as its own
//! argument, not inside `/select,"…"`; linux: `xdg-open <dirname(target)>`,
//! since xdg-open has no selection; anything else null; never opens the entry
//! itself, so an `.app` bundle is shown not launched), `isLoopbackHost` (a
//! missing Host is remote; trim and lowercase; a bracketed IPv6 host is
//! unwrapped up to the `]`, else the part before the first `:`; `localhost`
//! and `*.localhost` are loopback, so is `::1`, and so is an IPv4 address
//! starting `127.`) and `launchFileManager` (a WSL distro builds the win32 spec
//! from `windowsPathForWsl(target, distro)`; an unsupported spec rejects with
//! `Unsupported platform: ${platform}`; the child is spawned detached with
//! ignored stdio, and only a failed spawn rejects — `explorer.exe` can exit
//! with code 1 even on success).
//!
//! `launchFileManager`'s spawn is translated with `std::process`:
//! the child is started detached (its own process group, so it
//! outlives this process) with its stdio ignored, and never
//! waited on (`unref`); only a failed spawn rejects. The
//! platform map, the WSL path translation, the two command
//! builders and the loopback classifier are below too.

pub const MODULE: &str = "lib/open-in-file-manager.ts";

/// The three platform → command pairs, in the map's own order.
pub const FILE_MANAGER_WIN32: &str = "explorer.exe";
pub const FILE_MANAGER_DARWIN: &str = "open";
pub const FILE_MANAGER_LINUX: &str = "xdg-open";
/// The reveal flags.
pub const REVEAL_FLAG_DARWIN: &str = "-R";
pub const REVEAL_FLAG_WIN32: &str = "/select,";
/// The WSL mount prefix and the UNC share it falls back to.
pub const WSL_MOUNT_PREFIX: &str = "/mnt/";
pub const WSL_UNC_PREFIX: &str = "\\\\wsl$\\";
/// The environment variable naming the WSL distro.
pub const WSL_DISTRO_ENV: &str = "WSL_DISTRO_NAME";
/// The unsupported-platform rejection.
pub const UNSUPPORTED_PLATFORM_PREFIX: &str = "Unsupported platform: ";

/// A file manager command and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileManagerCommand {
    pub command: String,
    pub args: Vec<String>,
}

/// `isFileManagerSupported(platform)`.
pub fn is_file_manager_supported(platform: &str) -> bool {
    matches!(platform, "win32" | "darwin" | "linux")
}

/// `wslDistroName(env)`: the trimmed value or `""`.
pub fn wsl_distro_name(env_value: Option<&str>) -> String {
    env_value.map(|value| value.trim().to_string()).unwrap_or_default()
}

/// `fileManagerPlatform(platform, env)`.
pub fn file_manager_platform(platform: &str, env_value: Option<&str>) -> String {
    if platform == "linux" && !wsl_distro_name(env_value).is_empty() {
        "win32".to_string()
    } else {
        platform.to_string()
    }
}

/// `windowsPathForWsl(posixPath, distro)`: `/mnt/<letter>[/rest]` becomes
/// `<LETTER>:\rest` (with `/` → `\`), anything else `\\wsl$\<distro>` plus
/// the path. Trailing slashes are trimmed first; an all-slashes path is `/`.
pub fn windows_path_for_wsl(posix_path: &str, distro: &str) -> String {
    let trimmed_raw = posix_path.trim_end_matches('/');
    let trimmed = if trimmed_raw.is_empty() { "/" } else { trimmed_raw };
    if let Some(rest) = trimmed.strip_prefix("/mnt/") {
        let mut chars = rest.chars();
        if let Some(letter) = chars.next() {
            if letter.is_ascii_alphabetic() {
                let after = chars.as_str();
                // `/mnt/c` (no rest) or `/mnt/c/...`; `/mnt/cx` is not a mount.
                if after.is_empty() {
                    return format!("{}:\\", letter.to_ascii_uppercase());
                }
                if let Some(rest_of_path) = after.strip_prefix('/') {
                    return format!(
                        "{}:\\{}",
                        letter.to_ascii_uppercase(),
                        rest_of_path.replace('/', "\\")
                    );
                }
            }
        }
    }
    let suffix = if trimmed == "/" {
        "\\".to_string()
    } else {
        trimmed.replace('/', "\\")
    };
    format!("{WSL_UNC_PREFIX}{distro}{suffix}")
}

/// `fileManagerCommand(platform, target)`: the platform's command with the
/// target as its only argument, or null when the platform has no command.
pub fn file_manager_command(platform: &str, target: &str) -> Option<FileManagerCommand> {
    let command = match platform {
        "win32" => FILE_MANAGER_WIN32,
        "darwin" => FILE_MANAGER_DARWIN,
        "linux" => FILE_MANAGER_LINUX,
        _ => return None,
    };
    Some(FileManagerCommand {
        command: command.to_string(),
        args: vec![target.to_string()],
    })
}

/// `fileManagerRevealCommand(platform, target)`: the entry selected in its
/// folder. Linux opens the folder that holds it (`posix.dirname`).
pub fn file_manager_reveal_command(platform: &str, target: &str) -> Option<FileManagerCommand> {
    match platform {
        "darwin" => Some(FileManagerCommand {
            command: FILE_MANAGER_DARWIN.to_string(),
            args: vec![REVEAL_FLAG_DARWIN.to_string(), target.to_string()],
        }),
        "win32" => Some(FileManagerCommand {
            command: FILE_MANAGER_WIN32.to_string(),
            // `/select,` then the path as its own argument: quoted when it has
            // spaces, which Explorer reads there.
            args: vec![REVEAL_FLAG_WIN32.to_string(), target.to_string()],
        }),
        "linux" => Some(FileManagerCommand {
            command: FILE_MANAGER_LINUX.to_string(),
            args: vec![posix_dirname(target)],
        }),
        _ => None,
    }
}

/// `posix.dirname(target)` for the linux reveal: everything before the last
/// `/`, `/` when there is none, and `/` for a bare `/`.
pub fn posix_dirname(target: &str) -> String {
    match target.rfind('/') {
        None => ".".to_string(),
        Some(0) => "/".to_string(),
        Some(index) => target[..index].to_string(),
    }
}

/// `isLoopbackHost(host)`: a missing header is remote. A bracketed host is
/// unwrapped up to the `]`; otherwise the part before the first `:` is the
/// name. `localhost`, `*.localhost`, `::1` and a `127.*` IPv4 address are
/// loopback.
pub fn is_loopback_host(host: Option<&str>, is_ipv4: impl Fn(&str) -> bool) -> bool {
    let Some(host) = host else {
        return false;
    };
    let normalized = host.trim().to_lowercase();
    let name: String = if normalized.starts_with('[') {
        match normalized.find(']') {
            Some(closing) => normalized[1..closing].to_string(),
            None => normalized.split(':').next().unwrap_or("").to_string(),
        }
    } else {
        normalized.split(':').next().unwrap_or("").to_string()
    };
    if name == "localhost" || name.ends_with(".localhost") {
        return true;
    }
    if name == "::1" {
        return true;
    }
    is_ipv4(&name) && name.starts_with("127.")
}

/// The plan `launchFileManager` builds: which spec to spawn, or the rejection
/// for an unsupported platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchPlan {
    Spawn(FileManagerCommand),
    Unsupported(String),
}

/// `launchFileManager(command)`: spawn the file manager detached
/// with its stdio ignored, and leave it running (`unref`). Only a
/// failed spawn rejects — `explorer.exe` can exit with code 1 even
/// on success, so the exit status is never read.
pub fn launch_file_manager(command: &FileManagerCommand) -> Result<(), String> {
    let mut process = std::process::Command::new(&command.command);
    process.args(&command.args);
    process
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // `detached: true`: the child gets its own process group, so it
    // survives this process.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        process.process_group(0);
    }
    match process.spawn() {
        Ok(child) => {
            // `unref()`: never waited on.
            drop(child);
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

/// `launchFileManager`'s body before the spawn: a WSL distro builds the win32
/// spec from the translated path, otherwise the platform's own spec.
pub fn launch_file_manager_plan(
    target: &str,
    platform: &str,
    env_value: Option<&str>,
    reveal: bool,
) -> LaunchPlan {
    let distro = if platform == "linux" {
        wsl_distro_name(env_value)
    } else {
        String::new()
    };
    let build = |plat: &str, path: &str| -> Option<FileManagerCommand> {
        if reveal {
            file_manager_reveal_command(plat, path)
        } else {
            file_manager_command(plat, path)
        }
    };
    let spec = if !distro.is_empty() {
        build("win32", &windows_path_for_wsl(target, &distro))
    } else {
        build(platform, target)
    };
    match spec {
        Some(command) => LaunchPlan::Spawn(command),
        None => LaunchPlan::Unsupported(format!("{UNSUPPORTED_PLATFORM_PREFIX}{platform}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_platform_map_matches_source() {
        assert!(is_file_manager_supported("win32"));
        assert!(is_file_manager_supported("darwin"));
        assert!(is_file_manager_supported("linux"));
        assert!(!is_file_manager_supported("freebsd"));
        assert_eq!(FILE_MANAGER_WIN32, "explorer.exe");
        assert_eq!(FILE_MANAGER_DARWIN, "open");
        assert_eq!(FILE_MANAGER_LINUX, "xdg-open");
        assert_eq!(REVEAL_FLAG_DARWIN, "-R");
        assert_eq!(REVEAL_FLAG_WIN32, "/select,");
        assert_eq!(WSL_DISTRO_ENV, "WSL_DISTRO_NAME");
        assert_eq!(UNSUPPORTED_PLATFORM_PREFIX, "Unsupported platform: ");
    }

    #[test]
    fn wsl_is_detected_by_its_distro_name() {
        assert_eq!(wsl_distro_name(Some("  Ubuntu ")), "Ubuntu");
        assert_eq!(wsl_distro_name(Some("   ")), "");
        assert_eq!(wsl_distro_name(None), "");
        assert_eq!(file_manager_platform("linux", Some("Ubuntu")), "win32");
        assert_eq!(file_manager_platform("linux", None), "linux");
        // A distro on another platform does not change it.
        assert_eq!(file_manager_platform("darwin", Some("Ubuntu")), "darwin");
    }

    #[test]
    fn the_wsl_path_translation_matches_source() {
        assert_eq!(windows_path_for_wsl("/mnt/c/dev", "Ubuntu"), "C:\\dev");
        assert_eq!(windows_path_for_wsl("/mnt/c", "Ubuntu"), "C:\\");
        assert_eq!(windows_path_for_wsl("/mnt/c/", "Ubuntu"), "C:\\");
        assert_eq!(windows_path_for_wsl("/home/me/x", "Ubuntu"), "\\\\wsl$\\Ubuntu\\home\\me\\x");
        assert_eq!(windows_path_for_wsl("/", "Ubuntu"), "\\\\wsl$\\Ubuntu\\");
        // A directory whose name merely starts with the drive letter is not a mount.
        assert_eq!(windows_path_for_wsl("/mnt/cx/y", "Ubuntu"), "\\\\wsl$\\Ubuntu\\mnt\\cx\\y");
    }

    #[test]
    fn the_commands_match_source() {
        assert_eq!(
            file_manager_command("darwin", "/repo"),
            Some(FileManagerCommand {
                command: "open".into(),
                args: vec!["/repo".into()]
            })
        );
        assert_eq!(
            file_manager_command("linux", "/repo"),
            Some(FileManagerCommand {
                command: "xdg-open".into(),
                args: vec!["/repo".into()]
            })
        );
        assert!(file_manager_command("win32", "C:\\repo").is_some());
        assert!(file_manager_command("freebsd", "/repo").is_none());
    }

    #[test]
    fn the_reveal_commands_match_source() {
        assert_eq!(
            file_manager_reveal_command("darwin", "/repo/a file.txt"),
            Some(FileManagerCommand {
                command: "open".into(),
                args: vec!["-R".into(), "/repo/a file.txt".into()]
            })
        );
        // The path is its own argument, never inside `/select,"…"`.
        assert_eq!(
            file_manager_reveal_command("win32", "C:\\repo\\a file.txt"),
            Some(FileManagerCommand {
                command: "explorer.exe".into(),
                args: vec!["/select,".into(), "C:\\repo\\a file.txt".into()]
            })
        );
        // Linux opens the folder that holds it.
        assert_eq!(
            file_manager_reveal_command("linux", "/repo/a file.txt"),
            Some(FileManagerCommand {
                command: "xdg-open".into(),
                args: vec!["/repo".into()]
            })
        );
        assert!(file_manager_reveal_command("freebsd", "/repo/x").is_none());
        assert_eq!(posix_dirname("/repo/x"), "/repo");
        assert_eq!(posix_dirname("/x"), "/");
        assert_eq!(posix_dirname("x"), ".");
        assert_eq!(posix_dirname("/"), "/");
    }

    #[test]
    fn the_loopback_classifier_matches_source() {
        let ipv4 = |name: &str| name.split('.').count() == 4 && name.split('.').all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()));
        assert!(is_loopback_host(Some("localhost"), ipv4));
        assert!(is_loopback_host(Some("LOCALHOST:3000"), ipv4));
        assert!(is_loopback_host(Some("app.localhost"), ipv4));
        assert!(is_loopback_host(Some("127.0.0.1:3000"), ipv4));
        assert!(is_loopback_host(Some("127.0.0.1"), ipv4));
        assert!(is_loopback_host(Some("[::1]:3000"), ipv4));
        assert!(is_loopback_host(Some("  localhost  "), ipv4));
        // A LAN address and a missing header are remote.
        assert!(!is_loopback_host(Some("192.168.1.5:3000"), ipv4));
        assert!(!is_loopback_host(Some("example.com"), ipv4));
        assert!(!is_loopback_host(None, ipv4));
        assert!(!is_loopback_host(Some(""), ipv4));
        // A 127-prefixed name that is not an address is not loopback.
        assert!(!is_loopback_host(Some("127.localhost.example"), ipv4));
    }

    #[test]
    fn the_launch_plan_matches_source() {
        // WSL builds the Windows spec from the translated path.
        assert_eq!(
            launch_file_manager_plan("/home/me/proj", "linux", Some("Ubuntu"), false),
            LaunchPlan::Spawn(FileManagerCommand {
                command: "explorer.exe".into(),
                args: vec!["\\\\wsl$\\Ubuntu\\home\\me\\proj".into()]
            })
        );
        // Revealing inside WSL uses the same Windows spec.
        assert_eq!(
            launch_file_manager_plan("/home/me/proj/a.txt", "linux", Some("Ubuntu"), true),
            LaunchPlan::Spawn(FileManagerCommand {
                command: "explorer.exe".into(),
                args: vec!["/select,".into(), "\\\\wsl$\\Ubuntu\\home\\me\\proj\\a.txt".into()]
            })
        );
        // A plain Linux gives xdg-open with the untouched path.
        assert_eq!(
            launch_file_manager_plan("/home/me/proj", "linux", None, false),
            LaunchPlan::Spawn(FileManagerCommand {
                command: "xdg-open".into(),
                args: vec!["/home/me/proj".into()]
            })
        );
        // An unsupported platform is rejected with its name.
        assert_eq!(
            launch_file_manager_plan("/home/me", "freebsd", None, false),
            LaunchPlan::Unsupported("Unsupported platform: freebsd".into())
        );
    }
}

#[cfg(test)]
mod open_in_file_manager_depth_tests {
    use super::*;

    #[test]
    fn a_launchable_command_returns_ok_without_waiting() {
        // `true` exits at once; the spawn still answers Ok and
        // the exit status is never read.
        let command = FileManagerCommand {
            command: "true".into(),
            args: vec![],
        };
        assert_eq!(launch_file_manager(&command), Ok(()));
    }

    #[test]
    fn a_missing_command_rejects_with_the_spawn_error() {
        let command = FileManagerCommand {
            command: "definitely-not-a-file-manager".into(),
            args: vec!["/repo".into()],
        };
        let error = launch_file_manager(&command).unwrap_err();
        assert!(!error.is_empty());
    }

    #[test]
    fn the_plan_feeds_the_spawn() {
        // A Linux plan without a WSL distro spawns xdg-open with
        // the target as its own argument.
        let plan = launch_file_manager_plan("/repo/a.txt", "linux", None, false);
        let LaunchPlan::Spawn(command) = plan else {
            panic!("expected a spawn plan");
        };
        assert_eq!(command.command, FILE_MANAGER_LINUX);
        assert_eq!(command.args, vec!["/repo/a.txt".to_string()]);
    }
}
