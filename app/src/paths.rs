use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

static DEMO: AtomicBool = AtomicBool::new(false);

/// Makes every folder of the application a `demo` subfolder of its usual place, so that a
/// demonstration never reads or changes real shows, backups or settings.
pub fn set_demo(on: bool) {
    DEMO.store(on, Ordering::Relaxed);
}

pub fn is_demo() -> bool {
    DEMO.load(Ordering::Relaxed)
}

/// The application folder inside `base`, and its `demo` subfolder in demo mode.
pub fn scoped(base: PathBuf, demo: bool) -> PathBuf {
    let dir = base.join("opencaster");
    if demo { dir.join("demo") } else { dir }
}

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(env::temp_dir)
}

/// Per-user data folder: `$XDG_DATA_HOME/opencaster` on Linux, the platform equivalent elsewhere.
pub fn data_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".local/share"))
    };
    scoped(base, is_demo())
}

/// Per-user cache folder: `$XDG_CACHE_HOME/opencaster` on Linux, the platform equivalent elsewhere.
pub fn cache_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Caches")
    } else {
        env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".cache"))
    };
    scoped(base, is_demo())
}

/// Per-user settings folder: `$XDG_CONFIG_HOME/opencaster` on Linux, the platform equivalent elsewhere.
pub fn config_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".config"))
    };
    scoped(base, is_demo())
}

/// Per-user state folder (what to remember between runs, not user data): `$XDG_STATE_HOME/opencaster`
/// on Linux, the platform equivalent elsewhere.
pub fn state_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".local/state"))
    };
    scoped(base, is_demo())
}

/// Where shows are saved. `OPENCASTER_SHOWS_DIR` overrides it.
pub fn shows_dir() -> PathBuf {
    env::var_os("OPENCASTER_SHOWS_DIR").map(PathBuf::from).unwrap_or_else(|| data_dir().join("shows"))
}

/// Opens a folder in the file manager, creating it first if needed.
pub fn open_folder(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(opener).arg(dir).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_folders_are_apart_from_the_real_ones() {
        let base = PathBuf::from("/x/.local/share");
        assert_eq!(scoped(base.clone(), false), PathBuf::from("/x/.local/share/opencaster"));
        assert_eq!(scoped(base, true), PathBuf::from("/x/.local/share/opencaster/demo"));
    }
}
