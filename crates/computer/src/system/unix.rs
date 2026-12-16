use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// True for a file this user could run.
pub fn is_executable(path: &Path) -> bool {
    path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
