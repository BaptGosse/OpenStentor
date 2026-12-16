//! Shared by every Unix system.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Creates a file that only the user can read; fails when it exists.
pub fn create_private(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
}

pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    File::open("/dev/urandom")?.read_exact(bytes)
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Starts `program` on `target` and reaps it when it ends.
pub fn launch(program: &str, target: &OsStr) -> io::Result<()> {
    let mut child = Command::new(program).arg(target).stdin(Stdio::null()).stdout(Stdio::null()).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// The text a program prints, without its last line break.
pub fn answer(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Writes `text` to `file` through a temporary file, or removes the file when there is none.
pub fn put_or_remove(file: &Path, text: Option<&str>) -> io::Result<()> {
    match text {
        Some(text) => {
            if let Some(dir) = file.parent() {
                fs::create_dir_all(dir)?;
            }
            let partial = file.with_extension("new");
            fs::write(&partial, text)?;
            fs::rename(&partial, file)
        }
        None => match fs::remove_file(file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}

/// The window cannot open: the message of the terminal is all there is.
pub fn report_failure(_message: &str) {}
