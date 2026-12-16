//! Latest console state and the fan-out of events to subscribers.
//!
//! The application feeds every [`Update`] of the worker into [`Hub::publish`]; the hub keeps a
//! [`Snapshot`] for read requests and turns state changes into [`Event`]s. Nothing is computed
//! for events while nobody listens.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use opencaster_device::pads;
use serde_json::json;

use super::error::{ApiError, ErrorCode};
use super::exec::Snapshot;
use super::read;
use super::types::{ChannelInfo, Event, MeterInfo, MetersInfo, RecorderInfo, Topic};
use crate::meters::Level;
use crate::view::ConsoleState;
use crate::worker::Update;

/// What a subscriber wants to receive.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// Bit set of [`Topic::bit`].
    pub topics: u8,
    pub channels: Option<Vec<u8>>,
    pub meters_interval: Duration,
}

impl Filter {
    pub fn none() -> Filter {
        Filter { topics: 0, channels: None, meters_interval: Duration::from_millis(100) }
    }

    pub fn all() -> Filter {
        let topics = Topic::ALL.iter().filter(|t| **t != Topic::Meters).fold(0, |m, t| m | t.bit());
        Filter { topics, channels: None, meters_interval: Duration::from_millis(100) }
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

pub struct Hub {
    snapshot: Mutex<Snapshot>,
    subscribers: Mutex<Vec<Subscriber>>,
    next_id: AtomicU64,
    saved: Mutex<Saved>,
    saved_changed: Condvar,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Default for Hub {
    fn default() -> Self {
        Hub {
            snapshot: Mutex::new(Snapshot::empty()),
            subscribers: Mutex::new(Vec::new()),
            next_id: AtomicU64::new(1),
            saved: Mutex::new(Saved::default()),
            saved_changed: Condvar::new(),
        }
    }
}

fn level_info(level: &Level) -> MeterInfo {
    let round = |db: f32| (db * 10.0).round() / 10.0;
    MeterInfo { peak_db: round(level.peak_db), rms_db: round(level.rms_db), clip: level.clip }
}

impl Hub {
    pub fn new() -> Arc<Hub> {
        Arc::new(Hub::default())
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
            Update::Compared { .. }
            | Update::Transfer(_)
            | Update::Shows(_)
            | Update::StorageLent(_)
            | Update::Batch(_)
            | Update::Board(_)
            | Update::Connection(_)
            | Update::Diagnostics(_) => {}
        }
    }

    fn has_listeners(&self) -> bool {
        lock(&self.subscribers).iter().any(|s| s.filter.topics != 0)
    }

    fn wants_meters(&self) -> bool {
        lock(&self.subscribers).iter().any(|s| s.filter.topics & Topic::Meters.bit() != 0)
    }

    fn emit(&self, event: Event) {
        let mut subscribers = lock(&self.subscribers);
        let now = Instant::now();
        let wanted = |s: &Subscriber| {
            s.filter.wants(&event)
                && (event.topic() != Topic::Meters
                    || s.last_meter.is_none_or(|t| now.duration_since(t) >= s.filter.meters_interval))
        };
        if !subscribers.iter().any(wanted) {
            return;
        }
        let body = json!({ "jsonrpc": "2.0", "method": "event", "params": &event });
        let notice = Arc::new(Notice { json: body.to_string().into(), event });
        subscribers.retain_mut(|s| {
            let wants = s.filter.wants(&notice.event)
                && (notice.event.topic() != Topic::Meters
                    || s.last_meter.is_none_or(|t| now.duration_since(t) >= s.filter.meters_interval));
            if !wants {
                return true;
            }
            if notice.event.topic() == Topic::Meters {
                s.last_meter = Some(now);
            }
            (s.sink)(&notice)
        });
    }

    pub fn subscribe(&self, filter: Filter, sink: Sink) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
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
                pads::pads(t)
                    .into_iter()
                    .filter_map(|p| {
                        let key = (
                            u8::try_from(p.bank_in(grid)? + 1).ok()?,
                            u8::try_from(p.slot_in(grid)? + 1).ok()?,
                        );
                        Some((key, (p.name, p.active)))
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
                mic: false,
                detached: false,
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
        let hub = Hub::new();
        let seen = Arc::new(AtomicUsize::new(0));
        let counter = seen.clone();
        hub.subscribe(
            Filter::all(),
            Box::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
                true
            }),
        );
        hub.subscribe(Filter::all(), Box::new(|_| false));
        hub.publish(&Update::State(state(false, 0.5)));
        hub.publish(&Update::State(state(true, 0.5)));
        hub.publish(&Update::State(state(false, 0.5)));
        assert_eq!(seen.load(Ordering::SeqCst), 3);
        assert_eq!(lock(&hub.subscribers).len(), 1);
    }

    #[test]
    fn a_saved_show_wakes_the_waiter() {
        let hub = Hub::new();
        let mark = hub.saved_mark();
        let other = hub.clone();
        let t = std::thread::spawn(move || other.wait_saved(mark, Duration::from_secs(2)));
        std::thread::sleep(Duration::from_millis(20));
        hub.publish(&Update::Saved(Ok(PathBuf::from("/x/show.json"))));
        assert_eq!(t.join().expect("join"), Ok(PathBuf::from("/x/show.json")));
        let late = hub.wait_saved(hub.saved_mark(), Duration::from_millis(10));
        assert_eq!(late.err().map(|e| e.code), Some(ErrorCode::Timeout));
    }
}
