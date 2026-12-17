//! Notifications on macOS, through `osascript`, which every Mac has. The text is given as arguments
//! of a script, never written into it. The notification carries the name of the Script Editor and
//! has no button.

use std::process::{Command, Stdio};

use crate::platform::Toast;

const SCRIPT: [&str; 3] =
    ["on run argv", "display notification (item 2 of argv) with title (item 1 of argv)", "end run"];

pub fn available() -> bool {
    std::path::Path::new("/usr/bin/osascript").is_file()
}

pub fn send(toast: Toast, _on_button: Box<dyn FnOnce() + Send>) -> Result<(), String> {
    let mut command = Command::new("/usr/bin/osascript");
    for line in SCRIPT {
        command.arg("-e").arg(line);
    }
    let mut child = command
        .arg("--")
        .arg(&toast.title)
        .arg(&toast.body)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
