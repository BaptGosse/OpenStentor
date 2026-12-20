use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::platform;
use crate::portable;

const APP: &str = "openstentor";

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
    let dir = base.join(APP);
    if demo { dir.join("demo") } else { dir }
}

/// Folder name of the application before it was renamed.
const FORMER_NAME: &str = "opencaster";

/// Copies the shows, settings and state kept under the former name into the folders of today, the
/// first time only. The former folders are left as they are. Returns what could not be copied.
pub fn adopt_former_folders() -> Vec<String> {
    if is_demo() || portable::root().is_some() {
        return Vec::new();
    }
    [data_dir(), config_dir(), state_dir()]
        .iter()
        .filter_map(|dir| adopt(dir).err().map(|e| format!("{}: {e}", dir.display())))
        .collect()
}

/// In an MSIX package the data lives in Documents: copies once what the MSI or the archive kept
/// in the roaming AppData folder, which the package can read but never writes. The earlier folder
/// is left as it is. Returns what could not be copied.
#[cfg(windows)]
pub fn adopt_unpackaged_data() -> Vec<String> {
    if is_demo() || portable::root().is_some() || !platform::packaged() {
        return Vec::new();
    }
    let (dir, earlier) = (data_dir(), platform::unpackaged_data().join(APP));
    if dir.exists() || !earlier.is_dir() {
        return Vec::new();
    }
    let partial = dir.with_extension("partial");
    let copied = copy_folder(&earlier, &partial).and_then(|()| std::fs::rename(&partial, &dir));
    copied.err().map(|e| format!("{}: {e}", dir.display())).into_iter().collect()
}

#[cfg(not(windows))]
pub fn adopt_unpackaged_data() -> Vec<String> {
    Vec::new()
}

fn adopt(dir: &Path) -> io::Result<()> {
    let former = dir.with_file_name(FORMER_NAME);
    if dir.exists() || !former.is_dir() {
        return Ok(());
    }
    let partial = dir.with_extension("partial");
    copy_folder(&former, &partial)?;
    std::fs::rename(&partial, dir)
}

/// Copies files and folders, with their dates; links and special files are left out.
fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    std::fs::set_permissions(to, std::fs::metadata(from)?.permissions())?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (kind, target) = (entry.file_type()?, to.join(entry.file_name()));
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), &target)?;
            if let (Ok(date), Ok(file)) = (
                entry.metadata().and_then(|m| m.modified()),
                std::fs::File::options().write(true).open(&target),
            ) {
                let _ = file.set_modified(date);
            }
        }
    }
    Ok(())
}

/// A folder of the portable mode: `name` inside the folder beside the program, and its `demo`
/// subfolder in demo mode.
fn inside(root: &Path, name: &str, demo: bool) -> PathBuf {
    let dir = root.join(name);
    if demo { dir.join("demo") } else { dir }
}

/// The folder of kind `name`: inside the portable folder when that mode is on, else the application
/// folder inside `usual`.
fn place(name: &str, usual: impl FnOnce() -> PathBuf) -> PathBuf {
    match portable::root() {
        Some(root) => inside(root, name, is_demo()),
        None => scoped(usual(), is_demo()),
    }
}

/// Per-user data folder: `$XDG_DATA_HOME/openstentor` on Linux, the platform equivalent elsewhere;
/// `data` in the portable folder.
pub fn data_dir() -> PathBuf {
    place("data", || platform::bases().data)
}

/// Per-user cache folder: `$XDG_CACHE_HOME/openstentor` on Linux, the platform equivalent elsewhere;
/// `cache` in the portable folder.
pub fn cache_dir() -> PathBuf {
    place("cache", || platform::bases().cache)
}

/// Per-user settings folder: `$XDG_CONFIG_HOME/openstentor` on Linux, the platform equivalent elsewhere;
/// `config` in the portable folder.
pub fn config_dir() -> PathBuf {
    place("config", || platform::bases().config)
}

/// Per-user state folder (what to remember between runs, not user data): `$XDG_STATE_HOME/openstentor`
/// on Linux, the platform equivalent elsewhere; `state` in the portable folder.
pub fn state_dir() -> PathBuf {
    place("state", || platform::bases().state)
}

/// Where the files the user keeps go in the portable mode (recordings, pad sounds), `name` inside
/// the portable folder; nothing when that mode is off.
pub fn portable_files(name: &str) -> Option<PathBuf> {
    portable::root().map(|root| root.join(name))
}

/// Where shows are saved. `OPENSTENTOR_SHOWS_DIR` overrides it.
pub fn shows_dir() -> PathBuf {
    env::var_os("OPENSTENTOR_SHOWS_DIR").map(PathBuf::from).unwrap_or_else(|| data_dir().join("shows"))
}

/// The notices of the third-party code in this program, where its package put them.
pub fn notices() -> Option<PathBuf> {
    let program = env::current_exe().ok()?;
    let folder = program.parent()?;
    let above = folder.parent()?;
    [above.join("share/licenses").join(APP), above.join("Resources"), folder.into(), above.into()]
        .into_iter()
        .map(|place| place.join("THIRD-PARTY-NOTICES.txt"))
        .find(|file| file.is_file())
}

/// The folder in `text`, the content of `user-dirs.dirs`, that is named `XDG_DOWNLOAD_DIR`.
fn download_line(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text.lines().find_map(|l| l.trim().strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let value = value.trim().trim_matches('"');
    match value.strip_prefix("$HOME") {
        Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(value)).filter(|p| p.is_absolute()),
    }
}

/// The Downloads folder of the person: the one the desktop names on Linux, else `Downloads` in
/// the home folder.
pub fn downloads_dir() -> Option<PathBuf> {
    let home = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from)?;
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".config"));
    std::fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|text| download_line(&text, &home))
        .or_else(|| Some(home.join("Downloads")))
}

/// Opens a folder in the file manager, creating it first if needed.
pub fn open_folder(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    platform::open(dir.as_os_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn the_downloads_folder_is_read_from_the_desktop_settings() {
        let home = Path::new("/home/ana");
        let dirs = "XDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"$HOME/Téléchargements\"\n";
        assert_eq!(download_line(dirs, home), Some(PathBuf::from("/home/ana/Téléchargements")));
        assert_eq!(download_line("XDG_DOWNLOAD_DIR=\"/data/dl\"\n", home), Some(PathBuf::from("/data/dl")));
        assert_eq!(download_line("XDG_DOWNLOAD_DIR=\"dl\"\n", home), None);
        assert_eq!(download_line("", home), None);
    }

    #[test]
    fn demo_folders_are_apart_from_the_real_ones() {
        let base = PathBuf::from("/x/.local/share");
        assert_eq!(scoped(base.clone(), false), PathBuf::from("/x/.local/share/openstentor"));
        assert_eq!(scoped(base, true), PathBuf::from("/x/.local/share/openstentor/demo"));
    }

    #[test]
    fn portable_folders_are_named_after_their_use_and_demo_stays_apart() {
        let root = Path::new("/usb/OpenStentor-data");
        assert_eq!(inside(root, "config", false), PathBuf::from("/usb/OpenStentor-data/config"));
        assert_eq!(inside(root, "config", true), PathBuf::from("/usb/OpenStentor-data/config/demo"));
    }

    #[test]
    fn folders_of_the_former_name_are_copied_once_and_left_in_place() {
        let root = tempfile::tempdir().expect("temp dir");
        let (former, dir) = (root.path().join(FORMER_NAME), root.path().join("openstentor"));
        std::fs::create_dir_all(former.join("shows/backups")).expect("folders");
        std::fs::write(former.join("shows/a.json"), "a").expect("show");
        std::fs::write(former.join("shows/backups/b.json"), "b").expect("backup");
        adopt(&dir).expect("adopt");
        assert_eq!(std::fs::read_to_string(dir.join("shows/backups/b.json")).expect("copy"), "b");
        assert_eq!(std::fs::read_to_string(former.join("shows/a.json")).expect("original"), "a");
        let date = |p: &Path| std::fs::metadata(p).expect("metadata").modified().expect("date");
        assert_eq!(date(&dir.join("shows/a.json")), date(&former.join("shows/a.json")));
        std::fs::write(former.join("shows/a.json"), "changed later").expect("change");
        adopt(&dir).expect("again");
        assert_eq!(std::fs::read_to_string(dir.join("shows/a.json")).expect("kept"), "a");
    }

    #[test]
    fn without_a_former_folder_nothing_is_created() {
        let root = tempfile::tempdir().expect("temp dir");
        adopt(&root.path().join("openstentor")).expect("nothing to do");
        assert_eq!(std::fs::read_dir(root.path()).expect("list").count(), 0);
    }
}
