//! The portable mode: everything the program writes goes to one folder beside it.
//!
//! The mode is on when the name of the program ends in `-portable.exe`, whatever the case, or when
//! a folder called `OpenStentor-data` stands beside the program. On Windows the command line
//! program in `bin` follows the folder beside `OpenStentor.exe`, so that both share one place.
//! A package of a system (AppImage, application bundle) keeps its own rules and is never portable.
//!
//! When that folder cannot be written (read-only drive, Program Files) the program says so and
//! goes on with the usual folders of the user.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use openstentor_i18n::tr;

/// Name of the folder that holds everything, beside the program.
pub const FOLDER: &str = "OpenStentor-data";

/// Ending of the name of the program that asks for the mode by itself.
const SUFFIX: &str = "-portable.exe";

/// Where the program keeps what it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The usual folders of the user.
    Usual,
    /// The folder beside the program, which can be written.
    Portable(PathBuf),
    /// The mode was asked for, but the folder cannot be written: the usual folders are used.
    Refused { folder: PathBuf, reason: String },
}

static MODE: OnceLock<Mode> = OnceLock::new();

/// The mode of this run, found the first time it is asked.
pub fn mode() -> &'static Mode {
    MODE.get_or_init(detect)
}

/// The folder of the portable mode, when it is on and can be written.
pub fn root() -> Option<&'static Path> {
    match mode() {
        Mode::Portable(folder) => Some(folder),
        _ => None,
    }
}

/// Whether `error`, met while reading a file, means that there is no such file. While the drive of the
/// portable folder is out, what it holds is not known: a file taken for missing then would be written
/// over once the drive is back.
pub fn is_missing(error: &io::Error) -> bool {
    missing(error, root())
}

fn missing(error: &io::Error, root: Option<&Path>) -> bool {
    error.kind() == io::ErrorKind::NotFound && root.is_none_or(Path::is_dir)
}

/// What the settings say of the mode, nothing when it is off.
pub fn note() -> String {
    match mode() {
        Mode::Usual => String::new(),
        Mode::Portable(_) => tr!(
            "Everything OpenStentor writes is kept in this folder, beside the program: nothing goes in the folders or the registry of your account."
        ),
        Mode::Refused { .. } => refusal().unwrap_or_default(),
    }
}

/// The sentence to show when the folder beside the program could not be used.
pub fn refusal() -> Option<String> {
    match mode() {
        Mode::Refused { folder, reason } => Some(tr!(
            "OpenStentor cannot write in {folder} ({reason}), so it keeps its files in the usual folders of your account.",
            folder = folder.display(),
            reason = reason
        )),
        _ => None,
    }
}

fn detect() -> Mode {
    if cfg!(target_os = "macos") || env::var_os("APPIMAGE").is_some() {
        return Mode::Usual;
    }
    match env::current_exe() {
        Ok(program) => decide(&program, cfg!(windows), Path::is_dir, usable),
        Err(_) => Mode::Usual,
    }
}

/// Whether the name of the program asks for the portable mode.
fn named_portable(program: &Path) -> bool {
    program
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.len() >= SUFFIX.len() && name.to_lowercase().ends_with(SUFFIX))
}

/// The places where `OpenStentor-data` may stand for this program: beside it, and beside the
/// program of the folder above when it sits in a `bin` folder and `above` allows it.
fn candidates(program: &Path, above: bool) -> Vec<PathBuf> {
    let Some(folder) = program.parent() else { return Vec::new() };
    let mut places = vec![folder.join(FOLDER)];
    let in_bin = folder.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("bin"));
    if above
        && in_bin
        && let Some(up) = folder.parent()
    {
        places.push(up.join(FOLDER));
    }
    places
}

/// Chooses the mode for `program`. `is_folder` says whether a folder exists; `usable` tries to
/// make the folder and write in it.
fn decide(
    program: &Path,
    above: bool,
    is_folder: impl Fn(&Path) -> bool,
    usable: impl Fn(&Path) -> io::Result<()>,
) -> Mode {
    let places = candidates(program, above);
    let wanted = match places.iter().find(|place| is_folder(place)) {
        Some(place) => place.clone(),
        None if named_portable(program) => match places.first() {
            Some(place) => place.clone(),
            None => return Mode::Usual,
        },
        None => return Mode::Usual,
    };
    match usable(&wanted) {
        Ok(()) => Mode::Portable(wanted),
        Err(e) => Mode::Refused { folder: wanted, reason: e.to_string() },
    }
}

/// Makes the folder if needed and checks that a file can be created in it.
fn usable(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let probe = folder.join(".write-test");
    fs::OpenOptions::new().write(true).create(true).truncate(true).open(&probe)?;
    fs::remove_file(&probe)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nothing(_: &Path) -> bool {
        false
    }

    fn fine(_: &Path) -> io::Result<()> {
        Ok(())
    }

    #[test]
    fn the_name_of_the_program_asks_for_the_mode_in_any_case() {
        assert!(named_portable(Path::new(r"/tools/openstentor-0.4.0-windows-x86_64-portable.exe")));
        assert!(named_portable(Path::new("/x/OpenStentor-PORTABLE.EXE")));
        assert!(!named_portable(Path::new("/x/OpenStentor.exe")));
        assert!(!named_portable(Path::new("/x/openstentor-portable.exe.bak")));
        assert!(!named_portable(Path::new("/x/.exe")));
    }

    #[test]
    fn a_program_with_neither_the_name_nor_the_folder_is_not_portable() {
        let mode = decide(Path::new("/opt/openstentor/OpenStentor.exe"), true, nothing, fine);
        assert_eq!(mode, Mode::Usual);
    }

    #[test]
    fn the_name_alone_is_enough_and_the_folder_stands_beside_the_program() {
        let program = Path::new("/usb/openstentor-0.4.0-windows-x86_64-portable.exe");
        let mode = decide(program, true, nothing, fine);
        assert_eq!(mode, Mode::Portable(PathBuf::from("/usb/OpenStentor-data")));
    }

    #[test]
    fn an_existing_folder_is_enough_whatever_the_name() {
        let there = |p: &Path| p == Path::new("/usb/OpenStentor-data");
        let mode = decide(Path::new("/usb/OpenStentor.exe"), true, there, fine);
        assert_eq!(mode, Mode::Portable(PathBuf::from("/usb/OpenStentor-data")));
    }

    #[test]
    fn the_program_in_bin_follows_the_folder_of_the_program_above() {
        let there = |p: &Path| p == Path::new("/usb/OpenStentor-data");
        let program = Path::new("/usb/bin/openstentor.exe");
        let expected = Mode::Portable(PathBuf::from("/usb/OpenStentor-data"));
        assert_eq!(decide(program, true, there, fine), expected);
        assert_eq!(decide(program, false, there, fine), Mode::Usual);
    }

    #[test]
    fn a_place_that_cannot_be_written_is_said_and_the_usual_folders_stay() {
        let refuse = |_: &Path| Err(io::Error::new(io::ErrorKind::PermissionDenied, "read-only"));
        let mode = decide(Path::new("/usb/x-portable.exe"), true, nothing, refuse);
        let folder = PathBuf::from("/usb/OpenStentor-data");
        assert_eq!(mode, Mode::Refused { folder, reason: "read-only".into() });
    }

    #[test]
    fn a_file_is_only_missing_while_the_portable_folder_is_there() {
        let drive = tempfile::tempdir().expect("temp dir");
        let (there, out) = (drive.path().join(FOLDER), drive.path().join("unplugged").join(FOLDER));
        fs::create_dir_all(&there).expect("folder");
        let read = |root: &Path| fs::read_to_string(root.join("data/board.json")).expect_err("no such file");
        assert!(missing(&read(&there), Some(&there)));
        assert!(!missing(&read(&out), Some(&out)), "the drive is out: the file may be on it");
        assert!(missing(&read(&out), None), "the folders of the user do not come and go");
        let refused = io::Error::new(io::ErrorKind::PermissionDenied, "refused");
        assert!(!missing(&refused, Some(&there)) && !missing(&refused, None));
    }

    #[test]
    fn a_writable_folder_is_made_and_left_clean() {
        let root = tempfile::tempdir().expect("temp dir");
        let folder = root.path().join(FOLDER);
        usable(&folder).expect("usable");
        assert_eq!(fs::read_dir(&folder).expect("list").count(), 0);
    }
}
