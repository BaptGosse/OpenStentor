//! The soundboard of this computer: tiles in pages that the person names, each playing a sound of
//! the library through the sounds of the application ([`crate::api::sounds`]). Everything is kept
//! in `soundboard.json` of the data folder. Nothing here reaches the console, and nothing starts by
//! itself: a sound only plays when something asks for a tile by [`trigger`].

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use openstentor_device::audio;
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::api::sounds::{self, Moment, Play, SoundMode};
use crate::{paths, portable};

pub const FILE: &str = "soundboard.json";
/// The version of the file this program writes. A file with a higher one is read as far as it can
/// be and never written over.
pub const VERSION: u32 = 1;
/// The colours of a tile are the pad colours of the console, counted from 0.
pub const COLOURS: u8 = 12;
/// The kinds of file a tile can play: the ones of the library.
pub const EXTENSIONS: [&str; 10] = ["wav", "flac", "mp3", "ogg", "opus", "m4a", "aac", "aif", "aiff", "wma"];
/// The longest name of a tile or of a page, in characters.
pub const MAX_NAME: usize = 40;
/// How long a sound lasts in the demonstration, where nothing is heard.
const DEMO_LENGTH: Duration = Duration::from_secs(8);
/// Where the sounds of the demonstration are said to be, and where one is said to be gone.
const DEMO_FOLDER: &str = "/demo/sounds";
const DEMO_GONE: &str = "/demo/gone";

fn full() -> u8 {
    100
}

/// One tile: a name, a colour, a sound, how loud and how a press acts on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tile {
    /// Never changes and is never given twice: shortcuts and pads find the tile by it.
    pub id: u32,
    pub name: String,
    /// Index of the colour, 0 to [`COLOURS`] - 1.
    #[serde(default)]
    pub colour: u8,
    pub file: PathBuf,
    /// 0 to 100.
    #[serde(default = "full")]
    pub volume: u8,
    #[serde(default)]
    pub mode: SoundMode,
    /// The pad of the console that plays this tile, by its index, all banks counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad: Option<i32>,
    /// The console of that pad, by its key; a tile made before consoles were told apart has none and
    /// is taken for the console shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_console: Option<String>,
    /// A global keyboard shortcut plays it, when the desktop offers them: its key is chosen in the
    /// settings, with the others.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shortcut: bool,
}

/// A page of tiles. A page without a name shows as "Page" and its number.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tiles: Vec<Tile>,
}

/// What a lookup of a tile by its name found.
#[derive(Debug, PartialEq, Eq)]
pub enum Found<'a> {
    One(&'a Tile),
    Nothing,
    Several,
}

/// The whole board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Soundboard {
    /// The version of the file; see [`VERSION`].
    pub version: u32,
    /// The name of the output in the sound system; the usual output when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    pub pages: Vec<Page>,
    next_id: u32,
}

impl Default for Soundboard {
    fn default() -> Self {
        Soundboard { version: VERSION, output: None, pages: vec![Page::default()], next_id: 1 }
    }
}

fn clean(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NAME).collect()
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl Soundboard {
    /// Reads a board from its text. What cannot be kept is put right: a missing page is added,
    /// a number given twice is changed, a colour or a volume out of its scale is brought back.
    pub fn from_text(text: &str) -> Result<Soundboard, serde_json::Error> {
        let mut board: Soundboard = serde_json::from_str(text)?;
        board.normalise();
        Ok(board)
    }

    pub fn to_text(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn normalise(&mut self) {
        if self.pages.is_empty() {
            self.pages.push(Page::default());
        }
        let mut seen = HashSet::new();
        let mut highest = self.next_id.max(1);
        for page in &mut self.pages {
            page.name = clean(&page.name);
            for tile in &mut page.tiles {
                tile.name = clean(&tile.name);
                tile.colour %= COLOURS;
                tile.volume = tile.volume.min(100);
                if tile.id != 0 {
                    highest = highest.max(tile.id.saturating_add(1));
                }
            }
        }
        for page in &mut self.pages {
            for tile in &mut page.tiles {
                if tile.id == 0 || !seen.insert(tile.id) {
                    tile.id = highest;
                    highest = highest.saturating_add(1);
                    seen.insert(tile.id);
                }
            }
        }
        self.next_id = highest;
    }

    pub fn tiles(&self) -> impl Iterator<Item = &Tile> {
        self.pages.iter().flat_map(|p| p.tiles.iter())
    }

    pub fn tile(&self, id: u32) -> Option<&Tile> {
        self.tiles().find(|t| t.id == id)
    }

    /// The page and the place in it of the tile `id`.
    pub fn position(&self, id: u32) -> Option<(usize, usize)> {
        self.pages
            .iter()
            .enumerate()
            .find_map(|(p, page)| page.tiles.iter().position(|t| t.id == id).map(|i| (p, i)))
    }

    /// The tile called `name`, whatever the case.
    pub fn by_name(&self, name: &str) -> Found<'_> {
        let mut found = self.tiles().filter(|t| same(&t.name, name));
        match (found.next(), found.next()) {
            (Some(one), None) => Found::One(one),
            (None, _) => Found::Nothing,
            (Some(_), Some(_)) => Found::Several,
        }
    }

    /// The name to give a tile that is to be called `wanted`: that name, with a number after it
    /// when another tile already has it. `except` is the tile that is being named.
    pub fn free_name(&self, wanted: &str, except: Option<u32>) -> String {
        let base = clean(wanted);
        let base = if base.is_empty() { tr!("Sound") } else { base };
        let taken = |name: &str| self.tiles().any(|t| Some(t.id) != except && same(&t.name, name));
        if !taken(&base) {
            return base;
        }
        let mut n = 2u32;
        loop {
            let tail = format!(" {n}");
            let head: String = base.chars().take(MAX_NAME.saturating_sub(tail.chars().count())).collect();
            let name = format!("{head}{tail}");
            if !taken(&name) {
                return name;
            }
            n += 1;
        }
    }

    /// The sound of a tile, as the sounds of the application play it.
    pub fn play_of(&self, tile: &Tile) -> Play {
        Play { file: tile.file.clone(), output: self.output.clone(), volume: tile.volume, mode: tile.mode }
    }

    pub fn add_page(&mut self, name: &str) -> usize {
        self.pages.push(Page { name: clean(name), tiles: Vec::new() });
        self.pages.len() - 1
    }

    pub fn rename_page(&mut self, page: usize, name: &str) -> bool {
        match self.pages.get_mut(page) {
            Some(p) => {
                p.name = clean(name);
                true
            }
            None => false,
        }
    }

    /// Takes a page away with its tiles. The last page stays, empty.
    pub fn remove_page(&mut self, page: usize) -> Option<Page> {
        if page >= self.pages.len() {
            return None;
        }
        let gone = self.pages.remove(page);
        if self.pages.is_empty() {
            self.pages.push(Page::default());
        }
        Some(gone)
    }

    /// Adds a tile for `file` before the tile `before` of `page`, or at the end. Its name is the
    /// name of the file; its colour follows the one of the tile before it. Gives its number.
    pub fn add_tile(&mut self, page: usize, before: Option<u32>, file: &Path) -> Option<u32> {
        if page >= self.pages.len() {
            return None;
        }
        let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let name = self.free_name(&stem, None);
        let count = self.tiles().count();
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let tile = Tile {
            id,
            name,
            colour: u8::try_from(count % usize::from(COLOURS)).unwrap_or(0),
            file: file.to_path_buf(),
            volume: 100,
            mode: SoundMode::Toggle,
            pad: None,
            pad_console: None,
            shortcut: false,
        };
        let list = &mut self.pages[page].tiles;
        let at = before.and_then(|b| list.iter().position(|t| t.id == b)).unwrap_or(list.len());
        list.insert(at, tile);
        Some(id)
    }

    pub fn remove_tile(&mut self, id: u32) -> Option<Tile> {
        let (page, at) = self.position(id)?;
        Some(self.pages[page].tiles.remove(at))
    }

    /// Changes the tile `id`; false when there is none.
    pub fn edit_tile(&mut self, id: u32, change: impl FnOnce(&mut Tile)) -> bool {
        let Some((page, at)) = self.position(id) else { return false };
        change(&mut self.pages[page].tiles[at]);
        true
    }

    pub fn rename_tile(&mut self, id: u32, name: &str) -> bool {
        let name = self.free_name(name, Some(id));
        self.edit_tile(id, |t| t.name = name)
    }

    /// Puts the tile `id` in `page`, before the tile `before`, or at the end. False when nothing
    /// moved.
    pub fn move_before(&mut self, id: u32, page: usize, before: Option<u32>) -> bool {
        let Some((from_page, from_at)) = self.position(id) else { return false };
        if page >= self.pages.len() || before == Some(id) {
            return false;
        }
        let tile = self.pages[from_page].tiles.remove(from_at);
        let list = &mut self.pages[page].tiles;
        let at = before.and_then(|b| list.iter().position(|t| t.id == b)).unwrap_or(list.len());
        let moved = (from_page, from_at) != (page, at);
        list.insert(at, tile);
        moved
    }

    /// Moves the tile `id` by `step` places in its page, which stops at the ends. False when it
    /// did not move.
    pub fn step_tile(&mut self, id: u32, step: i32) -> bool {
        let Some((page, from)) = self.position(id) else { return false };
        let list = &mut self.pages[page].tiles;
        let last = list.len().saturating_sub(1);
        let to =
            (i64::try_from(from).unwrap_or(0) + i64::from(step)).clamp(0, i64::try_from(last).unwrap_or(0));
        let to = usize::try_from(to).unwrap_or(from);
        if to == from {
            return false;
        }
        let tile = list.remove(from);
        list.insert(to, tile);
        true
    }
}

/// The board in its file. Without a folder it is kept in memory only.
#[derive(Debug)]
pub struct Store {
    board: Soundboard,
    file: Option<PathBuf>,
    damaged: bool,
    /// The file was written by a newer version, which keeps more than this one reads.
    newer: bool,
}

impl Store {
    pub fn memory(board: Soundboard) -> Store {
        Store { board, file: None, damaged: false, newer: false }
    }

    /// The board kept in `dir`. A missing file is an empty board; a file that cannot be read is
    /// left alone and nothing is written over it.
    pub fn in_folder(dir: &Path) -> Store {
        let file = dir.join(FILE);
        let (board, damaged) = match fs::read_to_string(&file) {
            Ok(text) => match Soundboard::from_text(&text) {
                Ok(board) => (board, false),
                Err(_) => (Soundboard::default(), true),
            },
            Err(e) => (Soundboard::default(), !portable::is_missing(&e)),
        };
        let newer = board.version > VERSION;
        Store { board, file: Some(file), damaged, newer }
    }

    pub fn board(&self) -> &Soundboard {
        &self.board
    }

    /// Whether the file was there and could not be read.
    pub fn damaged(&self) -> bool {
        self.damaged
    }

    /// Whether the file comes from a newer version: it is shown, and never written over.
    pub fn newer(&self) -> bool {
        self.newer
    }

    fn keep(&self) -> io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        if self.newer {
            return Err(io::Error::other(tr!(
                "{file} was saved by a newer version of OpenStentor, so it was left alone",
                file = file.display()
            )));
        }
        if self.damaged {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = file.display()
            )));
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = self.board.to_text().map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }

    /// Applies `change` and keeps the board. The error says why it could not be kept; the change
    /// stays in the board for this session.
    pub fn edit<R>(&mut self, change: impl FnOnce(&mut Soundboard) -> R) -> (R, Option<String>) {
        let result = change(&mut self.board);
        let problem = self.keep().err().map(|e| e.to_string());
        (result, problem)
    }
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(|| {
    Mutex::new(if paths::is_demo() { demo_store() } else { Store::in_folder(&paths::data_dir()) })
});

/// Runs `f` on the board of this program. Never call this from inside `f`.
pub fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let mut store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    f(&mut store)
}

/// A copy of the board, to read without holding it.
pub fn snapshot() -> Soundboard {
    with(|s| s.board().clone())
}

/// Whether the sound of `file` is gone, which the tile says. Nothing is gone in the
/// demonstration, except what it says is.
pub fn is_gone(file: &Path) -> bool {
    if paths::is_demo() { file.starts_with(DEMO_GONE) } else { !file.is_file() }
}

static DEMO: LazyLock<Mutex<Vec<(u32, Instant)>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static DURATIONS: LazyLock<Mutex<HashMap<PathBuf, f64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The tiles of the demonstration: twelve in a first page, some in a second; two of them play.
fn demo_board() -> Soundboard {
    let names = [
        "Applause",
        "Airhorn",
        "Rimshot",
        "Sad trombone",
        "Drum roll",
        "Door knock",
        "Laugh track",
        "Cash register",
        "Whoosh",
        "Ding",
        "Buzzer",
        "Intro jingle",
    ];
    let mut board = Soundboard::default();
    board.pages[0].name = "Reactions".into();
    for (i, name) in names.iter().enumerate() {
        let folder = if *name == "Cash register" { DEMO_GONE } else { DEMO_FOLDER };
        let file = Path::new(folder).join(format!("{name}.wav"));
        if let Some(id) = board.add_tile(0, None, &file) {
            let mode = [SoundMode::Toggle, SoundMode::OneShot, SoundMode::Hold][i % 3];
            board.edit_tile(id, |t| {
                t.mode = mode;
                t.volume = if i % 4 == 3 { 70 } else { 100 };
                t.pad = (*name == "Rimshot").then_some(2);
                t.shortcut = *name == "Airhorn";
            });
        }
    }
    let second = board.add_page("Intros");
    for name in ["Opening theme", "Outro", "Break", "Sting"] {
        let file = Path::new(DEMO_FOLDER).join(format!("{name}.wav"));
        board.add_tile(second, None, &file);
    }
    board
}

fn demo_store() -> Store {
    let board = demo_board();
    let ago = |ms: u64| Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now);
    let ids: Vec<u32> = board.pages[0].tiles.iter().map(|t| t.id).collect();
    let mut playing = DEMO.lock().unwrap_or_else(PoisonError::into_inner);
    playing.clear();
    for (at, ms) in [(1usize, 2500u64), (6, 5200)] {
        if let Some(id) = ids.get(at) {
            playing.push((*id, ago(ms)));
        }
    }
    Store::memory(board)
}

/// Empties the board of the demonstration, for the picture of a board with nothing on it.
pub fn demo_empty() {
    if !paths::is_demo() {
        return;
    }
    with(|s| *s = Store::memory(Soundboard::default()));
    DEMO.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// What a press, a release or a command asks of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// The tile was pressed: it starts, or stops, as its mode says.
    Press,
    /// The tile was released: a tile that plays while held stops.
    Release,
    /// Asked without a release to come, by a shortcut or a command: a tile that plays while held
    /// plays to its end.
    Whole,
}

/// Why a tile did not play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Unknown(String),
    Several(String),
    Gone { name: String, file: PathBuf },
    Refused(String),
}

impl Fault {
    /// What is told to whoever asked. A request that came over the network is not told a path of
    /// this computer, nor what the system said about one.
    pub fn text(&self, local: bool) -> String {
        match self {
            Fault::Unknown(name) => tr!("No tile of the soundboard is called {name}", name = name),
            Fault::Several(name) => {
                tr!("Several tiles of the soundboard are called {name}: give them other names", name = name)
            }
            Fault::Gone { name, file } if local => tr!(
                "The sound of {name} is gone from this computer: {file}",
                name = name,
                file = file.display()
            ),
            Fault::Gone { name, .. } => {
                tr!("The sound of {name} is gone from the computer that runs OpenStentor", name = name)
            }
            Fault::Refused(why) if local => why.clone(),
            Fault::Refused(_) => tr!("The sound could not be played on the computer that runs OpenStentor"),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(true))
    }
}

impl std::error::Error for Fault {}

/// The number of the tile called `name`.
pub fn resolve(name: &str) -> Result<u32, Fault> {
    with(|s| match s.board().by_name(name) {
        Found::One(tile) => Ok(tile.id),
        Found::Nothing => Err(Fault::Unknown(name.trim().to_string())),
        Found::Several => Err(Fault::Several(name.trim().to_string())),
    })
}

fn demo_trigger(id: u32, gesture: Gesture, mode: SoundMode) {
    let mut playing = DEMO.lock().unwrap_or_else(PoisonError::into_inner);
    let was = playing.iter().position(|(i, _)| *i == id);
    match (gesture, mode, was) {
        (Gesture::Release, SoundMode::Hold, Some(at)) => {
            playing.remove(at);
        }
        (Gesture::Release, _, _) => {}
        (_, SoundMode::Toggle, Some(at)) => {
            playing.remove(at);
        }
        (_, _, Some(at)) => playing[at].1 = Instant::now(),
        (_, _, None) => playing.push((id, Instant::now())),
    }
}

/// Now, for a press of the tile `id` that will be carried out later by [`trigger_since`].
pub fn moment(id: u32) -> Option<Moment> {
    with(|s| s.board().tile(id).map(|t| s.board().play_of(t))).map(|play| sounds::board().moment(&play))
}

/// Starts or stops the tile `id`. Starting a sound can take a moment, when its file has to be
/// converted first: do not call this from the interface thread. In the demonstration nothing is
/// heard.
pub fn trigger(id: u32, gesture: Gesture) -> Result<(), Fault> {
    trigger_since(id, gesture, moment(id))
}

/// [`trigger`] for a gesture made at `made`: a press is dropped when its sound, or every sound, was
/// stopped since.
pub fn trigger_since(id: u32, gesture: Gesture, made: Option<Moment>) -> Result<(), Fault> {
    let (tile, play) = with(|s| {
        let board = s.board();
        board.tile(id).map(|t| (t.clone(), board.play_of(t)))
    })
    .ok_or_else(|| Fault::Unknown(format!("#{id}")))?;
    let play = if gesture == Gesture::Whole && play.mode == SoundMode::Hold {
        Play { mode: SoundMode::OneShot, ..play }
    } else {
        play
    };
    if gesture == Gesture::Release {
        if paths::is_demo() {
            demo_trigger(id, gesture, play.mode);
        } else {
            sounds::board().release(&play);
        }
        return Ok(());
    }
    if is_gone(&tile.file) {
        return Err(Fault::Gone { name: tile.name, file: tile.file });
    }
    if paths::is_demo() {
        demo_trigger(id, gesture, play.mode);
        return Ok(());
    }
    let made = made.unwrap_or_else(|| sounds::board().moment(&play));
    sounds::board().press_since(&play, &made).map_err(Fault::Refused)?;
    remember_duration(&play.file);
    Ok(())
}

/// Stops the tile `id`, or every sound when there is none. Tells how many sounds were stopped.
pub fn stop(id: Option<u32>) -> usize {
    match id {
        Some(id) => {
            let Some(play) = with(|s| s.board().tile(id).map(|t| s.board().play_of(t))) else { return 0 };
            if paths::is_demo() {
                let mut playing = DEMO.lock().unwrap_or_else(PoisonError::into_inner);
                let before = playing.len();
                playing.retain(|(i, _)| *i != id);
                return before - playing.len();
            }
            let was = sounds::board().is_playing(&play);
            sounds::board().stop(&play);
            usize::from(was)
        }
        None => {
            if paths::is_demo() {
                let mut playing = DEMO.lock().unwrap_or_else(PoisonError::into_inner);
                let count = playing.len();
                playing.clear();
                return count;
            }
            sounds::board().stop_all()
        }
    }
}

fn remember_duration(file: &Path) {
    let known = DURATIONS.lock().unwrap_or_else(PoisonError::into_inner).contains_key(file);
    if known {
        return;
    }
    let Ok(readable) = sounds::playable(file) else { return };
    if let Ok(info) = audio::info(&readable) {
        DURATIONS.lock().unwrap_or_else(PoisonError::into_inner).insert(file.to_path_buf(), info.duration());
    }
}

fn duration_of(file: &Path) -> Option<f64> {
    if paths::is_demo() {
        return Some(DEMO_LENGTH.as_secs_f64());
    }
    if let Some(known) = DURATIONS.lock().unwrap_or_else(PoisonError::into_inner).get(file) {
        return Some(*known);
    }
    audio::info(file).ok().map(|info| info.duration())
}

/// What plays now: the identity of each sound (see [`Play::id`]) and how long it has played.
pub fn running() -> Vec<(String, Duration)> {
    if !paths::is_demo() {
        return sounds::board().playing();
    }
    let playing = DEMO.lock().unwrap_or_else(PoisonError::into_inner).clone();
    with(|s| {
        let board = s.board();
        playing
            .iter()
            .filter_map(|(id, start)| {
                let tile = board.tile(*id)?;
                let elapsed = start.elapsed().as_millis() % DEMO_LENGTH.as_millis();
                Some((board.play_of(tile).id(), Duration::from_millis(u64::try_from(elapsed).unwrap_or(0))))
            })
            .collect()
    })
}

/// Whether a tile plays and how far it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Status {
    pub playing: bool,
    /// 0 to 1; 0 when the length of the sound is not known.
    pub progress: f32,
}

/// The state of `play` among what `running` tells.
pub fn status_of(play: &Play, running: &[(String, Duration)]) -> Status {
    let id = play.id();
    let Some((_, elapsed)) = running.iter().find(|(i, _)| *i == id) else { return Status::default() };
    let progress = duration_of(&play.file)
        .filter(|d| *d > 0.0)
        .map_or(0.0, |d| (elapsed.as_secs_f64() / d).clamp(0.0, 1.0) as f32);
    Status { playing: true, progress }
}

/// Whether `path` is a sound file, by its extension.
pub fn is_sound_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// The index of a pad of the console in words, from its place in the banks: "Bank 2 pad 3".
pub fn pad_words(index: i32, per_bank: i32) -> String {
    let per_bank = per_bank.max(1);
    tr!("Bank {bank} pad {pad}", bank = index.div_euclid(per_bank) + 1, pad = index.rem_euclid(per_bank) + 1)
}

/// The sound of the library that has the name of the sound of a pad, if there is one: its file
/// name without the extension, whatever the case. `library` is what the library holds.
pub fn library_match(pad_file: &str, library: &[PathBuf]) -> Option<PathBuf> {
    let stem = |name: &str| {
        let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
        name.rsplit_once('.').map_or(name, |(head, _)| head).trim().to_lowercase()
    };
    let wanted = stem(pad_file);
    if wanted.is_empty() {
        return None;
    }
    library.iter().find(|p| stem(&p.to_string_lossy()) == wanted).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_of(names: &[&str]) -> Soundboard {
        let mut board = Soundboard::default();
        for name in names {
            board.add_tile(0, None, Path::new(&format!("/s/{name}.wav")));
        }
        board
    }

    fn names(board: &Soundboard, page: usize) -> Vec<String> {
        board.pages[page].tiles.iter().map(|t| t.name.clone()).collect()
    }

    #[test]
    fn a_new_board_has_one_empty_page() {
        let board = Soundboard::default();
        assert_eq!(board.pages.len(), 1);
        assert!(board.tiles().next().is_none());
        assert_eq!(Soundboard::from_text("{}").expect("empty").pages.len(), 1);
        assert_eq!(Soundboard::from_text(r#"{"pages":[]}"#).expect("no page").pages.len(), 1);
    }

    #[test]
    fn a_tile_takes_the_name_of_its_file_and_a_number_when_the_name_is_used() {
        let mut board = Soundboard::default();
        let one = board.add_tile(0, None, Path::new("/s/Horn.wav")).expect("added");
        let two = board.add_tile(0, None, Path::new("/other/horn.mp3")).expect("added");
        assert_ne!(one, two);
        assert_eq!(names(&board, 0), ["Horn", "horn 2"]);
        assert!(board.add_tile(5, None, Path::new("/s/x.wav")).is_none());
    }

    #[test]
    fn colours_follow_each_other() {
        let board = board_of(&["a", "b", "c"]);
        let colours: Vec<u8> = board.tiles().map(|t| t.colour).collect();
        assert_eq!(colours, [0, 1, 2]);
    }

    #[test]
    fn a_tile_is_found_by_its_name_whatever_the_case() {
        let mut board = board_of(&["Horn", "Bell"]);
        assert!(matches!(board.by_name("  hORN "), Found::One(t) if t.name == "Horn"));
        assert_eq!(board.by_name("Gong"), Found::Nothing);
        let id = board.tile_by_name_id("Bell");
        board.edit_tile(id, |t| t.name = "horn".into());
        assert_eq!(board.by_name("Horn"), Found::Several);
    }

    impl Soundboard {
        fn tile_by_name_id(&self, name: &str) -> u32 {
            self.tiles().find(|t| t.name == name).map(|t| t.id).expect("tile")
        }
    }

    #[test]
    fn renaming_never_makes_two_tiles_share_a_name() {
        let mut board = board_of(&["Horn", "Bell"]);
        let bell = board.tile_by_name_id("Bell");
        assert!(board.rename_tile(bell, "HORN"));
        assert_eq!(names(&board, 0), ["Horn", "HORN 2"]);
        assert!(board.rename_tile(bell, "Horn 2"));
        assert!(board.rename_tile(bell, "   "));
        assert_eq!(board.tile(bell).map(|t| t.name.as_str()), Some("Sound"));
        assert!(!board.rename_tile(999, "x"));
    }

    #[test]
    fn names_are_cleaned_and_kept_short() {
        let board = Soundboard::default();
        assert_eq!(board.free_name("  a   b  ", None), "a b");
        assert_eq!(board.free_name(&"x".repeat(100), None).chars().count(), MAX_NAME);
        let mut full = Soundboard::default();
        let long = "y".repeat(MAX_NAME);
        full.add_tile(0, None, Path::new(&format!("/s/{long}.wav")));
        let again = full.free_name(&long, None);
        assert_eq!(again.chars().count(), MAX_NAME);
        assert!(again.ends_with(" 2"));
    }

    #[test]
    fn a_dropped_sound_goes_before_the_tile_it_was_dropped_on() {
        let mut board = board_of(&["a", "b", "c"]);
        let c = board.tile_by_name_id("c");
        board.add_tile(0, Some(c), Path::new("/s/new.wav"));
        assert_eq!(names(&board, 0), ["a", "b", "new", "c"]);
        board.add_tile(0, Some(12345), Path::new("/s/last.wav"));
        assert_eq!(names(&board, 0), ["a", "b", "new", "c", "last"]);
    }

    #[test]
    fn a_tile_moves_before_another_in_its_page_or_to_another_page() {
        let mut board = board_of(&["a", "b", "c", "d"]);
        let second = board.add_page("Jingles");
        let (a, c, d) = (board.tile_by_name_id("a"), board.tile_by_name_id("c"), board.tile_by_name_id("d"));
        assert!(board.move_before(a, 0, Some(d)));
        assert_eq!(names(&board, 0), ["b", "c", "a", "d"]);
        assert!(board.move_before(d, 0, Some(b_id(&board))));
        assert_eq!(names(&board, 0), ["d", "b", "c", "a"]);
        assert!(!board.move_before(c, 0, Some(c)), "before itself is nowhere");
        assert!(!board.move_before(c, 0, Some(a)), "already there");
        assert!(board.move_before(c, second, None));
        assert_eq!(
            (names(&board, 0), names(&board, 1)),
            (vec!["d".into(), "b".into(), "a".into()], vec!["c".into()])
        );
        assert!(!board.move_before(c, 9, None));
        assert!(!board.move_before(777, 0, None));
    }

    fn b_id(board: &Soundboard) -> u32 {
        board.tile_by_name_id("b")
    }

    #[test]
    fn the_keyboard_moves_a_tile_by_steps_and_stops_at_the_ends() {
        let mut board = board_of(&["a", "b", "c", "d"]);
        let b = board.tile_by_name_id("b");
        assert!(board.step_tile(b, 1));
        assert_eq!(names(&board, 0), ["a", "c", "b", "d"]);
        assert!(board.step_tile(b, 5));
        assert_eq!(names(&board, 0), ["a", "c", "d", "b"]);
        assert!(!board.step_tile(b, 1));
        assert!(board.step_tile(b, -9));
        assert_eq!(names(&board, 0), ["b", "a", "c", "d"]);
        assert!(!board.step_tile(b, -1));
        assert!(!board.step_tile(999, 1));
    }

    #[test]
    fn pages_are_named_renamed_and_removed_with_their_tiles() {
        let mut board = board_of(&["a"]);
        let two = board.add_page("  Show   one ");
        assert_eq!(board.pages[two].name, "Show one");
        assert!(board.rename_page(two, "Intros"));
        assert!(!board.rename_page(9, "x"));
        let gone = board.remove_page(0).expect("removed");
        assert_eq!(gone.tiles.len(), 1);
        assert_eq!(board.pages[0].name, "Intros");
        board.remove_page(0);
        assert_eq!(board.pages.len(), 1, "the last page stays");
        assert!(board.remove_page(4).is_none());
    }

    #[test]
    fn a_removed_tile_is_given_back() {
        let mut board = board_of(&["a", "b"]);
        let a = board.tile_by_name_id("a");
        assert_eq!(board.remove_tile(a).map(|t| t.name), Some("a".into()));
        assert!(board.remove_tile(a).is_none());
        assert_eq!(names(&board, 0), ["b"]);
    }

    #[test]
    fn the_numbers_of_tiles_are_never_reused() {
        let mut board = board_of(&["a", "b"]);
        let b = board.tile_by_name_id("b");
        board.remove_tile(b);
        let c = board.add_tile(0, None, Path::new("/s/c.wav")).expect("added");
        assert_ne!(c, b);
    }

    #[test]
    fn the_play_of_a_tile_uses_the_output_of_the_board() {
        let mut board = board_of(&["a"]);
        let id = board.tile_by_name_id("a");
        board.edit_tile(id, |t| {
            t.volume = 40;
            t.mode = SoundMode::Hold;
        });
        board.output = Some("game".into());
        let tile = board.tile(id).expect("tile").clone();
        assert_eq!(
            board.play_of(&tile),
            Play { file: "/s/a.wav".into(), output: Some("game".into()), volume: 40, mode: SoundMode::Hold }
        );
    }

    #[test]
    fn a_board_round_trips_and_ignores_what_it_does_not_know() {
        let mut board = board_of(&["a", "b"]);
        board.output = Some("game".into());
        let id = board.tile_by_name_id("b");
        board.edit_tile(id, |t| t.pad = Some(9));
        let text = board.to_text().expect("write");
        assert_eq!(Soundboard::from_text(&text).expect("read"), board);
        let future = r#"{"version": 9, "pages":[{"name":"X","colour":3,"tiles":[{"id":4,"name":"n","file":"/a.wav","later":1}]}],"output":null}"#;
        let read = Soundboard::from_text(future).expect("read");
        assert_eq!(read.pages[0].tiles[0].volume, 100);
        assert_eq!(read.pages[0].tiles[0].mode, SoundMode::Toggle);
    }

    #[test]
    fn what_a_file_gets_wrong_is_put_right_when_it_is_read() {
        let text = r#"{"pages":[{"name":"  A  B ","tiles":[
            {"id":0,"name":"x","file":"/1.wav","colour":40,"volume":250},
            {"id":7,"name":"y","file":"/2.wav"},
            {"id":7,"name":"z","file":"/3.wav"}]}],"next_id":2}"#;
        let board = Soundboard::from_text(text).expect("read");
        assert_eq!(board.pages[0].name, "A B");
        let ids: Vec<u32> = board.tiles().map(|t| t.id).collect();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 3, "{ids:?}");
        assert!(ids.iter().all(|i| *i != 0));
        let first = &board.pages[0].tiles[0];
        assert_eq!((first.colour, first.volume), (40 % COLOURS, 100));
        let mut board = board;
        let fresh = board.add_tile(0, None, Path::new("/s/new.wav")).expect("added");
        assert!(!ids.contains(&fresh));
    }

    #[test]
    fn reading_never_plays_anything() {
        let text = r#"{"pages":[{"tiles":[{"id":1,"name":"a","file":"/a.wav","mode":"toggle"}]}]}"#;
        let before = sounds::board().count();
        let board = Soundboard::from_text(text).expect("read");
        assert_eq!(board.tiles().count(), 1);
        assert_eq!(sounds::board().count(), before);
    }

    #[test]
    fn the_board_is_kept_in_one_file_and_read_back() {
        let dir = tempfile::tempdir().expect("dir");
        let mut store = Store::in_folder(dir.path());
        assert!(store.board().tiles().next().is_none());
        assert!(!store.damaged());
        let (id, problem) = store.edit(|b| b.add_tile(0, None, Path::new("/s/a.wav")));
        assert!(problem.is_none());
        assert!(id.is_some());
        assert!(!dir.path().join("soundboard.json.new").exists(), "written to a file that is then renamed");
        let again = Store::in_folder(dir.path());
        assert_eq!(again.board(), store.board());
    }

    #[test]
    fn a_missing_file_is_an_empty_board_and_a_damaged_one_is_never_replaced() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(FILE), "{ not json").expect("write");
        let mut store = Store::in_folder(dir.path());
        assert!(store.damaged());
        let (_, problem) = store.edit(|b| b.add_page("x"));
        assert!(problem.is_some());
        assert_eq!(fs::read_to_string(dir.path().join(FILE)).expect("read"), "{ not json");
    }

    #[test]
    fn a_file_of_a_newer_version_is_read_and_never_written_over() {
        let dir = tempfile::tempdir().expect("dir");
        let text = r#"{"version":9,"pages":[{"name":"A","tiles":[{"id":1,"name":"n","file":"/a.wav","later":1}]}],"next_id":2}"#;
        fs::write(dir.path().join(FILE), text).expect("write");
        let mut store = Store::in_folder(dir.path());
        assert!(store.newer() && !store.damaged());
        assert_eq!(store.board().tiles().count(), 1, "what it holds is shown");
        let (_, problem) = store.edit(|b| b.add_page("x"));
        assert!(problem.is_some_and(|p| p.contains(FILE)));
        assert_eq!(fs::read_to_string(dir.path().join(FILE)).expect("read"), text);
        assert!(!dir.path().join("soundboard.json.new").exists());
    }

    #[test]
    fn a_board_is_written_with_its_version_and_an_older_file_is_current() {
        let board = Soundboard::default();
        assert!(board.to_text().expect("write").contains("\"version\": 1"));
        let old = Soundboard::from_text(r#"{"pages":[]}"#).expect("read");
        assert_eq!(old.version, VERSION);
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(FILE), r#"{"pages":[]}"#).expect("write");
        assert!(!Store::in_folder(dir.path()).newer());
    }

    #[test]
    fn the_console_of_a_tile_pad_is_kept_when_it_is_known() {
        let mut board = board_of(&["a"]);
        let id = board.tile_by_name_id("a");
        assert!(!board.to_text().expect("write").contains("pad_console"));
        board.edit_tile(id, |t| {
            t.pad = Some(3);
            t.pad_console = Some("ab12".into());
        });
        let read = Soundboard::from_text(&board.to_text().expect("write")).expect("read");
        assert_eq!(read.tile(id).and_then(|t| t.pad_console.as_deref()), Some("ab12"));
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_taken_for_an_empty_one() {
        let dir = tempfile::tempdir().expect("dir");
        fs::create_dir(dir.path().join(FILE)).expect("something in the way");
        let mut store = Store::in_folder(dir.path());
        assert!(store.damaged());
        assert!(store.edit(|b| b.add_page("x")).1.is_some());
        assert!(dir.path().join(FILE).is_dir());
    }

    #[test]
    fn a_board_in_memory_is_never_written() {
        let mut store = Store::memory(Soundboard::default());
        assert!(store.edit(|b| b.add_page("x")).1.is_none());
    }

    #[test]
    fn the_demonstration_has_twelve_tiles_in_its_first_page_and_one_is_gone() {
        let board = demo_board();
        assert_eq!(board.pages[0].tiles.len(), 12);
        assert_eq!(board.pages.len(), 2);
        let gone: Vec<&Tile> = board.tiles().filter(|t| t.file.starts_with(DEMO_GONE)).collect();
        assert_eq!(gone.len(), 1);
        let names: HashSet<&str> = board.tiles().map(|t| t.name.as_str()).collect();
        assert_eq!(names.len(), board.tiles().count(), "every name is its own");
    }

    #[test]
    fn a_tile_that_plays_shows_how_far_it_is() {
        let play = Play { file: "/s/a.wav".into(), output: None, volume: 100, mode: SoundMode::Toggle };
        let other = Play { file: "/s/b.wav".into(), ..play.clone() };
        let running = vec![(play.id(), Duration::from_secs(2))];
        let status = status_of(&play, &running);
        assert!(status.playing);
        assert_eq!(status_of(&other, &running), Status::default());
    }

    #[test]
    fn the_progress_stays_between_nothing_and_the_end() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("one-second.wav");
        let mut wav = Vec::new();
        let data_len: u32 = 8000 * 2;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        wav.extend(std::iter::repeat_n(0u8, data_len as usize));
        fs::write(&file, wav).expect("write");
        let play = Play { file, output: None, volume: 100, mode: SoundMode::OneShot };
        let half = status_of(&play, &[(play.id(), Duration::from_millis(500))]);
        assert!((half.progress - 0.5).abs() < 0.01, "{}", half.progress);
        let past = status_of(&play, &[(play.id(), Duration::from_secs(9))]);
        assert!((past.progress - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_sound_that_is_not_there_is_gone() {
        assert!(is_gone(Path::new("/nowhere/at/all.wav")));
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("here.wav");
        fs::write(&file, b"x").expect("write");
        assert!(!is_gone(&file));
    }

    #[test]
    fn faults_say_what_is_wrong() {
        assert!(Fault::Unknown("Horn".into()).to_string().contains("Horn"));
        assert!(Fault::Several("Horn".into()).to_string().contains("Horn"));
        let gone = Fault::Gone { name: "Horn".into(), file: "/s/horn.wav".into() }.to_string();
        assert!(gone.contains("Horn") && gone.contains("/s/horn.wav"), "{gone}");
        assert_eq!(Fault::Refused("busy".into()).to_string(), "busy");
    }

    #[test]
    fn a_fault_told_over_the_network_names_no_path() {
        let gone = Fault::Gone { name: "Horn".into(), file: "/home/me/horn.wav".into() };
        let told = gone.text(false);
        assert!(told.contains("Horn") && !told.contains("/home/me"), "{told}");
        let refused = Fault::Refused("/home/me/horn.wav cannot be read: denied".into());
        assert!(!refused.text(false).contains("/home/me"));
        assert!(refused.text(true).contains("/home/me"));
        assert_eq!(Fault::Unknown("Horn".into()).text(false), Fault::Unknown("Horn".into()).text(true));
    }

    #[test]
    fn only_sound_files_are_taken_for_tiles() {
        assert!(is_sound_file(Path::new("/s/a.WAV")));
        assert!(is_sound_file(Path::new("b.opus")));
        assert!(!is_sound_file(Path::new("/s/notes.txt")));
        assert!(!is_sound_file(Path::new("/s/noextension")));
    }

    #[test]
    fn the_pad_of_a_tile_is_said_in_banks() {
        assert_eq!(pad_words(0, 8), "Bank 1 pad 1");
        assert_eq!(pad_words(19, 8), "Bank 3 pad 4");
    }

    #[test]
    fn the_sound_of_a_pad_is_found_in_the_library_by_its_name() {
        let library = vec![PathBuf::from("/m/Sounds/Horn.wav"), PathBuf::from("/m/Sounds/Bell.flac")];
        assert_eq!(library_match("/pads/horn.mp3", &library), Some("/m/Sounds/Horn.wav".into()));
        assert_eq!(library_match("Bell", &library), Some("/m/Sounds/Bell.flac".into()));
        assert_eq!(library_match("/pads/gong.wav", &library), None);
        assert_eq!(library_match("", &library), None);
    }
}
