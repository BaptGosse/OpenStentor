//! The mixes of the console that is shown, alive: what the outputs read while they run.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use openstentor_i18n::tr;

use super::chain::{EffectKind, KINDS};
use super::model::{MOST_MIXES, Mix, Strip, clean_name};
use super::store::Store;
use crate::meters::Source;

/// The loudest samples of a mix, as factors, kept for the meters.
#[derive(Default)]
pub struct Meters {
    strips: Mutex<Vec<(Source, f32)>>,
    out: Mutex<f32>,
    work: Mutex<[f32; KINDS]>,
}

impl Meters {
    /// Keeps the peaks of a block, letting the old ones fall by `fall` first.
    pub fn push(&self, sources: &[Source], peaks: &[f32], out: f32, fall: f32) {
        let mut strips = self.strips.lock().unwrap_or_else(|e| e.into_inner());
        for (i, source) in sources.iter().enumerate() {
            let new = peaks.get(i).copied().unwrap_or(0.0);
            match strips.iter_mut().find(|(s, _)| s == source) {
                Some((_, old)) => *old = new.max(*old * fall),
                None => strips.push((*source, new)),
            }
        }
        let mut old = self.out.lock().unwrap_or_else(|e| e.into_inner());
        *old = out.max(*old * fall);
    }

    /// Keeps how much each effect took away, in dB, letting the old values fall by `fall` first.
    pub fn push_work(&self, work: &[f32; KINDS], fall: f32) {
        let mut kept = self.work.lock().unwrap_or_else(|e| e.into_inner());
        for (old, new) in kept.iter_mut().zip(work) {
            *old = new.max(*old * fall);
        }
    }

    /// How much an effect takes away now, in dB.
    pub fn work(&self, kind: EffectKind) -> f32 {
        self.work.lock().unwrap_or_else(|e| e.into_inner())[kind.index()]
    }

    pub fn strip(&self, source: Source) -> f32 {
        let strips = self.strips.lock().unwrap_or_else(|e| e.into_inner());
        strips.iter().find(|(s, _)| *s == source).map_or(0.0, |(_, p)| *p)
    }

    pub fn out(&self) -> f32 {
        *self.out.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn clear(&self) {
        self.strips.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.out.lock().unwrap_or_else(|e| e.into_inner()) = 0.0;
        *self.work.lock().unwrap_or_else(|e| e.into_inner()) = [0.0; KINDS];
    }
}

/// What a channel of the console carries, as far as a mix is concerned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Role {
    Microphone,
    Pads,
    #[default]
    Other,
    /// A fader with no source on it: silence.
    Nothing,
}

/// What the console says of one channel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fact {
    /// As printed on the console: `4` or `V2`.
    pub label: String,
    /// 0xAARRGGBB, when the console gives the channel one.
    pub colour: Option<u32>,
    pub role: Role,
}

impl Fact {
    /// What a channel is by nature, before the console says anything of it.
    pub fn of(source: Source) -> Fact {
        Fact {
            label: match source {
                Source::Fader(n) | Source::Combo(n) => n.to_string(),
                Source::VirtualFader(n) => format!("V{n}"),
                _ => String::new(),
            },
            colour: None,
            role: match source {
                Source::Combo(_) => Role::Microphone,
                Source::SmartPads => Role::Pads,
                _ => Role::Other,
            },
        }
    }
}

/// One mix as the outputs read it: its values, a counter that goes up at every change, and its meters.
pub struct Live {
    mix: Mutex<Mix>,
    version: AtomicU64,
    gone: AtomicBool,
    pub meters: Meters,
}

impl Live {
    fn new(mix: Mix) -> Arc<Live> {
        Arc::new(Live {
            mix: Mutex::new(mix),
            version: AtomicU64::new(1),
            gone: AtomicBool::new(false),
            meters: Meters::default(),
        })
    }

    pub fn mix(&self) -> Mix {
        self.mix.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    /// The mix was deleted, or another console is shown.
    pub fn gone(&self) -> bool {
        self.gone.load(Ordering::Acquire)
    }

    fn set(&self, mix: Mix) {
        *self.mix.lock().unwrap_or_else(|e| e.into_inner()) = mix;
        self.version.fetch_add(1, Ordering::Release);
    }
}

struct Inner {
    live: Vec<Arc<Live>>,
    store: Store,
    folder: Option<PathBuf>,
    names: HashMap<Source, String>,
    facts: Vec<(Source, Fact)>,
    selected: Option<u16>,
}

/// The mixes of the console that is shown.
pub struct Registry {
    inner: Mutex<Inner>,
    stamp: AtomicU64,
}

/// The registry of the application: the outputs, radio streaming and the page all see this one.
pub fn shared() -> &'static Registry {
    static SHARED: OnceLock<Registry> = OnceLock::new();
    SHARED.get_or_init(Registry::new)
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            inner: Mutex::new(Inner {
                live: Vec::new(),
                store: Store::memory(),
                folder: None,
                names: HashMap::new(),
                facts: Vec::new(),
                selected: None,
            }),
            stamp: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Goes up when a mix is made, deleted, renamed, offered or not, or when another console is shown.
    pub fn stamp(&self) -> u64 {
        self.stamp.load(Ordering::Acquire)
    }

    fn bump(&self) {
        self.stamp.fetch_add(1, Ordering::Release);
    }

    /// Shows the mixes kept in `dir`, the folder of a console. Nothing happens when they already are.
    pub fn use_folder(&self, dir: &Path) {
        let mut inner = self.lock();
        if inner.folder.as_deref() == Some(dir) {
            return;
        }
        let (store, mixes) = Store::in_folder(dir);
        for old in inner.live.drain(..) {
            old.gone.store(true, Ordering::Release);
        }
        inner.live = mixes.into_iter().map(Live::new).collect();
        inner.selected = inner.live.first().map(|l| l.mix().id);
        inner.store = store;
        inner.folder = Some(dir.to_path_buf());
        drop(inner);
        self.bump();
    }

    /// The folder of the console whose mixes are shown, when there is one.
    pub fn folder(&self) -> Option<PathBuf> {
        self.lock().folder.clone()
    }

    /// The names the application shows for the channels (given names of the faders).
    pub fn set_names(&self, names: HashMap<Source, String>) {
        self.lock().names = names;
    }

    /// What the console says of its faders, in its order.
    pub fn set_facts(&self, facts: Vec<(Source, Fact)>) {
        self.lock().facts = facts;
    }

    /// The channels the console told about, in its order; empty when it told nothing yet.
    pub fn known_channels(&self) -> Vec<Source> {
        self.lock().facts.iter().map(|(s, _)| *s).collect()
    }

    /// What is known of a channel: what the console says, else what the channel is by nature.
    pub fn fact(&self, source: Source) -> Fact {
        let told = self.lock().facts.iter().find(|(s, _)| *s == source).map(|(_, f)| f.clone());
        told.unwrap_or_else(|| Fact::of(source))
    }

    /// The name of a channel as the application shows it: given by the person, else its own.
    pub fn channel_name(&self, source: Source) -> String {
        let given = self.lock().names.get(&source).map(|n| clean_name(n)).filter(|n| !n.is_empty());
        given.unwrap_or_else(|| {
            let own = crate::channel_sources::label(source);
            if own.is_empty() { crate::capture::source_label(source) } else { own }
        })
    }

    pub fn snapshot(&self) -> Vec<Mix> {
        self.lock().live.iter().map(|l| l.mix()).collect()
    }

    /// The mixes by id and name, in order.
    pub fn list(&self) -> Vec<(u16, String)> {
        self.lock()
            .live
            .iter()
            .map(|l| {
                let m = l.mix();
                (m.id, m.name)
            })
            .collect()
    }

    pub fn get(&self, id: u16) -> Option<Arc<Live>> {
        self.lock().live.iter().find(|l| l.mix().id == id).cloned()
    }

    pub fn selected(&self) -> Option<u16> {
        let inner = self.lock();
        inner
            .selected
            .filter(|id| inner.live.iter().any(|l| l.mix().id == *id))
            .or_else(|| inner.live.first().map(|l| l.mix().id))
    }

    pub fn select(&self, id: u16) {
        self.lock().selected = Some(id);
    }

    fn keep(inner: &Inner) -> io::Result<()> {
        let all: Vec<Mix> = inner.live.iter().map(|l| l.mix()).collect();
        inner.store.keep(&all)
    }

    /// Makes a mix of `sources` called `name` and selects it.
    pub fn create(&self, name: &str, sources: &[Source]) -> Result<u16, String> {
        let mut inner = self.lock();
        if inner.live.len() >= MOST_MIXES {
            return Err(tr!("There are already {n} mixes", n = MOST_MIXES));
        }
        let id = (1u16..).find(|id| inner.live.iter().all(|l| l.mix().id != *id)).unwrap_or(1);
        let name = clean_name(name);
        let name = if name.is_empty() { tr!("Mix {n}", n = id) } else { name };
        inner.live.push(Live::new(Mix::new(id, &name, sources)));
        inner.selected = Some(id);
        let kept = Registry::keep(&inner);
        drop(inner);
        self.bump();
        kept.map(|()| id).map_err(|e| e.to_string())
    }

    pub fn remove(&self, id: u16) -> Result<(), String> {
        let mut inner = self.lock();
        if let Some(at) = inner.live.iter().position(|l| l.mix().id == id) {
            inner.live.remove(at).gone.store(true, Ordering::Release);
        }
        let kept = Registry::keep(&inner);
        drop(inner);
        self.bump();
        kept.map_err(|e| e.to_string())
    }

    /// Changes a mix: the outputs that read it follow at once, and the file is written. A name is
    /// refused when it is empty. `change` must not ask anything of the registry, which is held meanwhile.
    pub fn edit(&self, id: u16, change: impl FnOnce(&mut Mix)) -> Result<(), String> {
        let inner = self.lock();
        let Some(live) = inner.live.iter().find(|l| l.mix().id == id).cloned() else { return Ok(()) };
        let before = live.mix();
        let mut mix = before.clone();
        change(&mut mix);
        mix.id = id;
        mix.name = clean_name(&mix.name);
        if mix.name.is_empty() {
            return Err(tr!("The mix needs a name"));
        }
        mix = mix.clamped();
        mix.strips = mix.strips.into_iter().map(Strip::clamped).collect();
        let structural =
            (before.name != mix.name) || (before.offer != mix.offer) || (before.stereo != mix.stereo);
        live.set(mix);
        let kept = Registry::keep(&inner);
        drop(inner);
        if structural {
            self.bump();
        }
        kept.map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [Source; 3] = [Source::MainMix, Source::Fader(1), Source::Fader(2)];

    #[test]
    fn mixes_are_made_edited_and_deleted() {
        let registry = Registry::new();
        let a = registry.create("Radio mix", &SOURCES).expect("made");
        let b = registry.create("", &SOURCES).expect("made");
        assert_eq!(registry.list(), [(a, "Radio mix".to_string()), (b, format!("Mix {b}"))]);
        assert_eq!(registry.selected(), Some(b));
        let live = registry.get(a).expect("live");
        let v = live.version();
        registry.edit(a, |m| m.strips[1].level_db = -3.0).expect("edited");
        assert!(live.version() > v);
        assert_eq!(live.mix().strips[1].level_db, -3.0);
        registry.remove(a).expect("deleted");
        assert!(live.gone());
        assert!(registry.get(a).is_none());
        assert_eq!(registry.selected(), Some(b));
    }

    #[test]
    fn an_edit_cannot_leave_a_value_out_of_range_or_a_mix_without_a_name() {
        let registry = Registry::new();
        let id = registry.create("A", &SOURCES).expect("made");
        registry.edit(id, |m| m.strips[1].level_db = 99.0).expect("edited");
        assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, 10.0);
        assert!(registry.edit(id, |m| m.name = "  ".into()).is_err());
        assert_eq!(registry.get(id).expect("live").mix().name, "A");
    }

    #[test]
    fn the_stamp_moves_for_what_the_lists_show_and_not_for_a_level() {
        let registry = Registry::new();
        let id = registry.create("A", &SOURCES).expect("made");
        let s = registry.stamp();
        registry.edit(id, |m| m.strips[1].level_db = -3.0).expect("edited");
        assert_eq!(registry.stamp(), s);
        registry.edit(id, |m| m.name = "B".into()).expect("edited");
        assert!(registry.stamp() > s);
    }

    #[test]
    fn the_mixes_follow_the_console_that_is_shown() {
        let (one, two) = (tempfile::tempdir().expect("dir"), tempfile::tempdir().expect("dir"));
        let registry = Registry::new();
        registry.use_folder(one.path());
        let id = registry.create("A", &SOURCES).expect("made");
        let live = registry.get(id).expect("live");
        registry.use_folder(two.path());
        assert!(live.gone());
        assert!(registry.list().is_empty());
        registry.use_folder(one.path());
        assert_eq!(registry.list(), [(id, "A".to_string())]);
        assert_eq!(registry.selected(), Some(id));
    }

    #[test]
    fn there_is_a_limit_to_the_number_of_mixes() {
        let registry = Registry::new();
        for _ in 0..MOST_MIXES {
            registry.create("", &SOURCES).expect("made");
        }
        assert!(registry.create("one more", &SOURCES).is_err());
    }

    #[test]
    fn meters_fall_slowly_and_rise_at_once() {
        let meters = Meters::default();
        meters.push(&[Source::Fader(1)], &[0.8], 0.9, 0.9);
        meters.push(&[Source::Fader(1)], &[0.0], 0.0, 0.9);
        assert!((meters.strip(Source::Fader(1)) - 0.72).abs() < 1e-6);
        assert!((meters.out() - 0.81).abs() < 1e-6);
        meters.push(&[Source::Fader(1)], &[0.95], 0.0, 0.9);
        assert_eq!(meters.strip(Source::Fader(1)), 0.95);
        assert_eq!(meters.strip(Source::Fader(9)), 0.0);
    }
}
