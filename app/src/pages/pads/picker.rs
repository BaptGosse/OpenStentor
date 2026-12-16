//! File dialogs run as separate programs (zenity or kdialog), so that the application needs no
//! toolkit of its own for them.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

pub const AUDIO_PATTERNS: &str =
    "*.wav *.WAV *.mp3 *.MP3 *.flac *.FLAC *.ogg *.opus *.m4a *.aac *.aif *.aiff";
pub const BOARD_PATTERN: &str = "*.ocboard";

/// What a dialog asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Sound,
    Sounds,
    Folder,
    SaveBoard { name: String },
    OpenBoard,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picker {
    Zenity(PathBuf),
    Kdialog(PathBuf),
}

fn args(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

impl Picker {
    /// zenity or kdialog, whichever is installed.
    pub fn find() -> Option<Picker> {
        opencaster_device::transfer::find_program("zenity")
            .map(Picker::Zenity)
            .or_else(|| opencaster_device::transfer::find_program("kdialog").map(Picker::Kdialog))
    }

    fn program(&self) -> &PathBuf {
        match self {
            Picker::Zenity(p) | Picker::Kdialog(p) => p,
        }
    }

    /// The arguments that make the program ask for `request`, starting in `home`.
    pub fn arguments(&self, request: &Request, home: &str) -> Vec<OsString> {
        let mut out = Vec::new();
        match self {
            Picker::Zenity(_) => {
                out.push("--file-selection".into());
                match request {
                    Request::Sound => {
                        out.extend(args(&["--title=Choose a sound file"]));
                        out.push(format!("--file-filter=Audio files | {AUDIO_PATTERNS}").into());
                        out.push("--file-filter=All files | *".into());
                    }
                    Request::Sounds => {
                        out.extend(args(&["--title=Choose sound files", "--multiple", "--separator=\n"]));
                        out.push(format!("--file-filter=Audio files | {AUDIO_PATTERNS}").into());
                        out.push("--file-filter=All files | *".into());
                    }
                    Request::Folder => {
                        out.extend(args(&["--title=Choose a folder of sounds", "--directory"]))
                    }
                    Request::SaveBoard { name } => {
                        out.extend(args(&["--title=Save the board", "--save", "--confirm-overwrite"]));
                        out.push(format!("--filename={name}").into());
                        out.push(format!("--file-filter=OpenCaster boards | {BOARD_PATTERN}").into());
                    }
                    Request::OpenBoard => {
                        out.extend(args(&["--title=Choose a board file"]));
                        out.push(format!("--file-filter=OpenCaster boards | {BOARD_PATTERN}").into());
                        out.push("--file-filter=All files | *".into());
                    }
                }
            }
            Picker::Kdialog(_) => match request {
                Request::Sound => {
                    out.extend(args(&["--getopenfilename", home]));
                    out.push(format!("{AUDIO_PATTERNS}|Audio files").into());
                }
                Request::Sounds => {
                    out.extend(args(&["--getopenfilename", home]));
                    out.push(format!("{AUDIO_PATTERNS}|Audio files").into());
                    out.extend(args(&["--multiple", "--separate-output"]));
                }
                Request::Folder => out.extend(args(&["--getexistingdirectory", home])),
                Request::SaveBoard { name } => {
                    out.extend(args(&["--getsavefilename"]));
                    out.push(format!("{home}/{name}").into());
                    out.push(format!("{BOARD_PATTERN}|OpenCaster boards").into());
                }
                Request::OpenBoard => {
                    out.extend(args(&["--getopenfilename", home]));
                    out.push(format!("{BOARD_PATTERN}|OpenCaster boards").into());
                }
            },
        }
        out
    }

    /// Asks; blocks until the dialog closes. Empty when cancelled or when the dialog failed.
    pub fn ask(&self, request: &Request) -> Vec<PathBuf> {
        let home = std::env::var("HOME").unwrap_or_default();
        let Ok(output) = Command::new(self.program()).args(self.arguments(request, &home)).output() else {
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

    /// Asks for one sound file; blocks until the dialog closes. `None` when cancelled.
    pub fn pick(&self) -> Option<PathBuf> {
        self.ask(&Request::Sound).into_iter().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(args: Vec<OsString>) -> Vec<String> {
        args.into_iter().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn zenity_asks_for_several_files_one_per_line() {
        let p = Picker::Zenity("/usr/bin/zenity".into());
        let a = text(p.arguments(&Request::Sounds, "/home/x"));
        assert!(a.contains(&"--multiple".to_string()));
        assert!(a.contains(&"--separator=\n".to_string()));
        assert!(a.iter().any(|x| x.starts_with("--file-filter=Audio files")));
    }

    #[test]
    fn kdialog_separates_files_by_lines() {
        let p = Picker::Kdialog("/usr/bin/kdialog".into());
        let a = text(p.arguments(&Request::Sounds, "/home/x"));
        assert_eq!(&a[..2], ["--getopenfilename", "/home/x"]);
        assert!(a.contains(&"--multiple".to_string()) && a.contains(&"--separate-output".to_string()));
    }

    #[test]
    fn a_board_is_saved_under_a_suggested_name() {
        let request = Request::SaveBoard { name: "bank-2.ocboard".into() };
        let z = text(Picker::Zenity("/z".into()).arguments(&request, "/home/x"));
        assert!(z.contains(&"--save".to_string()) && z.contains(&"--filename=bank-2.ocboard".to_string()));
        let k = text(Picker::Kdialog("/k".into()).arguments(&request, "/home/x"));
        assert_eq!(k[..2], ["--getsavefilename", "/home/x/bank-2.ocboard"]);
    }

    #[test]
    fn folders_are_asked_for_by_both_programs() {
        assert!(
            text(Picker::Zenity("/z".into()).arguments(&Request::Folder, "/h"))
                .contains(&"--directory".into())
        );
        assert_eq!(
            text(Picker::Kdialog("/k".into()).arguments(&Request::Folder, "/h"))[0],
            "--getexistingdirectory"
        );
    }
}
