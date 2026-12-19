//! Saving the sound of a pad, of a bank or of the whole board to this computer.
//!
//! A sound is either the file of the console as it is (the whole sound), or the frames between the
//! start and the stop of the pad, copied with the same rate, channels and depth (the cut). The
//! fades, the gain and the speed of the pad are not applied. The sounds this computer already
//! holds come from the cache of the pad editor; the others are read from the console in one
//! session, as "Load waveform from console" does.

use openstentor_i18n::{self as i18n, tr, tr_noop, trn};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use openstentor_device::audio;
use openstentor_device::audio_cache;
use openstentor_device::pads::{self, BANKS, Grid, PadType};
use openstentor_device::recfiles::{free_name, safe_name};
use openstentor_device::transfer;
use openstentor_protocol::Node;

use crate::paths;
use crate::transfers::Item;

/// Folder of the sounds saved from the pads, in the OpenStentor folder of the music of the user.
pub const FOLDER: &str = "Pad sounds";
/// What is added to the name of a cut sound.
pub const CUT_MARK: &str = " (cut)";
/// Why a pad whose copy on this computer is another sound is not saved.
pub const CHANGED: &str = tr_noop!(
    "its sound changed on the console since this computer read it: load its waveform from the console again, then save it"
);
/// First number of the saves asked through the automation interface, apart from the ones of the
/// pages of the application.
pub const API_ID_BASE: u64 = 1 << 32;
const MAX_COPIES: u32 = 999;
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// What to save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// One pad, by its index.
    Pad(i32),
    /// Every sound of a bank, from 0.
    Bank(usize),
    /// Every sound of the board.
    All,
}

/// A save asked of the session of a console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: u64,
    pub target: Target,
    /// Cut at the limits of the pad instead of the whole sound.
    pub cut: bool,
    /// Where the files go; created when missing, and nothing in it is ever replaced.
    pub folder: PathBuf,
}

/// A sound that was not saved, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub pad: i32,
    pub name: String,
    pub why: String,
}

/// What a save did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub folder: PathBuf,
    pub files: Vec<PathBuf>,
    pub skipped: Vec<Skipped>,
}

/// How a finished save is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Partly,
    Nothing,
}

impl Saved {
    pub fn outcome(&self) -> Outcome {
        match (self.files.is_empty(), self.skipped.is_empty()) {
            (false, true) => Outcome::Done,
            (false, false) => Outcome::Partly,
            (true, _) => Outcome::Nothing,
        }
    }

    /// The sentence that tells what was saved and what was not.
    pub fn message(&self) -> String {
        let place = self
            .folder
            .file_name()
            .map_or_else(|| self.folder.display().to_string(), |name| name.to_string_lossy().into_owned());
        let saved = match self.files.as_slice() {
            [] => String::new(),
            [one] => tr!(
                "Saved {file} in {place}.",
                file = one.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                place = place
            ),
            many => {
                trn!("Saved {n} sound in {place}.", "Saved {n} sounds in {place}.", many.len(), place = place)
            }
        };
        let left = match self.skipped.as_slice() {
            [] => String::new(),
            [one] => tr!("{name}: {why}.", name = one.name, why = one.why),
            [first, ..] => {
                trn!(
                    "{n} sound was not saved. {name}: {why}.",
                    "{n} sounds were not saved. {name}: {why}.",
                    self.skipped.len(),
                    name = first.name,
                    why = first.why
                )
            }
        };
        match (saved.is_empty(), left.is_empty()) {
            (true, true) => tr!("There was no sound to save."),
            (true, false) => tr!("Nothing was saved. {left}", left = left),
            (false, true) => saved,
            (false, false) => tr!("{saved} Not saved: {left}", saved = saved, left = left),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Sound {
    pad: i32,
    name: String,
    file_path: String,
    start: f64,
    stop: f64,
    /// The copy this computer holds; `None` until it has been read from the console.
    local: Option<PathBuf>,
}

/// What a save needs: the sounds to take, where they are, and what has to be read first.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    cut: bool,
    folder: PathBuf,
    cache: PathBuf,
    sounds: Vec<Sound>,
    skipped: Vec<Skipped>,
}

fn label(grid: Grid, pad: i32) -> String {
    match grid.slot_of(pad) {
        Some((bank, slot)) => tr!("Bank {bank} pad {pad}", bank = bank + 1, pad = slot + 1),
        None => tr!("Pad {number}", number = i64::from(pad) + 1),
    }
}

/// Plans `request` from the pads of `tree`. The copies are those of `cache`: the one of a pad
/// whose sound is another file than the one it was read from is not used.
pub fn plan(tree: &Node, request: &Request, cache: &Path) -> Result<Plan, String> {
    let grid = Grid::of(tree);
    let single = matches!(request.target, Target::Pad(_));
    let indices: Vec<i32> = match request.target {
        Target::Pad(index) => vec![index],
        Target::Bank(bank) if bank >= BANKS => return Err(tr!("there is no bank {value}", value = bank + 1)),
        Target::Bank(bank) => grid.bank_indices(bank),
        Target::All => (0..grid.count()).filter_map(|i| i32::try_from(i).ok()).collect(),
    };
    let mut sounds = Vec::new();
    let mut skipped = Vec::new();
    for index in indices {
        let Some(pad) = pads::find_pad(tree, index).filter(|p| p.kind == PadType::Sound) else {
            if single {
                return Err(tr!("this pad has no sound to save"));
            }
            continue;
        };
        if pad.file_path.is_empty() {
            if single {
                return Err(tr!("this pad has no sound to save"));
            }
            continue;
        }
        let name = if pad.name.trim().is_empty() { label(grid, index) } else { pad.name.clone() };
        let mut skip = |why: &str| skipped.push(Skipped { pad: index, name: name.clone(), why: why.into() });
        if transfer::volume_file(Path::new("/"), &pad.file_path).is_none() {
            skip(&tr!("its sound file is not in the console's pad storage"));
            continue;
        }
        let local = match audio_cache::lookup(cache, index) {
            Some(entry) if entry.file_path != pad.file_path => {
                skip(&i18n::t(CHANGED));
                continue;
            }
            Some(_) => audio_cache::find(cache, index, &pad.file_path),
            None => None,
        };
        sounds.push(Sound {
            pad: index,
            name,
            file_path: pad.file_path,
            start: pad.envelope.start,
            stop: pad.envelope.stop,
            local,
        });
    }
    if single && sounds.is_empty() {
        return Err(skipped.pop().map_or_else(|| tr!("this pad has no sound to save"), |s| s.why));
    }
    Ok(Plan { cut: request.cut, folder: request.folder.clone(), cache: cache.to_path_buf(), sounds, skipped })
}

impl Plan {
    /// Reads of the sounds this computer does not hold yet, to run in one session.
    pub fn fetch_items(&self) -> Vec<Item> {
        self.sounds
            .iter()
            .filter(|s| s.local.is_none())
            .map(|s| Item::Fetch { pad_index: s.pad, console_path: s.file_path.clone() })
            .collect()
    }

    /// Writes the files, once every sound is on this computer.
    pub fn run(self) -> Result<Saved, String> {
        let Plan { cut, folder, cache, sounds, mut skipped } = self;
        let mut files = Vec::new();
        if !sounds.is_empty() {
            fs::create_dir_all(&folder)
                .map_err(|e| tr!("cannot create {file}: {error}", file = folder.display(), error = e))?;
        }
        for sound in sounds {
            let source =
                sound.local.clone().or_else(|| audio_cache::find(&cache, sound.pad, &sound.file_path));
            let result = match source {
                Some(source) => save_one(&source, &sound, cut, &folder),
                None => Err(tr!("it was not read from the console")),
            };
            match result {
                Ok(path) => files.push(path),
                Err(why) => skipped.push(Skipped { pad: sound.pad, name: sound.name, why }),
            }
        }
        skipped.sort_by_key(|s| s.pad);
        Ok(Saved { folder, files, skipped })
    }
}

fn save_one(source: &Path, sound: &Sound, cut: bool, folder: &Path) -> Result<PathBuf, String> {
    if cut {
        let (first, last) = audio::cut_range(source, sound.start, sound.stop).map_err(|e| e.to_string())?;
        if first == last {
            return Err(tr!("its start and its stop are at the same place, so nothing would be left"));
        }
    }
    let (file, path) = create_new(folder, &file_stem(&sound.name, cut)).map_err(|e| e.to_string())?;
    let written = if cut {
        let mut out = BufWriter::new(file);
        audio::write_cut(source, sound.start, sound.stop, &mut out).map(|_| ()).and_then(|()| out.flush())
    } else {
        File::open(source).and_then(|mut input| {
            let mut out = file;
            io::copy(&mut input, &mut out).map(|_| ())
        })
    };
    match written {
        Ok(()) => Ok(path),
        Err(e) => {
            let _ = fs::remove_file(&path);
            Err(e.to_string())
        }
    }
}

/// A new file `stem.wav`, or `stem 2.wav`, `stem 3.wav`: an existing file is never opened.
fn create_new(folder: &Path, stem: &str) -> io::Result<(File, PathBuf)> {
    for n in 1..=MAX_COPIES {
        let name = if n == 1 { format!("{stem}.wav") } else { format!("{stem} {n}.wav") };
        let path = folder.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((file, path)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other(tr!(
        "there are too many files named {stem} in {file}",
        stem = stem,
        file = folder.display()
    )))
}

/// The name of a saved sound without its extension: the name of the pad, cleaned for every file
/// system, and `(cut)` for a cut sound.
pub fn file_stem(name: &str, cut: bool) -> String {
    let cleaned = safe_name(name);
    let mut stem = if cleaned == "Recording" && !name.trim().eq_ignore_ascii_case("recording") {
        "Pad".to_string()
    } else {
        cleaned
    };
    let head = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
    if RESERVED.contains(&head.as_str()) {
        stem.push('_');
    }
    if cut {
        stem.push_str(CUT_MARK);
    }
    stem
}

/// The music folder of the user.
pub fn music_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    if let Some(dir) = std::env::var_os("XDG_MUSIC_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return dir;
    }
    let config =
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
    fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|text| user_dir(&text, "XDG_MUSIC_DIR", &home))
        .unwrap_or_else(|| home.join("Music"))
}

/// The folder `key` names in the text of `user-dirs.dirs`.
fn user_dir(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    text.lines().find_map(|line| {
        let value = line.trim().strip_prefix(key)?.strip_prefix('=')?.trim().trim_matches('"');
        let path = match value.strip_prefix("$HOME") {
            Some(tail) => home.join(tail.trim_start_matches('/')),
            None => PathBuf::from(value),
        };
        path.is_absolute().then_some(path)
    })
}

/// Where the sounds go when nobody chose: `OpenStentor/Pad sounds` in the music folder, a folder of
/// the application data in a demonstration, which never touches the files of the user, or a folder
/// of the portable folder.
pub fn default_folder() -> PathBuf {
    if paths::is_demo() {
        return paths::data_dir().join(FOLDER);
    }
    if let Some(folder) = paths::portable_files(FOLDER) {
        return folder;
    }
    music_dir().join("OpenStentor").join(FOLDER)
}

/// The folder of a save nobody chose a folder for: `base` for one pad, a new folder named after
/// the bank or the board in `base` for several.
pub fn folder_for(target: Target, base: &Path) -> PathBuf {
    match target {
        Target::Pad(_) => base.to_path_buf(),
        Target::Bank(bank) => base.join(free_name(base, &format!("Bank {}", bank + 1), None)),
        Target::All => base.join(free_name(base, "Whole board", None)),
    }
}

/// The deepest folder of `path` that exists, where a folder dialog can start.
pub fn existing_part(path: &Path) -> PathBuf {
    let mut here = path;
    while !here.is_dir() {
        match here.parent() {
            Some(up) => here = up,
            None => break,
        }
    }
    here.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_protocol::Value;

    fn wav16(frames: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = frames.iter().flat_map(|f| f.to_le_bytes()).collect();
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&data);
        out
    }

    fn pad(index: i32, name: &str, path: &str, start: f64, stop: f64) -> Node {
        let mut n = Node::new("PAD");
        n.set("padIdx", Value::Int(index));
        n.set("padName", Value::String(name.into()));
        n.set("padType", Value::Int(1));
        n.set("padFilePath", Value::String(path.into()));
        n.set("padEnvStart", Value::Double(start));
        n.set("padEnvStop", Value::Double(stop));
        n
    }

    fn tree(pads: Vec<Node>) -> Node {
        let mut list = Node::new("SOUNDPADS");
        list.children = pads;
        let mut root = Node::new("Rodecaster");
        root.children.push(list);
        root
    }

    const PATH: &str = "/Application/emmc-data/pads/1/kick.wav";

    fn cached(cache: &Path, index: i32, path: &str, frames: &[i16]) -> PathBuf {
        let local = audio_cache::pad_file(cache, index);
        fs::write(&local, wav16(frames)).expect("write");
        audio_cache::record(cache, index, &local, "kick.wav", path).expect("record");
        local
    }

    fn ask(target: Target, cut: bool, folder: &Path) -> Request {
        Request { id: 1, target, cut, folder: folder.to_path_buf() }
    }

    #[test]
    fn names_are_cleaned_for_every_system() {
        assert_eq!(file_stem("Kick", false), "Kick");
        assert_eq!(file_stem("Kick", true), "Kick (cut)");
        assert_eq!(file_stem("A/B: C*?", false), "A B C");
        assert_eq!(file_stem("  ..Intro..  ", false), "Intro");
        assert_eq!(file_stem("Générique", false), "Générique");
        assert_eq!(file_stem("", false), "Pad");
        assert_eq!(file_stem("///", true), "Pad (cut)");
        assert_eq!(file_stem("con", false), "con_");
        assert_eq!(file_stem("NUL.x", false), "NUL.x_");
        assert_eq!(file_stem("Recording", false), "Recording");
        assert_eq!(file_stem(&"é".repeat(120), false).chars().count(), 80);
    }

    #[test]
    fn the_music_folder_is_read_from_the_user_directories() {
        let (home, data) = if cfg!(windows) {
            (Path::new(r"C:\home\me"), r"C:\data\music")
        } else {
            (Path::new("/home/me"), "/data/music")
        };
        let text = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Bureau\"\nXDG_MUSIC_DIR=\"$HOME/Musique\"\n";
        assert_eq!(user_dir(text, "XDG_MUSIC_DIR", home), Some(home.join("Musique")));
        let absolute = format!("XDG_MUSIC_DIR=\"{}\"", data);
        assert_eq!(user_dir(&absolute, "XDG_MUSIC_DIR", home), Some(PathBuf::from(data)));
        assert_eq!(user_dir("XDG_MUSIC_DIR=\"relative\"", "XDG_MUSIC_DIR", home), None);
        assert_eq!(user_dir(text, "XDG_VIDEOS_DIR", home), None);
    }

    #[test]
    fn a_new_file_never_replaces_another() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (_, first) = create_new(dir.path(), "Kick").expect("first");
        let (_, second) = create_new(dir.path(), "Kick").expect("second");
        let (_, third) = create_new(dir.path(), "Kick").expect("third");
        let names: Vec<String> = [first, second, third]
            .iter()
            .map(|p| p.file_name().expect("name").to_string_lossy().into())
            .collect();
        assert_eq!(names, ["Kick.wav", "Kick 2.wav", "Kick 3.wav"]);
    }

    #[test]
    fn folders_of_a_bank_and_of_the_board_are_new() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(folder_for(Target::Pad(3), dir.path()), dir.path());
        assert_eq!(folder_for(Target::Bank(2), dir.path()), dir.path().join("Bank 3"));
        fs::create_dir(dir.path().join("Bank 3")).expect("mkdir");
        assert_eq!(folder_for(Target::Bank(2), dir.path()), dir.path().join("Bank 3 (2)"));
        assert_eq!(folder_for(Target::All, dir.path()), dir.path().join("Whole board"));
        assert_eq!(existing_part(&dir.path().join("a/b")), dir.path());
    }

    #[test]
    fn the_whole_sound_is_the_file_of_the_console_unchanged() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        let local = cached(cache.path(), 0, PATH, &[1, 2, 3, 4, 5]);
        let tree = tree(vec![pad(0, "Kick", PATH, 0.2, 0.8)]);
        let plan = plan(&tree, &ask(Target::Pad(0), false, out.path()), cache.path()).expect("plan");
        assert!(plan.fetch_items().is_empty());
        let saved = plan.run().expect("run");
        assert_eq!(saved.outcome(), Outcome::Done);
        assert_eq!(saved.files, [out.path().join("Kick.wav")]);
        assert_eq!(fs::read(&saved.files[0]).expect("read"), fs::read(local).expect("read"));
    }

    #[test]
    fn the_cut_is_the_frames_between_the_limits() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        let frames: Vec<i16> = (0..100).collect();
        cached(cache.path(), 0, PATH, &frames);
        let tree = tree(vec![pad(0, "Kick", PATH, 0.25, 0.75)]);
        let saved = plan(&tree, &ask(Target::Pad(0), true, out.path()), cache.path())
            .expect("plan")
            .run()
            .expect("run");
        assert_eq!(saved.files, [out.path().join("Kick (cut).wav")]);
        let bytes = fs::read(&saved.files[0]).expect("read");
        assert_eq!(bytes.len(), 44 + 50 * 2);
        assert_eq!(&bytes[44..46], &25i16.to_le_bytes());
        assert_eq!(&bytes[bytes.len() - 2..], &74i16.to_le_bytes());
    }

    #[test]
    fn a_second_save_is_numbered_and_the_first_stays() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        cached(cache.path(), 0, PATH, &[1, 2, 3, 4]);
        let tree = tree(vec![pad(0, "Kick", PATH, 0.0, 1.0)]);
        let request = ask(Target::Pad(0), false, out.path());
        let first = plan(&tree, &request, cache.path()).expect("plan").run().expect("run");
        fs::write(&first.files[0], b"edited by hand").expect("edit");
        let second = plan(&tree, &request, cache.path()).expect("plan").run().expect("run");
        assert_eq!(second.files, [out.path().join("Kick 2.wav")]);
        assert_eq!(fs::read(&first.files[0]).expect("read"), b"edited by hand");
    }

    #[test]
    fn a_sound_that_changed_on_the_console_is_refused_with_the_reason() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        cached(cache.path(), 0, PATH, &[1, 2, 3, 4]);
        let other = "/Application/emmc-data/pads/1/snare.wav";
        let tree = tree(vec![pad(0, "Snare", other, 0.0, 1.0)]);
        let alone = plan(&tree, &ask(Target::Pad(0), false, out.path()), cache.path());
        assert_eq!(alone.err().as_deref(), Some(CHANGED));
        let bank = plan(&tree, &ask(Target::Bank(0), false, out.path()), cache.path()).expect("plan");
        assert!(bank.fetch_items().is_empty());
        let saved = bank.run().expect("run");
        assert_eq!(saved.outcome(), Outcome::Nothing);
        assert_eq!(saved.skipped, [Skipped { pad: 0, name: "Snare".into(), why: CHANGED.into() }]);
        assert!(saved.message().starts_with("Nothing was saved. Snare: its sound changed"));
        assert!(!out.path().join("Snare.wav").exists());
    }

    #[test]
    fn sounds_this_computer_does_not_hold_are_read_from_the_console_first() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        cached(cache.path(), 0, PATH, &[1, 2, 3, 4]);
        let far = "/Application/emmc-data/pads/2/snare.wav";
        let tree = tree(vec![pad(0, "Kick", PATH, 0.0, 1.0), pad(1, "Snare", far, 0.0, 1.0)]);
        let plan = plan(&tree, &ask(Target::Bank(0), false, out.path()), cache.path()).expect("plan");
        assert_eq!(plan.fetch_items(), [Item::Fetch { pad_index: 1, console_path: far.into() }]);
        let saved = plan.run().expect("run");
        assert_eq!(saved.files, [out.path().join("Kick.wav")]);
        assert_eq!(saved.skipped.len(), 1);
        assert_eq!(saved.skipped[0].why, "it was not read from the console");
        assert_eq!(saved.outcome(), Outcome::Partly);
    }

    #[test]
    fn a_bank_takes_its_sounds_only_and_names_unnamed_pads_by_place() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        cached(cache.path(), 0, PATH, &[1, 2, 3, 4]);
        cached(cache.path(), 9, PATH, &[1, 2, 3, 4]);
        let mut effect = pad(2, "Reverb", "", 0.0, 1.0);
        effect.set("padType", Value::Int(2));
        let tree = tree(vec![pad(0, "Kick", PATH, 0.0, 1.0), effect, pad(9, "", PATH, 0.0, 1.0)]);
        let bank = plan(&tree, &ask(Target::Bank(0), false, out.path()), cache.path()).expect("plan");
        assert_eq!(bank.sounds.len(), 1);
        let board = plan(&tree, &ask(Target::All, false, out.path()), cache.path()).expect("plan");
        let saved = board.run().expect("run");
        assert_eq!(saved.files, [out.path().join("Kick.wav"), out.path().join("Bank 2 pad 2.wav")]);
        assert!(plan(&tree, &ask(Target::Bank(8), false, out.path()), cache.path()).is_err());
        assert!(plan(&tree, &ask(Target::Pad(2), false, out.path()), cache.path()).is_err());
        assert!(plan(&tree, &ask(Target::Pad(40), false, out.path()), cache.path()).is_err());
    }

    #[test]
    fn a_cut_with_its_limits_at_one_place_is_refused() {
        let cache = tempfile::tempdir().expect("temp dir");
        let out = tempfile::tempdir().expect("temp dir");
        cached(cache.path(), 0, PATH, &[1, 2, 3, 4]);
        let tree = tree(vec![pad(0, "Kick", PATH, 0.5, 0.5)]);
        let saved = plan(&tree, &ask(Target::Pad(0), true, out.path()), cache.path())
            .expect("plan")
            .run()
            .expect("run");
        assert!(saved.files.is_empty());
        assert!(saved.skipped[0].why.contains("same place"));
        assert_eq!(fs::read_dir(out.path()).expect("list").count(), 0, "no empty file is left");
    }

    #[test]
    fn the_message_tells_what_was_and_what_was_not_saved() {
        let saved = Saved {
            folder: PathBuf::from("/music/Bank 3"),
            files: vec![PathBuf::from("/music/Bank 3/a.wav"), PathBuf::from("/music/Bank 3/b.wav")],
            skipped: vec![Skipped { pad: 4, name: "Snare".into(), why: "it was not read".into() }],
        };
        assert_eq!(saved.message(), "Saved 2 sounds in Bank 3. Not saved: Snare: it was not read.");
        let one = Saved {
            files: vec![PathBuf::from("/m/Kick (cut).wav")],
            folder: "/m".into(),
            ..Saved::default()
        };
        assert_eq!(one.message(), "Saved Kick (cut).wav in m.");
        assert_eq!(Saved::default().message(), "There was no sound to save.");
    }
}
