//! Shared by every Unix system.

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Bytes available to a regular user on the filesystem holding `path`.
pub fn free_space(path: &Path) -> Option<u64> {
    let stat = rustix::fs::statvfs(path).ok()?;
    stat.f_bavail.checked_mul(stat.f_frsize)
}

/// Tells the volume mounted at `root` from another one mounted there later.
pub fn volume_mark(root: &Path) -> io::Result<u64> {
    std::fs::metadata(root).map(|m| m.dev())
}
