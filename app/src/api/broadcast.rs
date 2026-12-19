//! The commands about what leaves the application: OBS, radio streaming, sharing on the local
//! network and the mixes made on this computer. They need no console, so they are answered before
//! one is looked for, like the soundboard ([`super::tiles`]), and the events of their topics come
//! from [`Watch`].
//!
//! OBS and the mixes are read where they live. Radio streaming and the local network belong to the
//! interface thread, so a request waits for it ([`on_interface`]). Nothing here ever returns a
//! password or a key: the private link of the HTTP stream and the address of a server are given on
//! the local socket only.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::hub::Feed;
use super::obs::{self, Do};
use super::types::{
    ChannelRef, Command, Event, LanInfo, LanOutputInfo, MixEffectInfo, MixInfo, MixStripInfo, MixesInfo,
    ObsInfo, Pick, Topic,
};
use crate::lan::bus::source_slug;
use crate::lan::{self, LanPrefs};
use crate::meters::Source;
use crate::pages::app_settings as settings;
use crate::softmix::chain::{EffectKind, KINDS};
use crate::softmix::model::{CEILING_DB, FLOOR_DB, Mix, Strip};
use crate::softmix::starts::{self, Start};
use crate::softmix::{self, offer, registry::Registry};

/// How long a request waits for the interface thread.
const INTERFACE_WAIT: Duration = Duration::from_secs(5);
/// How long the watcher waits for it: it must stay ready to stop.
const WATCH_WAIT: Duration = Duration::from_secs(1);
/// How often the watcher looks at what has no event of its own.
const WATCH_EVERY: Duration = Duration::from_millis(300);

/// The outputs of the local network: name, what to call it, the switch of its row in the settings.
const LAN_OUTPUTS: [(&str, &str, &str); 6] = [
    ("http", "HTTP stream", "http.on"),
    ("rtp", "RTP stream", "rtp.on"),
    ("rtsp", "RTSP stream", "rtsp.on"),
    ("ndi", "NDI audio", "ndi.on"),
    ("vban-send", "VBAN intercom, send", "vban.send.on"),
    ("vban-receive", "VBAN intercom, receive", "vban.recv.on"),
];

/// True for the commands this module answers.
pub fn is_broadcast_command(command: &Command) -> bool {
    matches!(
        command,
        Command::ObsState
            | Command::ObsScene { .. }
            | Command::ObsTransition
            | Command::ObsStudio { .. }
            | Command::StreamingState
            | Command::StreamingStart { .. }
            | Command::StreamingStop { .. }
            | Command::LanState
            | Command::LanShare { .. }
            | Command::LanOutput { .. }
            | Command::Mixes
            | Command::MixStrip { .. }
            | Command::MixCreate { .. }
            | Command::MixChannels { .. }
            | Command::MixEffect { .. }
            | Command::MixOffer { .. }
    )
}

fn to_json<T: Serialize>(value: &T) -> Json {
    serde_json::to_value(value).unwrap_or(Json::Null)
}

fn invalid(message: impl Into<String>) -> ApiError {
    ApiError::new(ErrorCode::InvalidParams, message)
}

/// The answer to `command`, or `None` when it is not about what leaves the application.
pub fn answer(command: &Command, access: Access) -> Option<Result<Json, ApiError>> {
    let local = access == Access::Local;
    Some(match command {
        Command::ObsState => Ok(to_json(&obs_info(&obs::live().state()))),
        Command::ObsScene { scene } => obs_scene(scene),
        Command::ObsTransition => obs_do(&Do::Take),
        Command::ObsStudio { on } => obs_do(&Do::Studio(*on)),
        Command::StreamingState => {
            on_interface(INTERFACE_WAIT, move || settings::streaming_report(local)).map(|info| to_json(&info))
        }
        Command::StreamingStart { destination } => {
            let destination = destination.clone();
            on_interface(INTERFACE_WAIT, move || settings::streaming_start(destination.as_ref(), local))
                .and_then(|done| done)
                .map(|()| json!({ "ok": true }))
        }
        Command::StreamingStop { destination } => {
            let destination = destination.clone();
            on_interface(INTERFACE_WAIT, move || settings::streaming_stop(destination.as_ref(), local))
                .and_then(|done| done)
                .map(|()| json!({ "ok": true }))
        }
        Command::LanState => lan_state(access),
        Command::LanShare { on } => lan_switch("http", *on, access),
        Command::LanOutput { name, on } => lan_switch(name, *on, access),
        Command::Mixes => Ok(to_json(&mixes_info(softmix::shared()))),
        Command::MixStrip { mix, channel, level_db, muted, in_mix } => {
            strip_change(softmix::shared(), mix, channel, *level_db, *muted, *in_mix)
        }
        Command::MixCreate { start, name, offer } => {
            let registry = softmix::shared();
            let sources = starts::sources(registry);
            create(registry, &sources, start.as_deref(), name.as_deref(), offer.unwrap_or(false))
        }
        Command::MixChannels { mix, channels } => choose_channels(softmix::shared(), mix, channels),
        Command::MixEffect { mix, effect, on, settings, place } => {
            effect_change(softmix::shared(), mix, effect, *on, settings, *place)
        }
        Command::MixOffer { mix, on } => find_mix(softmix::shared(), mix)
            .and_then(|m| mix_change(softmix::shared(), m.id, |m| m.offer = *on)),
        _ => return None,
    })
}

/// Runs `job` on the interface thread and waits for what it returns.
fn on_interface<T: Send + 'static>(
    wait: Duration,
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    let (tx, rx) = sync_channel(1);
    slint::invoke_from_event_loop(move || {
        let _ = tx.send(job());
    })
    .map_err(|_| ApiError::new(ErrorCode::NotRunning, "the window of the application is not running"))?;
    rx.recv_timeout(wait)
        .map_err(|_| ApiError::new(ErrorCode::Timeout, "the application did not answer in time"))
}

/// OBS as it is now; the connection is told as the person sees it.
pub fn obs_info(state: &obs::State) -> ObsInfo {
    let (word, detail) = match &state.link {
        obs::Link::Off => ("off", String::new()),
        obs::Link::Connecting => ("connecting", String::new()),
        obs::Link::Connected => ("connected", String::new()),
        obs::Link::Down(failure) => ("down", failure.text()),
    };
    let connected = state.link == obs::Link::Connected;
    ObsInfo {
        state: word.into(),
        connected,
        detail,
        scenes: state.scenes.clone(),
        program: state.program.clone(),
        preview: state.preview.clone(),
        studio: state.studio,
        recording: state.recording,
        streaming: state.streaming,
    }
}

fn obs_error(failure: obs::Failure) -> ApiError {
    use obs::Failure as F;
    let code = match &failure {
        F::Unreachable(_) | F::PasswordNeeded | F::WrongPassword | F::Lost => ErrorCode::NotConnected,
        F::SceneMissing(_) | F::SourceMissing(_) => ErrorCode::InvalidParams,
        F::StudioOff | F::BadState(_) => ErrorCode::WrongState,
        F::ReplayOff | F::Refused(_) => ErrorCode::Failed,
    };
    ApiError::new(code, failure.text())
}

fn obs_do(what: &Do) -> Result<Json, ApiError> {
    obs::global().perform(what).map(|()| json!({ "ok": true })).map_err(obs_error)
}

/// Refuses a scene that OBS is known not to have; when its scenes are not known, OBS decides.
fn check_scene(state: &obs::State, scene: &str) -> Result<(), ApiError> {
    if scene.trim().is_empty() {
        return Err(invalid("scene must name a scene of OBS"));
    }
    if !state.scenes.is_empty() && !state.scenes.iter().any(|s| s == scene) {
        return Err(invalid(format!(
            "OBS has no scene called \"{scene}\"; its scenes are {}",
            state.scenes.join(", ")
        )));
    }
    Ok(())
}

fn obs_scene(scene: &str) -> Result<Json, ApiError> {
    check_scene(&obs::live().state(), scene)?;
    obs_do(&Do::Switch(scene.to_string()))
}

/// The name of an output as the switch table spells it, whatever the case.
fn lan_name(name: &str) -> Option<&'static str> {
    let wanted = name.trim().to_lowercase().replace('_', "-");
    LAN_OUTPUTS.iter().find(|(n, _, _)| *n == wanted).map(|(n, _, _)| *n)
}

/// The key of the switch of the output `name` in the rows of the settings.
pub fn lan_switch_key(name: &str) -> Option<&'static str> {
    let name = lan_name(name)?;
    LAN_OUTPUTS.iter().find(|(n, _, _)| *n == name).map(|(_, _, key)| *key)
}

fn lan_is_on(prefs: &LanPrefs, name: &str) -> bool {
    match name {
        "http" => prefs.http_on,
        "rtp" => prefs.rtp_on,
        "rtsp" => prefs.rtsp_on,
        "ndi" => prefs.ndi_on,
        "vban-send" => prefs.vban_send_on,
        "vban-receive" => prefs.vban_recv_on,
        _ => false,
    }
}

/// Every output with what it says. The private link of the HTTP stream is left out unless the
/// request comes from the local socket.
pub fn lan_info(prefs: &LanPrefs, state: &dyn Fn(&str) -> lan::State, access: Access) -> LanInfo {
    let outputs = LAN_OUTPUTS
        .iter()
        .map(|(name, label, _)| {
            let said = state(name);
            let private = *name == "http" && prefs.http_private;
            let counted = (said.count, *name);
            let (listeners, packets) = match counted {
                (n, "http" | "rtsp") => (Some(n), None),
                (n, "rtp" | "vban-send" | "vban-receive") => (None, Some(n)),
                _ => (None, None),
            };
            LanOutputInfo {
                name: (*name).into(),
                label: (*label).into(),
                on: lan_is_on(prefs, name),
                running: said.running,
                text: if said.text.is_empty() { said.note } else { said.text },
                address: (!said.address.is_empty() && (access == Access::Local || !private))
                    .then_some(said.address),
                who: said.who,
                private,
                listeners,
                packets,
            }
        })
        .collect();
    LanInfo { sharing: prefs.http_on, outputs }
}

fn lan_state(access: Access) -> Result<Json, ApiError> {
    on_interface(INTERFACE_WAIT, move || settings::lan_report(access))?
        .map(|info| to_json(&info))
        .ok_or_else(settings_closed)
}

fn settings_closed() -> ApiError {
    ApiError::new(ErrorCode::NotRunning, "the settings of the application are not open yet")
}

/// What the network may not turn on: playing what another computer sends into the console.
fn check_lan_switch(name: &str, on: bool, access: Access) -> Result<&'static str, ApiError> {
    let known = lan_name(name).ok_or_else(|| {
        let names: Vec<&str> = LAN_OUTPUTS.iter().map(|(n, _, _)| *n).collect();
        invalid(format!("no output is called \"{}\"; the outputs are {}", name.trim(), names.join(", ")))
    })?;
    if on && known == "vban-receive" && access != Access::Local {
        return Err(ApiError::new(
            ErrorCode::NotAllowed,
            "playing a stream into the console is turned on from the application or the local socket only",
        ));
    }
    Ok(known)
}

fn lan_switch(name: &str, on: bool, access: Access) -> Result<Json, ApiError> {
    let known = check_lan_switch(name, on, access)?;
    let output = on_interface(INTERFACE_WAIT, move || settings::lan_switch(known, on, access))?
        .ok_or_else(settings_closed)??;
    Ok(json!({ "ok": true, "output": output }))
}

fn strip_info(position: usize, strip: &Strip, name: String) -> MixStripInfo {
    MixStripInfo {
        channel: u32::try_from(position).unwrap_or(u32::MAX),
        source: source_slug(strip.source),
        name,
        in_mix: strip.in_mix,
        muted: strip.mute,
        level_db: strip.level_db,
        pan: strip.pan,
        around: strip.around,
    }
}

fn mix_info(mix: &Mix, registry: &Registry) -> MixInfo {
    MixInfo {
        id: u32::from(mix.id),
        name: mix.name.clone(),
        stereo: mix.stereo,
        limiter: mix.limiter,
        offer: mix.offer,
        microphone: offer::offer_of(mix.id).filter(|o| mix.offer && !o.name.is_empty()).map(|o| o.name),
        delay_ms: mix.chain.delay_ms(),
        effects: mix
            .chain
            .effects()
            .iter()
            .map(|e| MixEffectInfo {
                effect: e.kind.slug().into(),
                on: e.on,
                settings: e.kind.params().iter().zip(e.values).map(|(p, v)| (p.key.into(), v)).collect(),
            })
            .collect(),
        channels: mix
            .strips
            .iter()
            .enumerate()
            .map(|(i, s)| strip_info(i + 1, s, registry.channel_name(s.source)))
            .collect(),
    }
}

/// The mixes of the console that is shown, with their channels.
pub fn mixes_info(registry: &Registry) -> MixesInfo {
    MixesInfo { mixes: registry.snapshot().iter().map(|m| mix_info(m, registry)).collect() }
}

fn find_mix(registry: &Registry, pick: &Pick) -> Result<Mix, ApiError> {
    let mixes = registry.snapshot();
    let by_id = |n: u32| {
        mixes.iter().find(|m| u32::from(m.id) == n).cloned().ok_or_else(|| {
            invalid(format!("no mix has the number {n}; mixes.list shows the mixes of this computer"))
        })
    };
    let name = match pick {
        Pick::Number(n) => return by_id(*n),
        Pick::Name(name) => name.trim(),
    };
    if let Ok(n) = name.parse::<u32>() {
        return by_id(n);
    }
    let wanted = name.to_lowercase();
    let found: Vec<&Mix> = mixes.iter().filter(|m| m.name.to_lowercase() == wanted).collect();
    match found.as_slice() {
        [one] => Ok((*one).clone()),
        [] => {
            Err(invalid(format!("no mix is called \"{name}\"; mixes.list shows the mixes of this computer")))
        }
        _ => Err(invalid(format!("\"{name}\" names several mixes; use the number"))),
    }
}

/// Position in the mix (from 0) of the channel `channel` names: its position from 1, its source
/// (`fader-1`) or its name, whatever the case. A number always means the position.
fn find_strip(mix: &Mix, channel: &ChannelRef, registry: &Registry) -> Result<usize, ApiError> {
    let count = mix.strips.len();
    let by_number = |n: u32| match usize::try_from(n).ok().and_then(|n| n.checked_sub(1)) {
        Some(i) if i < count => Ok(i),
        _ => Err(ApiError::new(
            ErrorCode::UnknownChannel,
            format!("the mix \"{}\" has no channel {n}; its channels are numbered 1 to {count}", mix.name),
        )),
    };
    let name = match channel {
        ChannelRef::Number(n) => return by_number(*n),
        ChannelRef::Name(name) => name.trim(),
    };
    if let Ok(n) = name.parse::<u32>() {
        return by_number(n);
    }
    let wanted = name.to_lowercase();
    let mut found: Vec<usize> =
        (0..count).filter(|i| source_slug(mix.strips[*i].source).to_lowercase() == wanted).collect();
    if found.is_empty() {
        found = (0..count)
            .filter(|i| registry.channel_name(mix.strips[*i].source).to_lowercase() == wanted)
            .collect();
    }
    match found.as_slice() {
        [one] => Ok(*one),
        [] => Err(ApiError::new(
            ErrorCode::UnknownChannel,
            format!(
                "the mix \"{}\" has no channel called \"{name}\"; use a number from 1 to {count}, a source such as fader-1, or a name",
                mix.name
            ),
        )),
        _ => Err(ApiError::new(
            ErrorCode::AmbiguousChannel,
            format!("\"{name}\" matches several channels of the mix; use the number"),
        )),
    }
}

fn strip_change(
    registry: &Registry,
    mix: &Pick,
    channel: &ChannelRef,
    level_db: Option<f32>,
    muted: Option<bool>,
    in_mix: Option<bool>,
) -> Result<Json, ApiError> {
    if level_db.is_none() && muted.is_none() && in_mix.is_none() {
        return Err(invalid("give level_db, muted or in"));
    }
    if let Some(db) = level_db
        && !(db.is_finite() && (FLOOR_DB..=CEILING_DB).contains(&db))
    {
        return Err(invalid(format!("level_db goes from {FLOOR_DB} (off) to {CEILING_DB}")));
    }
    let found = find_mix(registry, mix)?;
    let at = find_strip(&found, channel, registry)?;
    let source = found.strips[at].source;
    registry
        .edit(found.id, |m| {
            if let Some(strip) = m.strip_mut(source) {
                if let Some(db) = level_db {
                    strip.level_db = db;
                }
                if let Some(mute) = muted {
                    strip.mute = mute;
                }
                if let Some(on) = in_mix {
                    strip.in_mix = on;
                }
            }
        })
        .map_err(|why| ApiError::new(ErrorCode::Failed, why))?;
    let now = registry
        .get(found.id)
        .map(|live| live.mix())
        .ok_or_else(|| ApiError::new(ErrorCode::Failed, "the mix was deleted meanwhile"))?;
    let strip = now
        .strips
        .iter()
        .position(|s| s.source == source)
        .ok_or_else(|| ApiError::new(ErrorCode::Failed, "the channel left the mix meanwhile"))?;
    let info = strip_info(strip + 1, &now.strips[strip], registry.channel_name(source));
    Ok(json!({ "ok": true, "mix": now.id, "strip": info }))
}

/// Changes the mix `id` and answers with the whole of it, as `mixes.list` tells it.
fn mix_change(registry: &Registry, id: u16, change: impl FnOnce(&mut Mix)) -> Result<Json, ApiError> {
    registry.edit(id, change).map_err(|why| ApiError::new(ErrorCode::Failed, why))?;
    let now = registry
        .get(id)
        .map(|live| live.mix())
        .ok_or_else(|| ApiError::new(ErrorCode::Failed, "the mix was deleted meanwhile"))?;
    Ok(json!({ "ok": true, "mix": mix_info(&now, registry) }))
}

fn create(
    registry: &Registry,
    sources: &[Source],
    start: Option<&str>,
    name: Option<&str>,
    offered: bool,
) -> Result<Json, ApiError> {
    let start = match start.map(str::trim) {
        None => Start::Empty,
        Some(word) => Start::from_slug(word).ok_or_else(|| {
            let known = Start::ALL.map(Start::slug).join(", ");
            invalid(format!("no virtual channel starts from \"{word}\"; it is one of {known}"))
        })?,
    };
    let id = starts::create(registry, sources, start, name.unwrap_or_default(), None)
        .map_err(|why| ApiError::new(ErrorCode::Failed, why))?;
    mix_change(registry, id, |m| m.offer = offered)
}

fn choose_channels(registry: &Registry, mix: &Pick, channels: &[ChannelRef]) -> Result<Json, ApiError> {
    let found = find_mix(registry, mix)?;
    let chosen: Vec<usize> =
        channels.iter().map(|c| find_strip(&found, c, registry)).collect::<Result<_, _>>()?;
    mix_change(registry, found.id, |m| {
        for (at, strip) in m.strips.iter_mut().enumerate() {
            strip.in_mix = chosen.contains(&at);
        }
    })
}

fn effect_change(
    registry: &Registry,
    mix: &Pick,
    effect: &str,
    on: Option<bool>,
    settings: &BTreeMap<String, f32>,
    place: Option<u32>,
) -> Result<Json, ApiError> {
    if on.is_none() && settings.is_empty() && place.is_none() {
        return Err(invalid("give on, settings or place"));
    }
    let word = effect.trim().to_lowercase().replace('_', "-");
    let kind = EffectKind::from_slug(&word).ok_or_else(|| {
        let known = EffectKind::ALL.map(EffectKind::slug).join(", ");
        invalid(format!("no effect is called \"{effect}\"; the effects are {known}"))
    })?;
    for (key, value) in settings {
        let Some(param) = kind.params().iter().find(|p| p.key == key) else {
            let known: Vec<&str> = kind.params().iter().map(|p| p.key).collect();
            return Err(invalid(format!("{word} has no setting \"{key}\"; it has {}", known.join(", "))));
        };
        if !(param.min..=param.max).contains(value) {
            return Err(invalid(format!("{key} goes from {} to {}", param.min, param.max)));
        }
    }
    let place = match place {
        Some(n) if !(1..=KINDS as u32).contains(&n) => {
            return Err(invalid(format!("place goes from 1 to {KINDS}")));
        }
        other => other.map(|n| n as usize - 1),
    };
    let found = find_mix(registry, mix)?;
    mix_change(registry, found.id, |m| {
        let changed = m.chain.effect_mut(kind);
        if let Some(on) = on {
            changed.on = on;
        }
        for (key, value) in settings {
            changed.set(key, *value);
        }
        if let Some(place) = place {
            m.chain.move_to(kind, place);
        }
    })
}

/// Remembers the last value of something and says whether a new one differs.
struct Last<T>(Mutex<Option<T>>);

impl<T: Clone + PartialEq> Last<T> {
    fn new() -> Last<T> {
        Last(Mutex::new(None))
    }

    fn changed(&self, value: &T) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref() == Some(value) {
            return false;
        }
        *last = Some(value.clone());
        true
    }

    fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// Sends the events of the topics `obs`, `streaming`, `lan` and `mixes` when what they tell changes.
/// OBS speaks for itself; the others are looked at while somebody listens to their topic.
pub struct Watch {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    obs: u64,
}

impl Watch {
    pub fn start(feed: Arc<Feed>) -> Watch {
        let last_obs = Last::new();
        let obs_feed = feed.clone();
        let obs = obs::live().watch(Arc::new(move |state| {
            let info = obs_info(state);
            if last_obs.changed(&info) && obs_feed.wanted(Topic::Obs) {
                obs_feed.emit_application(Event::Obs(info));
            }
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            let (mixes, streaming, lan) = (Last::new(), Last::new(), Last::new());
            while !flag.load(Ordering::Relaxed) {
                if feed.wanted(Topic::Mixes) {
                    let info = mixes_info(softmix::shared());
                    if mixes.changed(&info) {
                        feed.emit_application(Event::Mixes(info));
                    }
                } else {
                    mixes.forget();
                }
                if feed.wanted(Topic::Streaming) {
                    let seen = on_interface(WATCH_WAIT, || settings::streaming_report(false));
                    if let Ok(info) = seen
                        && streaming.changed(&info)
                    {
                        feed.emit_application(Event::Streaming(info));
                    }
                } else {
                    streaming.forget();
                }
                if feed.wanted(Topic::Lan) {
                    let seen = on_interface(WATCH_WAIT, || settings::lan_report(Access::Network));
                    if let Ok(Some(info)) = seen
                        && lan.changed(&info)
                    {
                        feed.emit_application(Event::Lan(info));
                    }
                } else {
                    lan.forget();
                }
                std::thread::sleep(WATCH_EVERY);
            }
        });
        Watch { stop, thread: Some(thread), obs }
    }

    pub fn stop(mut self) {
        obs::live().unwatch(self.obs);
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [Source; 3] = [Source::MainMix, Source::Fader(1), Source::Fader(2)];

    fn registry() -> (Registry, u16) {
        let registry = Registry::new();
        let id = registry.create("Radio mix", &SOURCES).expect("made");
        (registry, id)
    }

    fn code<T>(result: Result<T, ApiError>) -> Option<ErrorCode> {
        result.err().map(|e| e.code)
    }

    #[test]
    fn only_the_commands_of_the_broadcast_side_are_answered_here() {
        assert!(is_broadcast_command(&Command::ObsState));
        assert!(is_broadcast_command(&Command::LanShare { on: true }));
        assert!(is_broadcast_command(&Command::Mixes));
        assert!(!is_broadcast_command(&Command::Version));
        assert!(!is_broadcast_command(&Command::Sounds));
        assert!(answer(&Command::State, Access::Local).is_none());
    }

    #[test]
    fn obs_is_told_as_the_person_sees_it() {
        let state = obs::State {
            link: obs::Link::Connected,
            scenes: vec!["Intro".into(), "Interview".into()],
            program: Some("Intro".into()),
            preview: Some("Interview".into()),
            studio: true,
            ..obs::State::default()
        };
        let info = obs_info(&state);
        assert_eq!((info.state.as_str(), info.connected, info.studio), ("connected", true, true));
        assert_eq!(info.program.as_deref(), Some("Intro"));
        assert_eq!(info.preview.as_deref(), Some("Interview"));
        let off = obs_info(&obs::State::default());
        assert_eq!((off.state.as_str(), off.connected), ("off", false));
        let down = obs_info(&obs::State { link: obs::Link::Down(obs::Failure::PasswordNeeded), ..state });
        assert_eq!((down.state.as_str(), down.connected), ("down", false));
        assert!(!down.detail.is_empty());
        assert!(!to_json(&off).as_object().expect("object").contains_key("detail"));
    }

    #[test]
    fn a_scene_obs_does_not_have_is_refused_before_asking() {
        let state = obs::State { scenes: vec!["Intro".into()], ..obs::State::default() };
        assert_eq!(code(check_scene(&state, "Intro")), None);
        assert_eq!(code(check_scene(&state, "Outro")), Some(ErrorCode::InvalidParams));
        assert_eq!(code(check_scene(&state, "  ")), Some(ErrorCode::InvalidParams));
        assert_eq!(
            code(check_scene(&obs::State::default(), "Anything")),
            None,
            "scenes unknown: OBS decides"
        );
    }

    #[test]
    fn the_failures_of_obs_have_codes() {
        use obs::Failure as F;
        assert_eq!(obs_error(F::WrongPassword).code, ErrorCode::NotConnected);
        assert_eq!(obs_error(F::SceneMissing("A".into())).code, ErrorCode::InvalidParams);
        assert_eq!(obs_error(F::StudioOff).code, ErrorCode::WrongState);
        assert_eq!(obs_error(F::Refused("no".into())).code, ErrorCode::Failed);
    }

    fn said_state(address: &str, running: bool, count: u64) -> lan::State {
        lan::State { running, address: address.into(), count, ..lan::State::default() }
    }

    #[test]
    fn the_private_link_stays_on_the_local_socket() {
        let key_link = "http://192.168.1.20:9174/listen?key=abcdef";
        let said = |id: &str| match id {
            "http" => said_state(key_link, true, 2),
            "rtsp" => said_state("rtsp://192.168.1.20:8554/mix", true, 1),
            "rtp" => said_state("239.255.74.1:5004", true, 4000),
            _ => lan::State::default(),
        };
        let private = LanPrefs { http_on: true, http_private: true, rtsp_on: true, ..LanPrefs::default() };
        let local = lan_info(&private, &said, Access::Local);
        let network = lan_info(&private, &said, Access::Network);
        let http = |info: &LanInfo| info.outputs.iter().find(|o| o.name == "http").cloned().expect("http");
        assert_eq!(http(&local).address.as_deref(), Some(key_link));
        assert_eq!(http(&network).address, None);
        assert!(http(&network).private && http(&network).running);
        assert!(!serde_json::to_string(&network).expect("json").contains("abcdef"));
        let rtsp = network.outputs.iter().find(|o| o.name == "rtsp").expect("rtsp");
        assert_eq!(rtsp.address.as_deref(), Some("rtsp://192.168.1.20:8554/mix"));
        assert_eq!((rtsp.listeners, rtsp.packets), (Some(1), None));
        let rtp = network.outputs.iter().find(|o| o.name == "rtp").expect("rtp");
        assert_eq!((rtp.listeners, rtp.packets, rtp.on), (None, Some(4000), false));
        assert!(local.sharing && network.sharing);
        let open = LanPrefs { http_on: true, ..LanPrefs::default() };
        let plain = lan_info(&open, &said, Access::Network);
        assert_eq!(
            http(&plain).address.as_deref(),
            Some(key_link),
            "no key is private when it is not asked for"
        );
    }

    #[test]
    fn every_output_is_listed_once_with_its_switch() {
        let all = lan_info(&LanPrefs::default(), &|_| lan::State::default(), Access::Network);
        let names: Vec<&str> = all.outputs.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["http", "rtp", "rtsp", "ndi", "vban-send", "vban-receive"]);
        assert!(all.outputs.iter().all(|o| !o.on && !o.running) && !all.sharing);
        assert_eq!(lan_switch_key("HTTP"), Some("http.on"));
        assert_eq!(lan_switch_key(" vban_receive "), Some("vban.recv.on"));
        assert_eq!(lan_switch_key("bluetooth"), None);
        for (name, _, key) in LAN_OUTPUTS {
            let mut prefs = LanPrefs::default();
            let mut secrets = lan::access::Secrets::default();
            lan::rows::change(&mut prefs, &mut secrets, key, lan::rows::Change::Switch(true)).expect(key);
            assert!(lan_is_on(&prefs, name), "{name}");
        }
    }

    #[test]
    fn the_network_cannot_turn_on_what_plays_into_the_console() {
        assert_eq!(
            code(check_lan_switch("vban-receive", true, Access::Network)),
            Some(ErrorCode::NotAllowed)
        );
        assert_eq!(code(check_lan_switch("vban-receive", false, Access::Network)), None);
        assert_eq!(code(check_lan_switch("vban-receive", true, Access::Local)), None);
        assert_eq!(code(check_lan_switch("rtsp", true, Access::Network)), None);
        assert_eq!(code(check_lan_switch("airplay", true, Access::Local)), Some(ErrorCode::InvalidParams));
    }

    #[test]
    fn the_mixes_are_listed_with_their_channels() {
        let (registry, id) = registry();
        let info = mixes_info(&registry);
        assert_eq!(info.mixes.len(), 1);
        let mix = &info.mixes[0];
        assert_eq!((mix.id, mix.name.as_str(), mix.channels.len()), (u32::from(id), "Radio mix", 3));
        let sources: Vec<&str> = mix.channels.iter().map(|c| c.source.as_str()).collect();
        assert_eq!(sources, ["main", "fader-1", "fader-2"]);
        assert!(!mix.channels[0].in_mix && mix.channels[1].in_mix);
        assert_eq!(mix.channels[2].channel, 3);
        let json = to_json(&info);
        assert_eq!(json["mixes"][0]["channels"][1]["in"], json!(true));
    }

    #[test]
    fn a_virtual_channel_is_made_from_a_start_and_told_whole() {
        let registry = Registry::new();
        let made = create(&registry, &SOURCES, Some("everything"), Some("Tape"), true).expect("made");
        assert_eq!(made["mix"]["name"], json!("Tape"));
        assert_eq!(made["mix"]["offer"], json!(true));
        assert_eq!(made["mix"]["channels"][1]["in"], json!(true));
        assert_eq!(made["mix"]["effects"].as_array().map(Vec::len), Some(KINDS));
        let empty = create(&registry, &SOURCES, None, None, false).expect("made");
        assert_eq!(empty["mix"]["channels"][1]["in"], json!(false));
        assert_eq!(
            code(create(&registry, &SOURCES, Some("band"), None, false)),
            Some(ErrorCode::InvalidParams)
        );
        assert_eq!(registry.list().len(), 2);
    }

    #[test]
    fn the_channels_of_a_mix_are_chosen_all_at_once() {
        let (registry, id) = registry();
        let pick = Pick::Number(u32::from(id));
        let told = choose_channels(&registry, &pick, &[ChannelRef::from("fader-2")]).expect("chosen");
        assert_eq!(told["mix"]["channels"][2]["in"], json!(true));
        assert_eq!(registry.get(id).expect("live").mix().heard(), [Source::Fader(2)]);
        let wrong = [ChannelRef::from("fader-1"), ChannelRef::from("fader-9")];
        assert_eq!(code(choose_channels(&registry, &pick, &wrong)), Some(ErrorCode::UnknownChannel));
        assert_eq!(
            registry.get(id).expect("live").mix().heard(),
            [Source::Fader(2)],
            "nothing changes when one is unknown"
        );
        choose_channels(&registry, &pick, &[]).expect("emptied");
        assert!(registry.get(id).expect("live").mix().heard().is_empty());
    }

    #[test]
    fn an_effect_is_switched_set_and_moved_and_a_wrong_value_changes_nothing() {
        let (registry, id) = registry();
        let pick = Pick::Number(u32::from(id));
        let set = |key: &str, value: f32| BTreeMap::from([(key.to_string(), value)]);
        let told =
            effect_change(&registry, &pick, "Noise_Reduction", Some(true), &set("strength", 80.0), Some(1))
                .expect("changed");
        assert_eq!(told["mix"]["effects"][0]["effect"], json!("noise-reduction"));
        assert_eq!(told["mix"]["effects"][0]["settings"]["strength"], json!(80.0));
        assert_eq!(told["mix"]["delay_ms"], json!(20));
        let before = registry.get(id).expect("live").mix();
        let none = BTreeMap::new();
        for wrong in [
            effect_change(&registry, &pick, "reverb", Some(true), &none, None),
            effect_change(&registry, &pick, "gate", None, &none, None),
            effect_change(&registry, &pick, "gate", Some(true), &set("strength", 1.0), None),
            effect_change(&registry, &pick, "gate", Some(true), &set("threshold", 5.0), None),
            effect_change(&registry, &pick, "gate", Some(true), &set("threshold", f32::NAN), None),
            effect_change(&registry, &pick, "gate", Some(true), &none, Some(0)),
        ] {
            assert_eq!(code(wrong), Some(ErrorCode::InvalidParams));
        }
        assert_eq!(registry.get(id).expect("live").mix(), before);
    }

    #[test]
    fn a_mix_is_found_by_number_or_name() {
        let (registry, id) = registry();
        let number = Pick::Number(u32::from(id));
        assert_eq!(find_mix(&registry, &number).expect("by number").id, id);
        assert_eq!(find_mix(&registry, &Pick::from("radio MIX")).expect("by name").id, id);
        assert_eq!(find_mix(&registry, &Pick::from(&*id.to_string())).expect("by digits").id, id);
        assert_eq!(code(find_mix(&registry, &Pick::Number(99))), Some(ErrorCode::InvalidParams));
        assert_eq!(code(find_mix(&registry, &Pick::from("nothing"))), Some(ErrorCode::InvalidParams));
        registry.create("Radio mix", &SOURCES).expect("twin");
        assert_eq!(code(find_mix(&registry, &Pick::from("radio mix"))), Some(ErrorCode::InvalidParams));
    }

    #[test]
    fn a_channel_of_a_mix_is_found_by_position_source_or_name() {
        let (registry, id) = registry();
        let mix = find_mix(&registry, &Pick::Number(u32::from(id))).expect("mix");
        assert_eq!(find_strip(&mix, &ChannelRef::Number(2), &registry), Ok(1));
        assert_eq!(find_strip(&mix, &ChannelRef::from("Fader-2"), &registry), Ok(2));
        assert_eq!(find_strip(&mix, &ChannelRef::from("3"), &registry), Ok(2));
        assert_eq!(
            code(find_strip(&mix, &ChannelRef::Number(4), &registry)),
            Some(ErrorCode::UnknownChannel)
        );
        assert_eq!(
            code(find_strip(&mix, &ChannelRef::Number(0), &registry)),
            Some(ErrorCode::UnknownChannel)
        );
        assert_eq!(
            code(find_strip(&mix, &ChannelRef::from("chat"), &registry)),
            Some(ErrorCode::UnknownChannel)
        );
    }

    #[test]
    fn a_strip_is_changed_and_read_back() {
        let (registry, id) = registry();
        let answer = strip_change(
            &registry,
            &Pick::Number(u32::from(id)),
            &ChannelRef::Number(2),
            Some(-6.0),
            Some(true),
            None,
        )
        .expect("changed");
        assert_eq!(answer["ok"], json!(true));
        assert_eq!(answer["strip"]["source"], json!("fader-1"));
        assert_eq!(answer["strip"]["muted"], json!(true));
        assert_eq!(answer["strip"]["level_db"], json!(-6.0));
        let strip = registry.get(id).expect("live").mix().strips[1].clone();
        assert!(strip.mute && strip.in_mix && (strip.level_db + 6.0).abs() < 1e-6);
        let out = strip_change(
            &registry,
            &Pick::from("Radio mix"),
            &ChannelRef::from("fader-1"),
            None,
            None,
            Some(false),
        )
        .expect("left out");
        assert_eq!(out["strip"]["in"], json!(false));
        assert!(!registry.get(id).expect("live").mix().strips[1].in_mix);
    }

    #[test]
    fn a_strip_change_that_means_nothing_or_is_out_of_range_is_refused() {
        let (registry, id) = registry();
        let mix = Pick::Number(u32::from(id));
        let at = ChannelRef::Number(2);
        assert_eq!(
            code(strip_change(&registry, &mix, &at, None, None, None)),
            Some(ErrorCode::InvalidParams)
        );
        for level in [11.0, -91.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                code(strip_change(&registry, &mix, &at, Some(level), None, None)),
                Some(ErrorCode::InvalidParams),
                "{level}"
            );
        }
        assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, 0.0, "nothing was written");
        assert_eq!(code(strip_change(&registry, &mix, &at, Some(FLOOR_DB), None, None)), None);
        assert_eq!(code(strip_change(&registry, &mix, &at, Some(CEILING_DB), None, None)), None);
        assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, CEILING_DB);
    }

    #[test]
    fn a_value_is_reported_once() {
        let last = Last::new();
        assert!(last.changed(&1));
        assert!(!last.changed(&1));
        assert!(last.changed(&2));
        last.forget();
        assert!(last.changed(&2));
    }
}
