//! Clipboard writes through arboard (X11/Wayland/macOS/Windows),
//! replacing the per-call-site xclip spawns. Falls back to xclip when
//! arboard cannot reach a display server.

pub fn copy_text(text: String) {
    std::thread::spawn(move || {
        if let Ok(mut board) = arboard::Clipboard::new() {
            if board.set_text(text.clone()).is_ok() {
                // X11 selection ownership dies with the process;
                // arboard keeps it while this thread sleeps briefly
                // is not enough, so also hand off to xclip when present.
                if !xclip(&text) {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
                return;
            }
        }
        let _ = xclip(&text);
    });
}

fn xclip(text: &str) -> bool {
    use std::io::Write;
    let Ok(mut child) = std::process::Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(std::process::Stdio::piped())
        .spawn()
    else {
        return false;
    };
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}
