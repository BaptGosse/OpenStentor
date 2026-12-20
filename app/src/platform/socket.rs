//! The private channel on Unix: a socket file that only the user can reach.

use std::fs;
use std::io;
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::api::socket::BindError;
use crate::paths;

pub type Listener = UnixListener;
pub type Stream = UnixStream;

/// Where the channel named `name` lives.
pub fn address(name: &str) -> PathBuf {
    let file = format!("{name}.sock");
    match std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        Some(dir) => dir.join(file),
        None => paths::cache_dir().join(file),
    }
}

fn my_uid() -> u32 {
    rustix::process::getuid().as_raw()
}

/// Creates the listening socket, replacing one left behind by a crashed run.
pub fn bind(path: &Path) -> Result<Listener, BindError> {
    if let Some(dir) = path.parent() {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    if let Ok(meta) = fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(BindError::Io(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} exists and is not a socket", path.display()),
            )));
        }
        if meta.uid() != my_uid() {
            return Err(BindError::Io(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} belongs to another user", path.display()),
            )));
        }
        match UnixStream::connect(path) {
            Ok(_) => return Err(BindError::AlreadyRunning),
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                fs::remove_file(path)?;
            }
            Err(e) => return Err(BindError::Io(e)),
        }
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

pub fn accept(listener: &Listener) -> io::Result<Stream> {
    listener.accept().map(|(stream, _)| stream)
}

/// Whether the other end belongs to the user who runs the application.
pub fn same_user(stream: &Stream) -> bool {
    super::peer_uid(stream).is_some_and(|uid| uid == my_uid())
}

pub fn limit_writes(stream: &Stream, timeout: Duration) -> io::Result<()> {
    stream.set_write_timeout(Some(timeout))
}

/// Ends the connection, which wakes a thread that is reading it.
pub fn hang_up(stream: &Stream) {
    let _ = stream.shutdown(Shutdown::Both);
}

/// Nothing to say: the other side sees the end of the connection as soon as this one is dropped.
pub fn take_leave(_stream: &Stream) {}

/// Removes what [`bind`] left on the disk.
pub fn remove(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_socket_is_not_replaced_and_a_stale_one_is() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("run").join("test.sock");
        let first = bind(&path).expect("bind");
        let mode = fs::metadata(&path).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(matches!(bind(&path), Err(BindError::AlreadyRunning)));
        drop(first);
        assert!(path.exists());
        assert!(bind(&path).is_ok());
    }

    #[test]
    fn something_that_is_not_a_socket_is_left_alone() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("file.sock");
        fs::write(&path, "data").expect("write");
        assert!(matches!(bind(&path), Err(BindError::Io(_))));
        assert_eq!(fs::read_to_string(&path).expect("read"), "data");
    }

    #[test]
    fn both_ends_of_our_own_socket_belong_to_us() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("peer.sock");
        let listener = bind(&path).expect("bind");
        let _client = UnixStream::connect(&path).expect("connect");
        assert!(same_user(&accept(&listener).expect("accept")));
    }
}
