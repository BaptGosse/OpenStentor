//! The secret that network clients must present.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::{paths, platform};

pub const FILE: &str = "api-token";

pub fn path() -> std::path::PathBuf {
    paths::config_dir().join(FILE)
}

/// 32 random bytes as hexadecimal, from the system's random source.
fn generate() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    platform::random(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Reads the token, creating it (readable by the user only) when there is none.
pub fn load_or_create(path: &Path) -> io::Result<String> {
    if let Ok(text) = fs::read_to_string(path) {
        let token = text.trim();
        if token.len() >= 32 {
            return Ok(token.to_string());
        }
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let token = generate()?;
    let _ = fs::remove_file(path);
    let mut file = platform::create_private(path)?;
    file.write_all(token.as_bytes())?;
    file.write_all(b"\n")?;
    Ok(token)
}

/// Replaces the token with a new one, readable by the user only. Clients that hold the old one
/// are refused from then on.
pub fn regenerate(path: &Path) -> io::Result<String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let token = generate()?;
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut file = platform::create_private(path)?;
    file.write_all(token.as_bytes())?;
    file.write_all(b"\n")?;
    Ok(token)
}

/// Compares two secrets without stopping at the first difference.
pub fn equal(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= usize::from(a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(1));
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).expect("metadata").permissions().mode() & 0o777
    }

    #[test]
    fn the_token_is_created_once_and_private() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("cfg").join(FILE);
        let first = load_or_create(&path).expect("create");
        assert_eq!(first.len(), 64);
        assert_eq!(load_or_create(&path).expect("read"), first);
        #[cfg(unix)]
        assert_eq!(mode(&path), 0o600);
    }

    #[test]
    fn a_regenerated_token_replaces_the_old_one() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(FILE);
        let first = load_or_create(&path).expect("create");
        let second = regenerate(&path).expect("regenerate");
        assert_ne!(first, second);
        assert_eq!(load_or_create(&path).expect("read"), second);
        #[cfg(unix)]
        assert_eq!(mode(&path), 0o600);
    }

    #[test]
    fn secrets_compare_exactly() {
        assert!(equal("abc", "abc"));
        assert!(!equal("abc", "abd"));
        assert!(!equal("abc", "abcd"));
        assert!(!equal("", "a"));
    }
}
