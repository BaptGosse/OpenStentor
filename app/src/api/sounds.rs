//! Sounds a pad of the console plays on this computer.
//!
//! Each sound is the program that plays the previews of the library and the recordings, started
//! once for each press, so that several sounds play together. A sound that the player cannot read
//! is converted once and kept in the cache. The sound reaches the stream through the output it
//! plays on: a channel of the console, when the person chose one.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, UNIX_EPOCH};

use openstentor_device::audio;
use openstentor_device::transfer;
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::{paths, platform};

/// Sounds that may play at once.
pub const MAX_SOUNDS: usize = 16;

const CACHE_FOLDER: &str = "computer-sounds";

/// What a press and a release of the pad do to the sound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundMode {
    /// A press starts the sound, the next one stops it.
    #[default]
    Toggle,
    /// A press starts the sound from its beginning and it plays to its end.
    OneShot,
    /// The sound plays while the pad is held.
    Hold,
}

impl SoundMode {
    pub const ALL: [SoundMode; 3] = [SoundMode::Toggle, SoundMode::OneShot, SoundMode::Hold];

    pub fn index(self) -> i32 {
        Self::ALL.iter().position(|m| *m == self).map_or(0, |i| i as i32)
    }

    pub fn from_index(index: i32) -> SoundMode {
        usize::try_from(index).ok().and_then(|i| Self::ALL.get(i)).copied().unwrap_or_default()
    }
}

fn full() -> u8 {
    100
}

/// One sound to play: the file, where, how loud and how a press acts on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Play {
    pub file: PathBuf,
    /// The name of the output in the sound system; the usual output when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// 0 to 100.
    #[serde(default = "full")]
    pub volume: u8,
    #[serde(default)]
    pub mode: SoundMode,
}

impl Play {
    /// What makes two presses the same sound: the file and the output.
    pub fn id(&self) -> String {
        format!("{}\u{1f}{}", self.file.display(), self.output.as_deref().unwrap_or_default())
    }

    fn level(&self) -> f32 {
        f32::from(self.volume.min(100)) / 100.0
    }
}

struct Running {
    id: String,
    child: Child,
    started: Instant,
}

/// How many times every sound, and each sound by its identity, was stopped: a sound that was being
/// prepared when its stop came must not start afterwards.
#[derive(Default)]
struct Stops {
    all: u64,
    each: HashMap<String, u64>,
    /// The ones of `each` that a person asked for. The release of a held pad is not one: it can be
    /// carried out after the next press of that pad was made.
    asked: HashMap<String, u64>,
}

impl Stops {
    fn seen(&self, id: &str) -> (u64, u64) {
        (self.all, self.each.get(id).copied().unwrap_or(0))
    }

    fn asked(&self, id: &str) -> (u64, u64) {
        (self.all, self.asked.get(id).copied().unwrap_or(0))
    }
}

/// When a press was made, for one that is carried out later: a stop asked meanwhile drops it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    id: String,
    stops: (u64, u64),
}

/// The sounds that play now.
#[derive(Default)]
pub struct Board {
    running: Mutex<Vec<Running>>,
    stops: Mutex<Stops>,
}

static BOARD: LazyLock<Board> = LazyLock::new(Board::default);

/// The sounds of this program, whoever asked for them.
pub fn board() -> &'static Board {
    &BOARD
}

fn stop_one(list: &mut Vec<Running>, id: &str) -> bool {
    let before = list.len();
    list.retain_mut(|r| {
        if r.id != id {
            return true;
        }
        let _ = r.child.kill();
        let _ = r.child.wait();
        false
    });
    list.len() != before
}

impl Board {
    fn list(&self) -> MutexGuard<'_, Vec<Running>> {
        let mut list = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        list.retain_mut(|r| matches!(r.child.try_wait(), Ok(None)));
        list
    }

    /// How many sounds play now.
    pub fn count(&self) -> usize {
        self.list().len()
    }

    /// What plays now: the identity of each sound (see [`Play::id`]) and how long it has played.
    pub fn playing(&self) -> Vec<(String, Duration)> {
        self.list().iter().map(|r| (r.id.clone(), r.started.elapsed())).collect()
    }

    fn stops(&self) -> MutexGuard<'_, Stops> {
        self.stops.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_playing(&self, play: &Play) -> bool {
        let id = play.id();
        self.list().iter().any(|r| r.id == id)
    }

    /// Now, for a press of the sound of `play` that will be carried out later.
    pub fn moment(&self, play: &Play) -> Moment {
        let id = play.id();
        let stops = self.stops().asked(&id);
        Moment { id, stops }
    }

    /// The pad was pressed.
    pub fn press(&self, play: &Play) -> Result<(), String> {
        self.press_since(play, &self.moment(play))
    }

    /// The pad was pressed at `made`.
    pub fn press_since(&self, play: &Play, made: &Moment) -> Result<(), String> {
        self.press_with(play, made, start)
    }

    /// [`Board::press_since`] with the way a sound is started given, so that the rules can be tried
    /// without a sound card.
    pub fn press_with(
        &self,
        play: &Play,
        made: &Moment,
        spawn: impl FnOnce(&Play) -> Result<Child, String>,
    ) -> Result<(), String> {
        let id = play.id();
        let seen = {
            let mut list = self.list();
            let stops = self.stops();
            if stops.asked(&made.id) != made.stops {
                return Ok(());
            }
            let seen = stops.seen(&id);
            drop(stops);
            let playing = list.iter().any(|r| r.id == id);
            if playing {
                stop_one(&mut list, &id);
                if play.mode == SoundMode::Toggle {
                    return Ok(());
                }
            }
            if list.len() >= MAX_SOUNDS {
                return Err(tr!("{count} sounds already play: stop one first", count = MAX_SOUNDS));
            }
            seen
        };
        let mut child = spawn(play)?;
        let mut list = self.list();
        if self.stops().seen(&id) != seen {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
        list.push(Running { id, child, started: Instant::now() });
        Ok(())
    }

    /// The pad was released: a sound that plays while it is held stops.
    pub fn release(&self, play: &Play) {
        if play.mode == SoundMode::Hold {
            self.silence(play, false);
        }
    }

    /// Stops the sound of `play`, whatever its mode, and the same sound that is still being
    /// prepared.
    pub fn stop(&self, play: &Play) {
        self.silence(play, true);
    }

    fn silence(&self, play: &Play, asked: bool) {
        let id = play.id();
        let mut list = self.list();
        stop_one(&mut list, &id);
        let mut stops = self.stops();
        if asked {
            *stops.asked.entry(id.clone()).or_insert(0) += 1;
        }
        *stops.each.entry(id).or_insert(0) += 1;
    }

    /// Stops every sound; tells how many played.
    pub fn stop_all(&self) -> usize {
        let mut list = self.list();
        self.stops().all += 1;
        let count = list.len();
        for r in list.iter_mut() {
            let _ = r.child.kill();
            let _ = r.child.wait();
        }
        list.clear();
        count
    }
}

/// The folder where converted sounds are kept.
fn cache_folder() -> PathBuf {
    paths::cache_dir().join(CACHE_FOLDER)
}

/// Where the converted copy of `file` is kept: the name changes when the file does.
fn converted_path(file: &Path, folder: &Path) -> Result<PathBuf, String> {
    let meta = fs::metadata(file)
        .map_err(|e| tr!("{file} cannot be read: {error}", file = file.display(), error = e))?;
    let changed =
        meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let mut hasher = DefaultHasher::new();
    (file, meta.len(), changed).hash(&mut hasher);
    Ok(folder.join(format!("{:016x}.wav", hasher.finish())))
}

/// Makes `copy` under another name, so that it is never found half written: the pad can be pressed
/// while its sound is converted, and the program can end before.
fn make_copy(copy: &Path, make: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    static MADE: AtomicU64 = AtomicU64::new(0);
    let number = MADE.fetch_add(1, Ordering::Relaxed);
    let partial = copy.with_extension(format!("{}-{number}.new", std::process::id()));
    let made = make(&partial).and_then(|()| match fs::rename(&partial, copy) {
        Err(e) if !copy.is_file() => Err(tr!("cannot prepare the preview: {error}", error = e)),
        _ => Ok(()),
    });
    let _ = fs::remove_file(&partial);
    made
}

/// The file the player can read for `file`: the file itself, or its converted copy, made now when
/// there is none yet.
pub fn playable(file: &Path) -> Result<PathBuf, String> {
    if audio::info(file).is_ok() {
        return Ok(file.to_path_buf());
    }
    let folder = cache_folder();
    let copy = converted_path(file, &folder)?;
    if copy.is_file() {
        return Ok(copy);
    }
    fs::create_dir_all(&folder).map_err(|e| tr!("cannot prepare the preview: {error}", error = e))?;
    make_copy(&copy, |partial| transfer::render(file, partial, None).map_err(|e| e.to_string()))?;
    Ok(copy)
}

/// Starts the player on `play`.
fn start(play: &Play) -> Result<Child, String> {
    let program = platform::player()
        .ok_or_else(|| tr!("The program that plays sounds was not found on this computer."))?;
    let file = playable(&play.file)?;
    let mut command = openstentor_device::platform::command(&program);
    command
        .args(platform::player_arguments(&program))
        .args(platform::sound_arguments(play.level(), play.output.as_deref()))
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
        .spawn()
        .map_err(|e| tr!("Cannot start {program}: {error}", program = program.display(), error = e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(mode: SoundMode) -> Play {
        Play { file: PathBuf::from("/sounds/applause.wav"), output: Some("game".into()), volume: 80, mode }
    }

    #[cfg(unix)]
    fn sleeper(_: &Play) -> Result<Child, String> {
        std::process::Command::new("sleep").arg("30").spawn().map_err(|e| e.to_string())
    }

    #[cfg(unix)]
    fn press(
        board: &Board,
        play: &Play,
        spawn: impl FnOnce(&Play) -> Result<Child, String>,
    ) -> Result<(), String> {
        board.press_with(play, &board.moment(play), spawn)
    }

    #[test]
    fn a_play_round_trips_and_has_defaults() {
        let p = play(SoundMode::Hold);
        let text = serde_json::to_string(&p).expect("write");
        assert!(text.contains("\"mode\":\"hold\""));
        assert_eq!(serde_json::from_str::<Play>(&text).expect("read"), p);
        let short: Play = serde_json::from_str(r#"{"file":"/a.wav"}"#).expect("short");
        assert_eq!((short.volume, short.mode, short.output), (100, SoundMode::Toggle, None));
    }

    #[test]
    fn the_same_file_on_another_output_is_another_sound() {
        let a = play(SoundMode::Toggle);
        let b = Play { output: None, ..a.clone() };
        assert_ne!(a.id(), b.id());
        assert_eq!(a.id(), Play { volume: 10, mode: SoundMode::OneShot, ..a.clone() }.id());
        assert!((a.level() - 0.8).abs() < 1e-6);
        assert!((Play { volume: 250, ..a }.level() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn modes_have_an_index() {
        for (i, mode) in SoundMode::ALL.iter().enumerate() {
            assert_eq!(mode.index(), i as i32);
            assert_eq!(SoundMode::from_index(i as i32), *mode);
        }
        assert_eq!(SoundMode::from_index(-1), SoundMode::Toggle);
        assert_eq!(SoundMode::from_index(9), SoundMode::Toggle);
    }

    #[cfg(unix)]
    #[test]
    fn a_toggle_starts_then_stops_and_a_hold_stops_on_release() {
        let board = Board::default();
        let toggle = play(SoundMode::Toggle);
        press(&board, &toggle, sleeper).expect("start");
        assert!(board.is_playing(&toggle));
        press(&board, &toggle, sleeper).expect("stop");
        assert!(!board.is_playing(&toggle));

        let hold = play(SoundMode::Hold);
        press(&board, &hold, sleeper).expect("hold");
        assert_eq!(board.count(), 1);
        board.release(&toggle);
        assert_eq!(board.count(), 1, "a release only stops a sound that is held");
        board.release(&hold);
        assert_eq!(board.count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn sounds_play_together_and_stop_together() {
        let board = Board::default();
        let one = play(SoundMode::OneShot);
        let other = Play { file: PathBuf::from("/sounds/other.wav"), ..one.clone() };
        press(&board, &one, sleeper).expect("one");
        press(&board, &other, sleeper).expect("other");
        press(&board, &one, sleeper).expect("again restarts it");
        assert_eq!(board.count(), 2);
        assert_eq!(board.stop_all(), 2);
        assert_eq!(board.count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_sound_stopped_while_it_is_prepared_does_not_start() {
        let board = Board::default();
        let one = play(SoundMode::OneShot);
        let other = Play { file: PathBuf::from("/sounds/other.wav"), ..one.clone() };
        press(&board, &one, |p| {
            board.stop_all();
            sleeper(p)
        })
        .expect("dropped");
        assert_eq!(board.count(), 0, "Escape came before the sound was ready");
        press(&board, &one, |p| {
            board.stop(&other);
            sleeper(p)
        })
        .expect("started");
        assert_eq!(board.count(), 1, "the stop of another sound does not reach it");
        press(&board, &other, |p| {
            board.stop(p);
            sleeper(p)
        })
        .expect("dropped");
        assert_eq!(board.count(), 1, "the stop of this very sound does");
        press(&board, &other, sleeper).expect("a later press starts again");
        assert_eq!(board.count(), 2);
        board.stop_all();
    }

    #[cfg(unix)]
    #[test]
    fn a_press_that_waited_behind_another_sound_is_dropped_by_a_stop_that_came_after_it() {
        let board = Board::default();
        let waiting = play(SoundMode::OneShot);
        let other = Play { file: PathBuf::from("/sounds/other.wav"), ..waiting.clone() };
        let (made, unrelated) = (board.moment(&waiting), board.moment(&other));
        board.stop(&waiting);
        board.press_with(&waiting, &made, sleeper).expect("dropped");
        assert_eq!(board.count(), 0, "the sound was stopped before its turn came");
        board.press_with(&other, &unrelated, sleeper).expect("started");
        assert_eq!(board.count(), 1, "the stop of another sound does not reach it");
        let (first, second) = (board.moment(&waiting), board.moment(&other));
        board.stop_all();
        board.press_with(&waiting, &first, sleeper).expect("dropped");
        board.press_with(&other, &second, sleeper).expect("dropped");
        assert_eq!(board.count(), 0, "Escape stops what waits too");
        press(&board, &waiting, sleeper).expect("a later press starts again");
        assert_eq!(board.count(), 1);
        board.stop_all();
    }

    #[cfg(unix)]
    #[test]
    fn a_held_pad_pressed_again_before_its_release_was_carried_out_plays() {
        let board = Board::default();
        let hold = play(SoundMode::Hold);
        let (first, second) = (board.moment(&hold), board.moment(&hold));
        board.press_with(&hold, &first, sleeper).expect("first");
        board.release(&hold);
        board.press_with(&hold, &second, sleeper).expect("second");
        assert_eq!(board.count(), 1);
        board.stop_all();
    }

    #[cfg(unix)]
    #[test]
    fn a_held_sound_that_is_let_go_while_it_is_prepared_never_plays() {
        let board = Board::default();
        let hold = play(SoundMode::Hold);
        press(&board, &hold, |p| {
            board.release(p);
            sleeper(p)
        })
        .expect("dropped");
        assert_eq!(board.count(), 0);
        let toggle = play(SoundMode::Toggle);
        press(&board, &toggle, |p| {
            board.release(p);
            sleeper(p)
        })
        .expect("started");
        assert_eq!(board.count(), 1, "a release only matters to a sound that plays while held");
        board.stop_all();
    }

    #[test]
    fn a_converted_sound_is_never_found_half_written() {
        let dir = tempfile::tempdir().expect("temp dir");
        let copy = dir.path().join("0123.wav");
        let names = || fs::read_dir(dir.path()).expect("folder").filter_map(Result::ok).count();
        let failed = make_copy(&copy, |partial| {
            fs::write(partial, "half").map_err(|e| e.to_string())?;
            assert!(!copy.exists(), "a press at this moment does not find it");
            Err("stopped".into())
        });
        assert_eq!(failed, Err("stopped".into()));
        assert_eq!(names(), 0, "nothing is left of a conversion that failed");
        let write =
            |text: &'static str| move |partial: &Path| fs::write(partial, text).map_err(|e| e.to_string());
        assert_eq!(make_copy(&copy, write("whole")), Ok(()));
        assert_eq!(make_copy(&copy, write("again")), Ok(()), "two conversions at once give the same file");
        assert_eq!((fs::read_to_string(&copy).expect("copy").as_str(), names()), ("again", 1));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_said() {
        let error = converted_path(Path::new("/nowhere/none.mp3"), Path::new("/tmp")).expect_err("missing");
        assert!(error.contains("/nowhere/none.mp3"), "{error}");
    }
}
