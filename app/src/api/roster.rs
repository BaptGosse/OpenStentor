//! The consoles the automation interface can reach, and how a request names one of them.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::error::{ApiError, ErrorCode};
use super::hub::{Feed, Hub};
use super::read;
use super::types::{Command, ConsoleEntry};
use crate::fleet::{self, Remote, SessionEvent, SessionId};

/// Shortest beginning of a key that names a console.
const MIN_KEY: usize = 4;

/// One console, with what is known of it.
pub struct Entry {
    pub remote: Remote,
    pub hub: Arc<Hub>,
}

impl Entry {
    fn is_live(&self) -> bool {
        self.hub.snapshot().link.is_live()
    }
}

#[derive(Default)]
pub struct Roster {
    entries: Mutex<Vec<Arc<Entry>>>,
    shown: Mutex<Option<SessionId>>,
    feed: Arc<Feed>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A name as part of an OSC address.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Positions of the consoles that `wanted` names, each console having some `names` and a key. The
/// first of these that gives any decides: a whole name, the number in the list, the beginning of a
/// key, some words of a name.
pub fn named(wanted: &str, names: &[Vec<String>], keys: &[Option<String>]) -> Vec<usize> {
    let name = slug(wanted);
    let by_name = |fits: &dyn Fn(&str) -> bool| -> Vec<usize> {
        let fit = |i: &usize| names[*i].iter().any(|n| fits(&slug(n)));
        (0..names.len()).filter(|i| !name.is_empty() && fit(i)).collect()
    };
    let whole = by_name(&|n| n == name);
    if !whole.is_empty() {
        return whole;
    }
    if let Ok(number) = wanted.parse::<usize>()
        && (1..=names.len()).contains(&number)
    {
        return vec![number - 1];
    }
    if wanted.len() >= MIN_KEY {
        let start = wanted.to_lowercase();
        let fit = |key: &Option<String>| key.as_ref().is_some_and(|k| k.starts_with(&start));
        let by_key: Vec<usize> = (0..keys.len()).filter(|i| fit(&keys[*i])).collect();
        if !by_key.is_empty() {
            return by_key;
        }
    }
    by_name(&|n| name.split('-').all(|word| n.split('-').any(|w| w == word)))
}

impl Roster {
    pub fn new() -> Arc<Roster> {
        Arc::new(Roster::default())
    }

    /// Records what happens to a session: call it with every event of the [`fleet::Fleet`].
    pub fn record(&self, id: SessionId, event: &SessionEvent) {
        match event {
            SessionEvent::Opened(remote) => {
                let hub = Hub::on(self.feed.clone(), id);
                lock(&self.entries).push(Arc::new(Entry { remote: remote.clone(), hub }));
                let first = lock(&self.shown).is_none();
                if first {
                    self.show(id);
                }
                self.relabel();
            }
            SessionEvent::Assigned => self.relabel(),
            SessionEvent::Update(update) => {
                if matches!(update, crate::worker::Update::Link { .. }) {
                    self.relabel();
                }
                if let Some(entry) = self.entry(id) {
                    entry.hub.publish(update);
                }
            }
        }
    }

    /// The names changed: events carry the new ones.
    pub fn relabel(&self) {
        let entries = self.entries();
        for (entry, label) in entries.iter().zip(self.labels()) {
            entry.hub.set_label(label);
        }
    }

    /// The console used by requests that name none. Those who follow it get its whole state.
    pub fn show(&self, id: SessionId) {
        let before = lock(&self.shown).replace(id);
        if before == Some(id) {
            return;
        }
        self.feed.show(id);
        if let Some(entry) = self.entry(id) {
            entry.hub.announce();
        }
    }

    pub fn feed(&self) -> &Arc<Feed> {
        &self.feed
    }

    pub fn entries(&self) -> Vec<Arc<Entry>> {
        lock(&self.entries).clone()
    }

    pub fn entry(&self, id: SessionId) -> Option<Arc<Entry>> {
        lock(&self.entries).iter().find(|e| e.remote.id() == id).cloned()
    }

    /// The console shown, or the first one.
    pub fn shown(&self) -> Option<Arc<Entry>> {
        let shown = *lock(&self.shown);
        shown.and_then(|id| self.entry(id)).or_else(|| lock(&self.entries).first().cloned())
    }

    fn labels(&self) -> Vec<String> {
        let remotes: Vec<Remote> = self.entries().iter().map(|e| e.remote.clone()).collect();
        fleet::labels(&remotes)
    }

    pub fn list(&self, with_keys: bool) -> Vec<ConsoleEntry> {
        let shown = self.shown().map(|e| e.remote.id());
        self.entries()
            .iter()
            .zip(self.labels())
            .enumerate()
            .map(|(i, (entry, name))| ConsoleEntry {
                number: u32::try_from(i + 1).unwrap_or(u32::MAX),
                name,
                model: entry.remote.seat().model(),
                key: entry.remote.seat().key().filter(|_| with_keys).map(|k| k.to_hex()),
                state: read::link_name(entry.hub.snapshot().link).into(),
                shown: Some(entry.remote.id()) == shown,
            })
            .collect()
    }

    fn describe(&self) -> String {
        let names: Vec<String> =
            self.list(false).iter().map(|c| format!("{} ({})", c.name, c.number)).collect();
        names.join(", ")
    }

    /// The console called `wanted`: its name, its number in the list, or the beginning of its key.
    pub fn find(&self, wanted: &str) -> Result<Arc<Entry>, ApiError> {
        let wanted = wanted.trim();
        let entries = self.entries();
        let names: Vec<Vec<String>> = entries
            .iter()
            .zip(self.labels())
            .map(|(entry, label)| entry.remote.seat().name().into_iter().chain([label]).collect())
            .collect();
        let keys: Vec<Option<String>> =
            entries.iter().map(|e| e.remote.seat().key().map(|k| k.to_hex())).collect();
        let found: Vec<&Arc<Entry>> =
            named(wanted, &names, &keys).into_iter().filter_map(|i| entries.get(i)).collect();
        match found.as_slice() {
            [one] => Ok(Arc::clone(one)),
            [] => Err(ApiError::new(
                ErrorCode::UnknownConsole,
                format!("no console is called \"{wanted}\"; those known are {}", self.describe()),
            )),
            _ => Err(ApiError::new(
                ErrorCode::AmbiguousConsole,
                format!("\"{wanted}\" names several consoles: {}", self.describe()),
            )),
        }
    }

    /// The console a command is for. Without a name it is the one shown, unless the command cannot
    /// be taken back and several consoles would answer.
    pub fn target(&self, command: &Command, wanted: Option<&str>) -> Result<Arc<Entry>, ApiError> {
        if let Some(wanted) = wanted {
            return self.find(wanted);
        }
        self.refuse_unnamed(command)?;
        self.shown().ok_or_else(|| ApiError::new(ErrorCode::NotConnected, "no console is known yet"))
    }

    /// Refuses a command that cannot be taken back and names no console, while several are connected.
    pub fn refuse_unnamed(&self, command: &Command) -> Result<(), ApiError> {
        if command.cannot_be_undone() && self.entries().iter().filter(|e| e.is_live()).count() > 1 {
            return Err(ApiError::new(
                ErrorCode::AmbiguousConsole,
                format!(
                    "several consoles are connected: {}. Say which one this command is for, with \
                     \"console\" (--console on the command line)",
                    self.describe()
                ),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consoles::{Bases, Registry};
    use crate::fleet::{Fleet, Seat};
    use crate::worker::{DemoDesk, Link, Source, Update};

    /// Two consoles that do nothing, named like the real ones.
    fn two(dir: &std::path::Path, models: &[Source]) -> Arc<Roster> {
        let registry = Arc::new(Registry::open(Bases::below(dir)));
        let desk = DemoDesk::new(models);
        let roster = Roster::new();
        for i in 0..models.len() {
            let seat = Arc::new(Seat::new(SessionId::next(), registry.clone()));
            seat.occupy(desk.owner(i).expect("console"));
            let (commands, _) = std::sync::mpsc::channel();
            let remote = Remote::new(seat, commands);
            let id = remote.id();
            roster.record(id, &SessionEvent::Opened(remote));
            let up = Update::Link { link: Link::Connected, detail: String::new() };
            roster.record(id, &SessionEvent::Update(up));
        }
        roster
    }

    fn number(roster: &Roster, entry: Result<Arc<Entry>, ApiError>) -> Result<u32, ErrorCode> {
        let id = entry.map_err(|e| e.code)?.remote.id();
        let at = roster.entries().iter().position(|e| e.remote.id() == id).expect("known");
        Ok(at as u32 + 1)
    }

    #[test]
    fn a_console_is_named_by_its_name_its_number_or_its_key() {
        let dir = tempfile::tempdir().expect("dir");
        let roster = two(dir.path(), &[Source::Demo, Source::DemoDuo]);
        assert_eq!(number(&roster, roster.find("rødecaster duo")), Ok(2));
        assert_eq!(number(&roster, roster.find("rødecaster-pro-ii")), Ok(1), "as in an OSC address");
        assert_eq!(number(&roster, roster.find("2")), Ok(2));
        let key = roster.list(true)[0].key.clone().expect("key");
        assert_eq!(number(&roster, roster.find(&key)), Ok(1));
        assert_eq!(number(&roster, roster.find(&key[..6])), Ok(1));
        assert_eq!(number(&roster, roster.find("duo")), Ok(2), "a word is enough when one console has it");
        assert_eq!(number(&roster, roster.find("Pro II")), Ok(1));
        assert_eq!(number(&roster, roster.find("rødecaster")), Err(ErrorCode::AmbiguousConsole));
        assert_eq!(number(&roster, roster.find("studio")), Err(ErrorCode::UnknownConsole));
        assert_eq!(number(&roster, roster.find("3")), Err(ErrorCode::UnknownConsole));
        assert_eq!(number(&roster, roster.find("")), Err(ErrorCode::UnknownConsole));
        assert!(roster.list(false).iter().all(|c| c.key.is_none()), "keys stay on this computer");
    }

    #[test]
    fn a_command_that_cannot_be_taken_back_has_to_name_its_console() {
        let dir = tempfile::tempdir().expect("dir");
        let roster = two(dir.path(), &[Source::Demo, Source::Demo]);
        let mute = Command::ChannelMute { channel: 1.into(), muted: true };
        assert_eq!(number(&roster, roster.target(&mute, None)), Ok(1), "the one shown");
        roster.show(roster.entries()[1].remote.id());
        assert_eq!(number(&roster, roster.target(&mute, None)), Ok(2));
        let stop = Command::RecorderStop;
        let refused = roster.target(&stop, None).err().expect("refused");
        assert_eq!(refused.code, ErrorCode::AmbiguousConsole);
        assert!(refused.message.contains("demo-1") && refused.message.contains("demo-2"), "{refused}");
        assert_eq!(number(&roster, roster.target(&stop, Some("1"))), Ok(1));
        let gone = Update::Link { link: Link::Searching, detail: String::new() };
        roster.record(roster.entries()[0].remote.id(), &SessionEvent::Update(gone));
        assert_eq!(number(&roster, roster.target(&stop, None)), Ok(2), "only one would answer");
    }

    #[test]
    fn names_make_addresses() {
        assert_eq!(slug("RØDECaster Pro II (usb 8-1.1)"), "rødecaster-pro-ii-usb-8-1-1");
        assert_eq!(slug("  Studio / B "), "studio-b");
        assert_eq!(slug("//"), "");
    }

    #[test]
    fn a_fleet_fills_the_roster() {
        let dir = tempfile::tempdir().expect("dir");
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let roster = Roster::new();
        let record = roster.clone();
        let fleet =
            Fleet::demo(&[Source::Demo, Source::DemoDuo], registry, move |id, e| record.record(id, &e));
        assert_eq!(roster.entries().len(), 2);
        assert!(roster.list(false)[0].shown);
        fleet.stop();
    }
}
