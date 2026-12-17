//! What OpenStentor asks for with a file dialog. The dialog itself is the one of the system, or a
//! program of the desktop: see `platform::Picker`.

use openstentor_i18n::{self as i18n, tr, tr_noop};
use std::path::PathBuf;

use openstentor_device::snapshot::FORMER_ARCHIVE_EXTENSION;

use crate::board;
pub use crate::platform::Picker;

/// Extensions of the sounds OpenStentor takes.
pub const AUDIO: &[&str] = &["wav", "mp3", "flac", "ogg", "opus", "m4a", "aac", "aif", "aiff"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Sound,
    Sounds,
    /// A folder of sounds.
    Folder,
    SaveBoard {
        name: String,
    },
    OpenBoard,
    /// The folder of the recordings, looked for from `start`.
    RecordingsFolder {
        start: PathBuf,
    },
    /// The folder the sounds of the pads are saved to, looked for from `start`.
    PadSounds {
        start: PathBuf,
    },
    /// The picture that goes with a recording.
    Cover,
    OpenShow,
    SaveShow {
        name: String,
    },
    OpenPreset,
    SavePreset {
        name: String,
    },
}

/// What a dialog gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted<'a> {
    File,
    Files,
    Folder,
    /// A file to create, under this name when the user keeps it.
    NewFile(&'a str),
}

/// A kind of file: its name for the user, and its extensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileKind {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
}

impl FileKind {
    /// `*.wav *.WAV *.mp3 …`, as the programs of the desktops expect them.
    /// The name of the kind in the language in force.
    pub fn label(&self) -> String {
        i18n::t(self.name)
    }

    pub fn patterns(&self) -> String {
        let of = |e: &&str| format!("*.{e} *.{}", e.to_uppercase());
        self.extensions.iter().map(of).collect::<Vec<_>>().join(" ")
    }
}

impl Request {
    pub fn title(&self) -> String {
        match self {
            Request::Sound => tr!("Choose a sound file"),
            Request::Sounds => tr!("Choose sound files"),
            Request::Folder => tr!("Choose a folder of sounds"),
            Request::SaveBoard { .. } => tr!("Save the board"),
            Request::OpenBoard => tr!("Choose a board file"),
            Request::RecordingsFolder { .. } => tr!("Choose a folder for the recordings"),
            Request::PadSounds { .. } => tr!("Choose a folder for the pad sounds"),
            Request::Cover => tr!("Choose a cover"),
            Request::OpenShow => tr!("Import a show"),
            Request::SaveShow { .. } => tr!("Export the show"),
            Request::OpenPreset => tr!("Import a voice preset"),
            Request::SavePreset { .. } => tr!("Export a voice preset"),
        }
    }

    pub fn wanted(&self) -> Wanted<'_> {
        match self {
            Request::Sound
            | Request::OpenBoard
            | Request::OpenShow
            | Request::OpenPreset
            | Request::Cover => Wanted::File,
            Request::Sounds => Wanted::Files,
            Request::Folder | Request::RecordingsFolder { .. } | Request::PadSounds { .. } => Wanted::Folder,
            Request::SaveBoard { name } | Request::SaveShow { name } | Request::SavePreset { name } => {
                Wanted::NewFile(name)
            }
        }
    }

    pub fn kind(&self) -> Option<FileKind> {
        let (name, extensions): (_, &'static [&'static str]) = match self {
            Request::Sound | Request::Sounds => (tr_noop!("Audio files"), AUDIO),
            Request::Cover => (tr_noop!("Images"), &["png", "jpg", "jpeg"]),
            Request::SaveBoard { .. } => (tr_noop!("OpenStentor boards"), &["osboard"]),
            Request::OpenBoard => (tr_noop!("OpenStentor boards"), &["osboard", board::FORMER_EXTENSION]),
            Request::SaveShow { .. } => (tr_noop!("Shows"), &["osshow", "json"]),
            Request::OpenShow => (tr_noop!("Shows"), &["osshow", "json", FORMER_ARCHIVE_EXTENSION]),
            Request::OpenPreset | Request::SavePreset { .. } => (tr_noop!("Voice presets"), &["json"]),
            Request::Folder | Request::RecordingsFolder { .. } | Request::PadSounds { .. } => return None,
        };
        Some(FileKind { name, extensions })
    }

    /// The folder to start from, when it is not the one of the user.
    pub fn start(&self) -> Option<&PathBuf> {
        match self {
            Request::RecordingsFolder { start } | Request::PadSounds { start } => Some(start),
            _ => None,
        }
    }

    /// Whether the dialog asks before a file is replaced. An exported show is never written over
    /// another file, whatever the dialog says.
    pub fn may_replace(&self) -> bool {
        !matches!(self, Request::SaveShow { .. })
    }
}

impl Picker {
    /// Asks for one file or folder; blocks until the dialog closes. `None` when cancelled.
    pub fn ask_one(&self, request: &Request) -> Option<PathBuf> {
        self.ask(request).into_iter().next()
    }

    /// Asks for one sound file; blocks until the dialog closes. `None` when cancelled.
    pub fn pick(&self) -> Option<PathBuf> {
        self.ask_one(&Request::Sound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_request_says_what_it_is_for() {
        let name = || "x".to_string();
        let files = [
            Request::Sound,
            Request::Sounds,
            Request::SaveBoard { name: name() },
            Request::OpenBoard,
            Request::OpenShow,
            Request::SaveShow { name: name() },
            Request::OpenPreset,
            Request::SavePreset { name: name() },
        ];
        for request in files {
            assert!(!request.title().is_empty());
            assert!(request.kind().is_some_and(|k| !k.extensions.is_empty()), "{request:?}");
        }
        let start = PathBuf::from("/music");
        for folder in [
            Request::Folder,
            Request::RecordingsFolder { start: start.clone() },
            Request::PadSounds { start },
        ] {
            assert_eq!((folder.kind(), folder.wanted()), (None, Wanted::Folder));
        }
    }

    #[test]
    fn extensions_are_found_in_both_cases() {
        let kind = Request::SaveShow { name: "x".into() }.kind().expect("shows");
        assert_eq!(kind.patterns(), "*.osshow *.OSSHOW *.json *.JSON");
    }
}
