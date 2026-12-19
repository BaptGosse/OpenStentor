//! Linux and the other systems that follow the freedesktop.org conventions: XDG folders, desktop
//! entries, the trash specification, and the helper programs of GNOME and KDE.

use openstentor_i18n::{tr, tr_noop};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use jiff::Zoned;
use openstentor_device::transfer::find_program;

use super::Bases;
use super::unix::{answer, home, launch, put_or_remove};
use crate::dialogs::{Request, Wanted};

const AUTOSTART_FILE: &str = "openstentor.desktop";

fn xdg(variable: &str, default: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(default))
}

pub fn bases() -> Bases {
    Bases {
        data: xdg("XDG_DATA_HOME", ".local/share"),
        cache: xdg("XDG_CACHE_HOME", ".cache"),
        config: xdg("XDG_CONFIG_HOME", ".config"),
        state: xdg("XDG_STATE_HOME", ".local/state"),
    }
}

/// Opens a file, a folder or a link with the program the user chose for it.
pub fn open(target: &OsStr) -> io::Result<()> {
    launch("xdg-open", target)
}

/// The desktop trash: `gio trash`, or the freedesktop trash folder of the user.
pub fn trash(path: &Path) -> io::Result<()> {
    match Command::new("gio").arg("trash").arg("--").arg(path).status() {
        Ok(status) if status.success() => Ok(()),
        _ => trash_into(path, &bases().data.join("Trash")),
    }
}

fn percent_encode(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::new();
    for byte in path.as_os_str().as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(*byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Moves `path` into the trash folder `trash` following the freedesktop.org trash specification:
/// the file under `files/`, a `.trashinfo` under `info/` that says where it came from. Works
/// when the file is on the same filesystem as the trash.
pub fn trash_into(path: &Path, trash: &Path) -> io::Result<()> {
    let absolute = fs::canonicalize(path)?;
    let (files, info) = (trash.join("files"), trash.join("info"));
    fs::create_dir_all(&files)?;
    fs::create_dir_all(&info)?;
    let name = absolute
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, tr!("no file name")))?
        .to_string();
    let date = Zoned::now().strftime("%Y-%m-%dT%H:%M:%S").to_string();
    let record = format!("[Trash Info]\nPath={}\nDeletionDate={date}\n", percent_encode(&absolute));
    for attempt in 0..100 {
        let unique = if attempt == 0 { name.clone() } else { format!("{name}.{attempt}") };
        let target = files.join(&unique);
        if target.exists() {
            continue;
        }
        let info_path = info.join(format!("{unique}.trashinfo"));
        let mut record_file = match File::create_new(&info_path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        record_file.write_all(record.as_bytes())?;
        return fs::rename(&absolute, &target);
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, tr!("the trash holds too many files with this name")))
}

/// A file dialog run as a separate program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picker {
    Zenity(PathBuf),
    Kdialog(PathBuf),
}

impl Picker {
    /// zenity or kdialog, whichever is installed.
    pub fn find() -> Option<Picker> {
        find_program("zenity").map(Picker::Zenity).or_else(|| find_program("kdialog").map(Picker::Kdialog))
    }

    fn program(&self) -> &Path {
        match self {
            Picker::Zenity(p) | Picker::Kdialog(p) => p,
        }
    }

    /// The arguments that make the program ask for `request`, starting in `home` unless the request
    /// says otherwise.
    pub fn arguments(&self, request: &Request, home: &Path) -> Vec<OsString> {
        match self {
            Picker::Zenity(_) => zenity_arguments(request, home),
            Picker::Kdialog(_) => kdialog_arguments(request, home),
        }
    }

    /// Asks; blocks until the dialog closes. Empty when cancelled or when the dialog failed.
    pub fn ask(&self, request: &Request) -> Vec<PathBuf> {
        let Ok(output) = Command::new(self.program()).args(self.arguments(request, &home())).output() else {
            return Vec::new();
        };
        if !output.status.success() {
            return Vec::new();
        }
        String::from_utf8_lossy(&output.stdout)
            .split(['\n', '\r'])
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .collect()
    }
}

fn zenity_arguments(request: &Request, home: &Path) -> Vec<OsString> {
    let mut out: Vec<OsString> =
        vec!["--file-selection".into(), format!("--title={}", request.title()).into()];
    match request.wanted() {
        Wanted::File => {}
        Wanted::Files => out.extend(["--multiple", "--separator=\n"].map(OsString::from)),
        Wanted::Folder => out.push("--directory".into()),
        Wanted::NewFile(name) => {
            out.push("--save".into());
            if request.may_replace() {
                out.push("--confirm-overwrite".into());
            }
            out.push(format!("--filename={}", home.join(name).display()).into());
        }
    }
    if let Some(start) = request.start() {
        out.push(format!("--filename={}/", start.display()).into());
    }
    if let Some(kind) = request.kind() {
        out.push(format!("--file-filter={} | {}", kind.label(), kind.patterns()).into());
        if matches!(request.wanted(), Wanted::File | Wanted::Files) {
            out.push(format!("--file-filter={} | *", tr!("All files")).into());
        }
    }
    out
}

fn kdialog_arguments(request: &Request, home: &Path) -> Vec<OsString> {
    let start = request.start().map_or(home, PathBuf::as_path);
    let mut out: Vec<OsString> = vec!["--title".into(), request.title().into()];
    match request.wanted() {
        Wanted::File | Wanted::Files => out.extend([OsString::from("--getopenfilename"), start.into()]),
        Wanted::Folder => out.extend([OsString::from("--getexistingdirectory"), start.into()]),
        Wanted::NewFile(name) => out.extend([OsString::from("--getsavefilename"), start.join(name).into()]),
    }
    if let Some(kind) = request.kind() {
        out.push(format!("{}|{}", kind.patterns(), kind.label()).into());
    }
    if request.wanted() == Wanted::Files {
        out.extend(["--multiple", "--separate-output"].map(OsString::from));
    }
    out
}

/// Whether the desktop asks for less motion: GNOME and GTK desktops, then KDE Plasma.
pub fn reduced_motion() -> bool {
    answer("gsettings", &["get", "org.gnome.desktop.interface", "enable-animations"]).as_deref()
        == Some("false")
        || fs::read_to_string(home().join(".config/kdeglobals"))
            .is_ok_and(|text| text.lines().any(|l| l.trim() == "AnimationDurationFactor=0"))
}

/// Whether the desktop asks for more contrast: the `contrast` setting of the appearance portal, where 1
/// means more. It is read with `gdbus`, as the other settings of the desktop are read here. Portals
/// older than 1.15 have no `ReadOne`, only `Read`.
pub fn increased_contrast() -> bool {
    ["org.freedesktop.portal.Settings.ReadOne", "org.freedesktop.portal.Settings.Read"]
        .iter()
        .find_map(|method| {
            answer(
                "gdbus",
                &[
                    "call",
                    "--session",
                    "--timeout",
                    "2",
                    "--dest",
                    "org.freedesktop.portal.Desktop",
                    "--object-path",
                    "/org/freedesktop/portal/desktop",
                    "--method",
                    method,
                    "org.freedesktop.appearance",
                    "contrast",
                ],
            )
        })
        .is_some_and(|text| wants_more_contrast(&text))
}

/// The answer of the portal is printed as `(<uint32 1>,)`, and as `(<<uint32 1>>,)` by `Read`.
fn wants_more_contrast(answer: &str) -> bool {
    answer.contains("uint32 1>")
}

/// Language of the user as a BCP 47 tag.
pub fn language() -> Option<String> {
    ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .and_then(|value| super::language_tag(&value))
}

/// The family the desktop uses for Simplified Chinese, which has the Han characters of that style.
pub fn chinese_font() -> Option<String> {
    answer("fc-match", &["-f", "%{family[0]}", "sans-serif:lang=zh-cn:charset=4e2d"])
        .filter(|f| !f.is_empty())
}

fn autostart_file() -> PathBuf {
    bases().config.join("autostart").join(AUTOSTART_FILE)
}

pub fn autostart_enabled() -> bool {
    autostart_file().is_file()
}

/// Creates or removes the autostart entry. The entry starts the program that is running now.
pub fn set_autostart(on: bool) -> io::Result<()> {
    let program = std::env::current_exe()?;
    let entry = on.then(|| autostart_entry(&program.to_string_lossy()));
    put_or_remove(&autostart_file(), entry.as_deref())
}

fn autostart_entry(program: &str) -> String {
    let id = crate::gui::APP_ID;
    format!(
        "[Desktop Entry]\nType=Application\nName=OpenStentor\nComment=Companion for the RØDECaster Pro \
         II\nExec={}\nIcon={id}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exec_quote(program)
    )
}

/// Quotes a program path as the Desktop Entry specification asks.
fn exec_quote(program: &str) -> String {
    let plain = !program.is_empty()
        && program.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+'));
    if plain {
        return program.to_string();
    }
    let mut out = String::from("\"");
    for c in program.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        if c == '%' {
            out.push('%');
        }
        out.push(c);
    }
    out.push('"');
    out
}

pub const PLAYER_MISSING: &str =
    tr_noop!("pw-play is not installed: the preview needs PipeWire (package pipewire-utils).");
pub const RECORDING_PLAYER_MISSING: &str =
    tr_noop!("pw-play is not installed, so recordings cannot be played here (package pipewire-utils).");

/// The program that plays previews (`pw-play`), when installed.
pub fn player() -> Option<PathBuf> {
    find_program("pw-play")
}

/// The program that plays recordings from any position: `pw-play` again.
pub fn recording_player() -> Option<PathBuf> {
    player()
}

/// The command that plays `file` from a position. `None` when [`recording_player`] takes samples on
/// its standard input instead.
pub fn play_from(_program: &Path, _file: &Path, _seconds: f64) -> Option<Command> {
    None
}

/// What to give [`player`] before the name of the file.
pub fn player_arguments(_program: &Path) -> &'static [&'static str] {
    &[]
}

/// Whether the volume of a sound played for a pad can be set.
pub const SOUND_VOLUME: bool = true;

/// Whether the output of a sound played for a pad can be chosen.
pub const SOUND_OUTPUT: bool = true;

/// What to give [`player`], after [`player_arguments`] and before the name of the file, to play at
/// `volume` (0 to 1) on the output named `output`, the usual one when none.
pub fn sound_arguments(volume: f32, output: Option<&str>) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> =
        vec!["--volume".into(), format!("{:.2}", volume.clamp(0.0, 1.0)).into()];
    if let Some(name) = output {
        args.extend(["--target".into(), name.into()]);
    }
    args
}

/// Plays a sound file from its start and returns when it ends.
pub fn play(file: &Path, _seconds: f64) -> io::Result<()> {
    let program = player().ok_or_else(|| super::unavailable(&tr!("Playing sounds without pw-play")))?;
    let status = Command::new(program).arg(file).stdin(Stdio::null()).status()?;
    if status.success() { Ok(()) } else { Err(io::Error::other(tr!("pw-play could not play the file"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portal_asks_for_more_contrast_with_a_one() {
        assert!(wants_more_contrast("(<uint32 1>,)"));
        assert!(!wants_more_contrast("(<uint32 0>,)"));
        assert!(!wants_more_contrast("(<uint32 10>,)"));
        assert!(!wants_more_contrast(""));
    }

    #[test]
    fn programs_are_quoted_only_when_needed() {
        assert_eq!(exec_quote("/usr/bin/openstentor"), "/usr/bin/openstentor");
        assert_eq!(exec_quote("/home/me/my apps/openstentor"), "\"/home/me/my apps/openstentor\"");
        assert_eq!(exec_quote("/a/$b"), "\"/a/\\$b\"");
        assert_eq!(exec_quote("/a/100%"), "\"/a/100%%\"");
        assert!(autostart_entry("/usr/bin/openstentor").contains("\nExec=/usr/bin/openstentor\n"));
    }

    fn text(args: Vec<OsString>) -> Vec<String> {
        args.into_iter().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    fn both(request: &Request) -> [Vec<String>; 2] {
        [Picker::Zenity("/z".into()), Picker::Kdialog("/k".into())]
            .map(|p| text(p.arguments(request, Path::new("/home/x"))))
    }

    #[test]
    fn several_files_come_one_per_line() {
        let [zenity, kdialog] = both(&Request::Sounds);
        assert!(zenity.contains(&"--multiple".to_string()) && zenity.contains(&"--separator=\n".to_string()));
        assert!(zenity.iter().any(|x| x.starts_with("--file-filter=Audio files | *.wav *.WAV")));
        assert_eq!(kdialog[2..4], ["--getopenfilename", "/home/x"]);
        assert!(kdialog[4].ends_with("|Audio files"));
        assert_eq!(kdialog[5..], ["--multiple", "--separate-output"]);
    }

    #[test]
    fn a_file_to_save_has_a_suggested_name() {
        let [zenity, kdialog] = both(&Request::SaveBoard { name: "bank-2.osboard".into() });
        assert!(
            zenity.contains(&"--save".to_string()) && zenity.contains(&"--confirm-overwrite".to_string())
        );
        assert!(zenity.contains(&"--filename=/home/x/bank-2.osboard".to_string()));
        assert_eq!(kdialog[2..4], ["--getsavefilename", "/home/x/bank-2.osboard"]);
        let [zenity, _] = both(&Request::SaveShow { name: "a.osshow".into() });
        assert!(!zenity.contains(&"--confirm-overwrite".to_string()), "the export refuses by itself");
    }

    #[test]
    fn folders_are_asked_for_by_both_programs() {
        let [zenity, kdialog] = both(&Request::Folder);
        assert!(zenity.contains(&"--directory".to_string()));
        assert_eq!(kdialog[2..], ["--getexistingdirectory", "/home/x"]);
        let [zenity, kdialog] = both(&Request::RecordingsFolder { start: "/music".into() });
        assert!(zenity.contains(&"--filename=/music/".to_string()));
        assert_eq!(kdialog[2..], ["--getexistingdirectory", "/music"]);
    }

    #[test]
    fn the_autostart_entry_is_created_and_removed_by_the_switch() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("autostart").join(AUTOSTART_FILE);
        let entry = autostart_entry("/usr/bin/openstentor");
        put_or_remove(&file, Some(&entry)).expect("create");
        put_or_remove(&file, Some(&entry)).expect("again");
        let text = fs::read_to_string(&file).expect("entry");
        assert!(text.contains("Exec=/usr/bin/openstentor\n") && text.contains("Type=Application"));
        put_or_remove(&file, None).expect("remove");
        assert!(!file.exists());
        put_or_remove(&file, None).expect("nothing to remove");
    }

    #[test]
    fn the_freedesktop_trash_keeps_where_the_file_came_from() {
        let dir = tempfile::tempdir().expect("temp dir");
        let trash = tempfile::tempdir().expect("trash");
        let file = dir.path().join("a b.json");
        fs::write(&file, "{}").expect("write");
        trash_into(&file, trash.path()).expect("trash");
        assert!(!file.exists());
        assert!(trash.path().join("files/a b.json").exists());
        let record = fs::read_to_string(trash.path().join("info/a b.json.trashinfo")).expect("record");
        assert!(
            record.starts_with("[Trash Info]\nPath=")
                && record.contains("a%20b.json")
                && record.contains("DeletionDate=")
        );
        let again = dir.path().join("a b.json");
        fs::write(&again, "{}").expect("write");
        trash_into(&again, trash.path()).expect("second");
        assert!(trash.path().join("files/a b.json.1").exists());
    }
}
