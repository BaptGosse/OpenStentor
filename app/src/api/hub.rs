//! Latest console state and the fan-out of events to subscribers.
//!
//! The application feeds every [`Update`] of the worker into [`Hub::publish`]; the hub keeps a
//! [`Snapshot`] for read requests and turns state changes into [`Event`]s. Nothing is computed
//! for events while nobody listens. Each console has its hub; they share one [`Feed`], where
//! subscribers say whose events they want.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use openstentor_device::pads;
use serde_json::json;

use super::error::{ApiError, ErrorCode};
use super::exec::Snapshot;
use super::read;
use super::types::{ChannelInfo, Event, MeterInfo, MetersInfo, RecorderInfo, Topic};
use crate::board::BoardUpdate;
use crate::fleet::SessionId;
use crate::meters::Level;
use crate::pad_save;
use crate::transfers::{BatchStatus, BatchUpdate};
use crate::view::ConsoleState;
use crate::worker::Update;

/// Whose events a subscriber wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whose {
    /// The console shown, whichever it becomes: its whole state follows a change.
    #[default]
    Shown,
    One(SessionId),
    All,
}

/// What a subscriber wants to receive.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// Bit set of [`Topic::bit`].
    pub topics: u16,
    pub channels: Option<Vec<u8>>,
    pub meters_interval: Duration,
    pub whose: Whose,
}

impl Filter {
    pub fn none() -> Filter {
        Filter {
            topics: 0,
            channels: None,
            meters_interval: Duration::from_millis(100),
            whose: Whose::default(),
        }
    }

    pub fn all() -> Filter {
        Filter { topics: Topic::default_bits(), ..Filter::none() }
    }

    pub fn wants(&self, event: &Event) -> bool {
        if self.topics & event.topic().bit() == 0 {
            return false;
        }
        match (&self.channels, event.channel()) {
            (Some(list), Some(channel)) => list.contains(&channel),
            _ => true,
        }
    }
}

/// An event with its JSON-RPC notification, built once for every subscriber.
#[derive(Debug)]
pub struct Notice {
    pub event: Event,
    pub json: Arc<str>,
    /// Name of the console it is about.
    pub console: String,
}

/// Receives events; returns false when it can no longer accept them, which removes it.
pub type Sink = Box<dyn Fn(&Arc<Notice>) -> bool + Send + Sync>;

struct Subscriber {
    id: u64,
    filter: Filter,
    sink: Sink,
    last_meter: Option<Instant>,
}

#[derive(Default)]
struct Saved {
    count: u64,
    last: Option<Result<PathBuf, String>>,
}

/// Answers of the saves of pad sounds that nobody collected yet.
const PADS_SAVED_KEPT: usize = 16;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The subscribers of every console.
#[derive(Default)]
pub struct Feed {
    subscribers: Mutex<Vec<Subscriber>>,
    next_id: AtomicU64,
    shown: Mutex<Option<SessionId>>,
}

impl Feed {
    pub(super) fn show(&self, id: SessionId) {
        *lock(&self.shown) = Some(id);
    }

    fn concerns(&self, subscriber: &Subscriber, id: SessionId, shown: Option<SessionId>) -> bool {
        match subscriber.filter.whose {
            Whose::All => true,
            Whose::One(one) => one == id,
            Whose::Shown => shown.is_none_or(|s| s == id),
        }
    }

    fn any(&self, id: SessionId, wants: impl Fn(&Filter) -> bool) -> bool {
        let shown = *lock(&self.shown);
        lock(&self.subscribers).iter().any(|s| wants(&s.filter) && self.concerns(s, id, shown))
    }

    /// Sends an event of the console `id`, called `label`, to those who want it; `followers` keeps
    /// it for those who follow the console shown.
    fn emit(&self, id: SessionId, label: &str, event: Event, followers: bool) {
        let shown = *lock(&self.shown);
        let mut subscribers = lock(&self.subscribers);
        let now = Instant::now();
        let wanted = |s: &Subscriber| {
            s.filter.wants(&event)
                && self.concerns(s, id, shown)
                && (!followers || s.filter.whose == Whose::Shown)
                && (event.topic() != Topic::Meters
                    || s.last_meter.is_none_or(|t| now.duration_since(t) >= s.filter.meters_interval))
        };
        let targets: Vec<u64> = subscribers.iter().filter(|s| wanted(s)).map(|s| s.id).collect();
        if targets.is_empty() {
            return;
        }
        let mut params = serde_json::to_value(&event).unwrap_or_default();
        if let Some(params) = params.as_object_mut().filter(|_| !label.is_empty()) {
            params.insert("console".into(), json!(label));
        }
        let body = json!({ "jsonrpc": "2.0", "method": "event", "params": params });
        let notice = Arc::new(Notice { json: body.to_string().into(), event, console: label.to_string() });
        subscribers.retain_mut(|s| {
            if !targets.contains(&s.id) {
                return true;
            }
            if notice.event.topic() == Topic::Meters {
                s.last_meter = Some(now);
            }
            (s.sink)(&notice)
        });
    }

    /// Whether anyone listens to the topic `topic`.
    pub fn wanted(&self, topic: Topic) -> bool {
        lock(&self.subscribers).iter().any(|s| s.filter.topics & topic.bit() != 0)
    }

    /// Sends an event about the application, not about a console, to those who want its topic,
    /// whichever console they follow.
    pub fn emit_application(&self, event: Event) {
        let mut subscribers = lock(&self.subscribers);
        if !subscribers.iter().any(|s| s.filter.wants(&event)) {
            return;
        }
        let params = serde_json::to_value(&event).unwrap_or_default();
        let body = json!({ "jsonrpc": "2.0", "method": "event", "params": params });
        let notice = Arc::new(Notice { json: body.to_string().into(), event, console: String::new() });
        subscribers.retain_mut(|s| !s.filter.wants(&notice.event) || (s.sink)(&notice));
    }

    pub fn subscribe(&self, filter: Filter, sink: Sink) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.subscribers).push(Subscriber { id, filter, sink, last_meter: None });
        id
    }

    pub fn set_filter(&self, id: u64, filter: Filter) {
        if let Some(s) = lock(&self.subscribers).iter_mut().find(|s| s.id == id) {
            s.filter = filter;
            s.last_meter = None;
        }
    }

    pub fn unsubscribe(&self, id: u64) {
        lock(&self.subscribers).retain(|s| s.id != id);
    }
}

/// What is known of one console.
pub struct Hub {
    id: SessionId,
    feed: Arc<Feed>,
    label: Mutex<String>,
    snapshot: Mutex<Snapshot>,
    saved: Mutex<Saved>,
    saved_changed: Condvar,
    pads_saved: Mutex<Vec<(u64, Result<pad_save::Saved, String>)>>,
    pads_saved_changed: Condvar,
}

fn level_info(level: &Level) -> MeterInfo {
    let round = |db: f32| (db * 10.0).round() / 10.0;
    MeterInfo { peak_db: round(level.peak_db), rms_db: round(level.rms_db), clip: level.clip }
}

impl Hub {
    /// The hub of the console `id`, whose events go to the subscribers of `feed`.
    pub fn on(feed: Arc<Feed>, id: SessionId) -> Arc<Hub> {
        Arc::new(Hub {
            id,
            feed,
            label: Mutex::default(),
            snapshot: Mutex::new(Snapshot::empty()),
            saved: Mutex::new(Saved::default()),
            saved_changed: Condvar::new(),
            pads_saved: Mutex::new(Vec::new()),
            pads_saved_changed: Condvar::new(),
        })
    }

    pub(super) fn set_label(&self, label: String) {
        *lock(&self.label) = label;
    }

    /// Sends the whole state to those who follow the console shown, which is now this one.
    pub(super) fn announce(&self) {
        let snap = self.snapshot();
        let nothing = summarize(&ConsoleState::default());
        self.emit_to(Event::Connection(read::connection(snap.link, &snap.detail)), true);
        for event in diff(&nothing, &summarize(&snap.state)) {
            self.emit_to(event, true);
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        lock(&self.snapshot).clone()
    }

    /// Records an update of the worker and sends the events it causes.
    pub fn publish(&self, update: &Update) {
        match update {
            Update::Link { link, detail } => {
                {
                    let mut snap = lock(&self.snapshot);
                    snap.link = *link;
                    snap.detail = detail.clone();
                }
                self.emit(Event::Connection(read::connection(*link, detail)));
            }
            Update::State(state) => {
                let previous = {
                    let mut snap = lock(&self.snapshot);
                    std::mem::replace(&mut snap.state, state.clone())
                };
                if self.has_listeners() {
                    for event in diff(&summarize(&previous), &summarize(state)) {
                        self.emit(event);
                    }
                }
            }
            Update::Meters(frame) => {
                if self.wants_meters() {
                    self.emit(Event::Meters(MetersInfo {
                        channels: frame.strips.iter().map(level_info).collect(),
                        main: level_info(&frame.main),
                    }));
                }
            }
            Update::Saved(result) => {
                let mut saved = lock(&self.saved);
                saved.count += 1;
                saved.last = Some(result.clone());
                self.saved_changed.notify_all();
            }
            Update::Board(BoardUpdate::PadsSaved { id, result }) => self.note_pads_saved(*id, result.clone()),
            Update::Batch(BatchUpdate::Finished(report)) => match &report.status {
                BatchStatus::Failed(why) => self.note_pads_saved(report.id, Err(why.clone())),
                BatchStatus::Cancelled => {
                    self.note_pads_saved(report.id, Err("the transfer was cancelled".into()));
                }
                BatchStatus::Done => {}
            },
            Update::Compared { .. }
            | Update::Transfer(_)
            | Update::Shows(_)
            | Update::StorageLent(_)
            | Update::Batch(_)
            | Update::Board(_)
            | Update::Refused(_)
            | Update::CardFacts(_)
            | Update::CardEjected(_)
            | Update::Connection(_)
            | Update::Diagnostics(_) => {}
        }
    }

    fn has_listeners(&self) -> bool {
        self.feed.any(self.id, |f| f.topics & Topic::console_bits() != 0)
    }

    fn wants_meters(&self) -> bool {
        self.feed.any(self.id, |f| f.topics & Topic::Meters.bit() != 0)
    }

    fn emit(&self, event: Event) {
        self.emit_to(event, false);
    }

    fn emit_to(&self, event: Event, followers: bool) {
        let label = lock(&self.label).clone();
        self.feed.emit(self.id, &label, event, followers);
    }

    fn note_pads_saved(&self, id: u64, result: Result<pad_save::Saved, String>) {
        let mut list = lock(&self.pads_saved);
        if list.len() >= PADS_SAVED_KEPT {
            drop(list.remove(0));
        }
        list.push((id, result));
        self.pads_saved_changed.notify_all();
    }

    /// Waits for the answer to the save of pad sounds numbered `id`: the files it wrote, or why
    /// it could not, such as the console recording.
    pub fn wait_pads_saved(&self, id: u64, timeout: Duration) -> Result<pad_save::Saved, ApiError> {
        let deadline = Instant::now() + timeout;
        let mut list = lock(&self.pads_saved);
        loop {
            if let Some(at) = list.iter().position(|(got, _)| *got == id) {
                let (_, result) = list.remove(at);
                return result.map_err(|why| ApiError::new(ErrorCode::Failed, why));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(ApiError::new(ErrorCode::Timeout, "the sound was not saved in time"));
            }
            list = self.pads_saved_changed.wait_timeout(list, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    /// Marker to give to [`Hub::wait_saved`] before asking the worker to save a show.
    pub fn saved_mark(&self) -> u64 {
        lock(&self.saved).count
    }

    /// Waits for the worker to report a saved show after `mark`.
    pub fn wait_saved(&self, mark: u64, timeout: Duration) -> Result<PathBuf, ApiError> {
        let deadline = Instant::now() + timeout;
        let mut saved = lock(&self.saved);
        while saved.count == mark {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(ApiError::new(ErrorCode::Timeout, "the show was not saved in time"));
            }
            saved = self.saved_changed.wait_timeout(saved, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        match saved.last.clone() {
            Some(Ok(path)) => Ok(path),
            Some(Err(why)) => Err(ApiError::new(ErrorCode::Failed, why)),
            None => Err(ApiError::new(ErrorCode::Internal, "no result for the save")),
        }
    }
}

/// What is compared between two states to find events.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    channels: Vec<ChannelInfo>,
    bank: Option<u8>,
    pads: HashMap<(u8, u8), (String, bool)>,
    recorder: Option<RecorderInfo>,
}

pub fn summarize(state: &ConsoleState) -> Summary {
    let tree = state.tree.as_deref();
    Summary {
        channels: read::channels(state),
        bank: tree.map(|_| u8::try_from(state.bank + 1).unwrap_or(u8::MAX)),
        pads: tree
            .map(|t| {
                let grid = pads::Grid::of(t);
                let shown = Some(state.bank);
                let held: Vec<usize> =
                    pads::pad_buttons(t).into_iter().filter(|b| b.pressed).map(|b| b.index).collect();
                pads::pads(t)
                    .into_iter()
                    .filter_map(|p| {
                        let (bank, slot) = (p.bank_in(grid)?, p.slot_in(grid)?);
                        let key = (u8::try_from(bank + 1).ok()?, u8::try_from(slot + 1).ok()?);
                        let pressed =
                            p.kind == pads::PadType::Video && shown == Some(bank) && held.contains(&slot);
                        Some((key, (p.name, p.active || pressed)))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        recorder: tree.map(|t| read::recorder(Some(t))),
    }
}

fn same_channel(a: &ChannelInfo, b: &ChannelInfo) -> bool {
    a.label == b.label
        && a.name == b.name
        && a.muted == b.muted
        && a.listening == b.listening
        && (a.level - b.level).abs() < 0.004
}

/// Events that take `before` to `after`.
pub fn diff(before: &Summary, after: &Summary) -> Vec<Event> {
    let mut events = Vec::new();
    for (i, channel) in after.channels.iter().enumerate() {
        if before.channels.get(i).is_none_or(|b| !same_channel(b, channel)) {
            events.push(Event::Channel(channel.clone()));
        }
    }
    if let Some(bank) = after.bank.filter(|b| before.bank != Some(*b)) {
        events.push(Event::Bank { bank });
    }
    let mut changed: Vec<_> = after
        .pads
        .iter()
        .filter(|(key, value)| before.pads.get(*key) != Some(*value))
        .map(|((bank, pad), (name, active))| Event::Pad {
            bank: *bank,
            pad: *pad,
            name: name.clone(),
            active: *active,
        })
        .collect();
    changed.sort_by_key(|e| match e {
        Event::Pad { bank, pad, .. } => (*bank, *pad),
        _ => (0, 0),
    });
    events.extend(changed);
    if let Some(recorder) = &after.recorder {
        let moved = match &before.recorder {
            None => true,
            Some(b) => {
                b.state != recorder.state
                    || (recorder.state == "recording" && b.elapsed_ms / 1000 != recorder.elapsed_ms / 1000)
            }
        };
        if moved {
            events.push(Event::Recorder(recorder.clone()));
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::StripState;
    use std::sync::atomic::AtomicUsize;

    fn state(muted: bool, level: f32) -> ConsoleState {
        ConsoleState {
            strips: vec![StripState {
                name: String::new(),
                given: false,
                mic: false,
                detached: false,
                can_hand_back: false,
                label: "1".into(),
                colour: None,
                level,
                anchor: None,
                muted,
                listening: false,
                is_virtual: false,
            }],
            ..ConsoleState::default()
        }
    }

    #[test]
    fn a_change_of_channel_gives_one_event() {
        let events = diff(&summarize(&state(false, 0.5)), &summarize(&state(true, 0.5)));
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], Event::Channel(c) if c.muted && c.channel == 1));
        assert!(diff(&summarize(&state(false, 0.5)), &summarize(&state(false, 0.501))).is_empty());
    }

    #[test]
    fn filters_select_topics_and_channels() {
        let mut filter = Filter::all();
        assert!(filter.wants(&Event::Bank { bank: 1 }));
        assert!(!filter.wants(&Event::Meters(MetersInfo {
            channels: vec![],
            main: MeterInfo { peak_db: 0.0, rms_db: 0.0, clip: false }
        })));
        filter.channels = Some(vec![2]);
        let channel = |n| {
            Event::Channel(ChannelInfo {
                channel: n,
                label: n.to_string(),
                name: String::new(),
                title: String::new(),
                is_virtual: false,
                muted: false,
                listening: false,
                level: 0.0,
            })
        };
        assert!(filter.wants(&channel(2)));
        assert!(!filter.wants(&channel(3)));
        assert!(filter.wants(&Event::Bank { bank: 2 }));
    }

    #[test]
    fn subscribers_receive_and_slow_ones_are_removed() {
        let feed: Arc<Feed> = Arc::default();
        let hub = Hub::on(feed.clone(), SessionId::next());
        let seen = Arc::new(AtomicUsize::new(0));
        let counter = seen.clone();
        feed.subscribe(
            Filter::all(),
            Box::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
                true
            }),
        );
        feed.subscribe(Filter::all(), Box::new(|_| false));
        hub.publish(&Update::State(state(false, 0.5)));
        hub.publish(&Update::State(state(true, 0.5)));
        hub.publish(&Update::State(state(false, 0.5)));
        assert_eq!(seen.load(Ordering::SeqCst), 3);
        assert_eq!(lock(&feed.subscribers).len(), 1);
    }

    #[test]
    fn a_saved_show_wakes_the_waiter() {
        let hub = Hub::on(Arc::default(), SessionId::next());
        let mark = hub.saved_mark();
        let other = hub.clone();
        let t = std::thread::spawn(move || other.wait_saved(mark, Duration::from_secs(2)));
        std::thread::sleep(Duration::from_millis(20));
        hub.publish(&Update::Saved(Ok(PathBuf::from("/x/show.json"))));
        assert_eq!(t.join().expect("join"), Ok(PathBuf::from("/x/show.json")));
        let late = hub.wait_saved(hub.saved_mark(), Duration::from_millis(10));
        assert_eq!(late.err().map(|e| e.code), Some(ErrorCode::Timeout));
    }

    #[test]
    fn events_say_whose_they_are_and_go_to_those_who_asked() {
        let feed: Arc<Feed> = Arc::default();
        let (a, b) = (SessionId::next(), SessionId::next());
        let hubs = [a, b].map(|id| Hub::on(feed.clone(), id));
        hubs[0].set_label("A".into());
        hubs[1].set_label("B".into());
        feed.show(a);
        let listen = |whose: Whose| {
            let seen: Arc<Mutex<Vec<String>>> = Arc::default();
            let list = seen.clone();
            let sink = move |n: &Arc<Notice>| {
                assert!(n.json.contains(&format!("\"console\":\"{}\"", n.console)));
                lock(&list).push(n.console.clone());
                true
            };
            feed.subscribe(Filter { whose, ..Filter::all() }, Box::new(sink));
            move || std::mem::take(&mut *lock(&seen)).concat()
        };
        let (shown, only_b, all) = (listen(Whose::Shown), listen(Whose::One(b)), listen(Whose::All));
        let change = |muted| {
            for hub in &hubs {
                hub.publish(&Update::State(state(muted, 0.5)));
            }
        };
        change(false);
        assert_eq!((shown(), only_b(), all()), ("A".into(), "B".into(), "AB".to_string()));
        feed.show(b);
        hubs[1].announce();
        assert_eq!((shown(), only_b(), all()), ("BB".into(), String::new(), String::new()), "its state");
        change(true);
        assert_eq!((shown(), only_b(), all()), ("B".into(), "B".into(), "AB".to_string()));
    }
}
