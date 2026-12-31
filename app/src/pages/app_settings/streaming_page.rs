//! The Streaming section of the settings: where to send the main mix, the draft of a server that
//! the address field fills in, the test of the connection, the AzuraCast stations, and the key
//! that puts the stream on air.
//!
//! What runs lives in the process, not in a window ([`Engine`], on the interface thread): every
//! window shows the same stream. The work itself (the connections, ffmpeg, the lookups on the
//! network) is on threads of [`crate::streaming`]; the interface thread only reads their state.

use std::cell::RefCell;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_i18n::{tr, trn};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::api::types::{DestinationInfo, Pick, StreamingInfo};
use crate::api::{ApiError, ErrorCode};
use crate::capture::Demo;
use crate::pages::recordings::set_rows;
use crate::platform::now_playing::{self, Player, Watch};
use crate::streaming::address::{self, Address};
use crate::streaming::azuracast::{self, Origin, Station, Trouble};
use crate::streaming::engine::{self, Input, Phase, Problem, Streamer};
use crate::streaming::session::{self, Link};
use crate::streaming::store::{self, Setup};
use crate::streaming::{Codec, Destination, Failure, Kind, Method, Secret, output};
use crate::window::At;
use crate::{AppWindow, Soundboard, StreamRow, StreamingPage, paths};

const LOOK: Duration = Duration::from_millis(500);
/// The title is the one typed in the page.
const TYPED: &str = "=typed";
/// How long the players are still looked at once nothing needs them.
const LINGER: Duration = Duration::from_secs(5);

/// What the fields of the page hold, apart from the passwords that are only ever typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub id: String,
    /// 0 AzuraCast, 1 Icecast, 2 SHOUTcast.
    pub place: i32,
    pub host: String,
    pub port: String,
    pub mount: String,
    pub username: String,
    pub stream_id: String,
    pub password: String,
    pub admin_password: String,
    pub name: String,
    pub stream_name: String,
    pub description: String,
    pub genre: String,
    pub url: String,
    pub public: bool,
    /// 0 not known, 1 version 1, 2 version 2.
    pub version: i32,
    pub codec: i32,
    pub bitrate: i32,
    pub method: i32,
}

/// What the address field made of what was pasted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Applied {
    Filled,
    AzuraCast(String),
    Invalid,
}

impl Draft {
    pub fn from_destination(d: &Destination) -> Draft {
        let codec = Codec::ALL.iter().position(|c| *c == d.codec).unwrap_or(1);
        Draft {
            id: d.id.clone(),
            place: match (&d.azuracast, d.kind) {
                (Some(_), _) => 0,
                (None, Kind::Icecast) => 1,
                (None, _) => 2,
            },
            host: d.host.clone(),
            port: d.port.to_string(),
            mount: d.mount.clone(),
            username: d.username.clone(),
            stream_id: d.stream_id.to_string(),
            password: String::new(),
            admin_password: String::new(),
            name: d.name.clone(),
            stream_name: d.stream_name.clone(),
            description: d.description.clone(),
            genre: d.genre.clone(),
            url: d.url.clone(),
            public: d.public,
            version: match d.kind {
                Kind::Icecast => 0,
                Kind::Shoutcast1 => 1,
                Kind::Shoutcast2 => 2,
            },
            codec: i32::try_from(codec).unwrap_or(1),
            bitrate: d
                .codec
                .bitrates()
                .iter()
                .position(|b| *b == d.bitrate)
                .map_or(0, |i| i32::try_from(i).unwrap_or(0)),
            method: match d.method {
                Method::Auto => 0,
                Method::Put => 1,
                Method::Source => 2,
            },
        }
    }

    pub fn fresh() -> Draft {
        Draft::from_destination(&Destination::default())
    }

    pub fn kind(&self) -> Kind {
        match (self.place, self.version) {
            (2, 2) => Kind::Shoutcast2,
            (2, _) => Kind::Shoutcast1,
            _ => Kind::Icecast,
        }
    }

    pub fn codec(&self) -> Codec {
        let chosen =
            usize::try_from(self.codec).ok().and_then(|i| Codec::ALL.get(i)).copied().unwrap_or(Codec::Mp3);
        if output(self.kind()).supports(chosen) { chosen } else { Codec::Mp3 }
    }

    pub fn destination(&self) -> Destination {
        let kind = self.kind();
        let codec = self.codec();
        let bitrate = usize::try_from(self.bitrate)
            .ok()
            .and_then(|i| codec.bitrates().get(i))
            .copied()
            .unwrap_or(codec.default_bitrate());
        let port = match self.port.trim() {
            "" => kind.default_port(),
            text => text.parse::<u16>().unwrap_or(0),
        };
        Destination {
            id: self.id.clone(),
            name: self.name.trim().to_string(),
            kind,
            host: self.host.trim().to_string(),
            port,
            mount: self.mount.trim().to_string(),
            username: if self.username.trim().is_empty() {
                "source".into()
            } else {
                self.username.trim().to_string()
            },
            stream_id: self.stream_id.trim().parse().unwrap_or(1),
            codec,
            bitrate,
            method: match self.method {
                1 => Method::Put,
                2 => Method::Source,
                _ => Method::Auto,
            },
            public: self.public,
            stream_name: self.stream_name.trim().to_string(),
            description: self.description.trim().to_string(),
            genre: self.genre.trim().to_string(),
            url: self.url.trim().to_string(),
            azuracast: None,
        }
    }

    /// `made`, the server of an AzuraCast station, with the format and the bit rate of the fields: the
    /// station knows the rest by itself.
    fn over(&self, made: Destination) -> Destination {
        let mine = self.destination();
        let takes = output(made.kind).supports(mine.codec);
        Destination {
            id: mine.id,
            codec: if takes { mine.codec } else { made.codec },
            bitrate: if takes { mine.bitrate } else { made.bitrate },
            ..made
        }
    }

    /// Fills the fields from an address the person pasted.
    pub fn apply_address(&mut self, text: &str) -> Applied {
        match address::parse(text) {
            None => Applied::Invalid,
            Some(Address::AzuraCast(url)) => Applied::AzuraCast(url),
            Some(Address::Server(found)) => {
                match found.kind {
                    Some(kind) => {
                        self.place = if kind == Kind::Icecast { 1 } else { 2 };
                        self.version = if kind == Kind::Shoutcast2 { 2 } else { 0 };
                    }
                    None if self.place == 0 => self.place = 1,
                    None => {}
                }
                self.host = found.host;
                self.port = found.port.map_or_else(String::new, |p| p.to_string());
                if let Some(mount) = found.mount {
                    self.mount = mount;
                }
                if let Some(user) = found.username {
                    self.username = user;
                }
                if let Some(password) = found.password {
                    self.password = password;
                }
                if self.place == 2 && self.codec == 0 {
                    self.codec = 1;
                    self.bitrate = 2;
                }
                Applied::Filled
            }
        }
    }
}

struct Tested {
    kind: Option<Kind>,
    result: Result<(), Failure>,
}

#[derive(Default)]
struct Engine {
    setup: Setup,
    loaded: bool,
    streamer: Option<Streamer>,
    editing: Option<usize>,
    stations: Vec<Station>,
    azura: Option<Receiver<Result<Vec<Station>, Trouble>>>,
    test: Option<Receiver<Tested>>,
    recording_before: bool,
    started_by_recording: bool,
    message: String,
    /// The title typed in the page, until it is changed or the application quits.
    typed: String,
    watch: Option<Watch>,
    watch_until: Option<Instant>,
}

/// The clock of a window.
#[derive(Default)]
struct Tick {
    timer: Timer,
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::default());
}

fn with<R>(f: impl FnOnce(&mut Engine) -> R) -> R {
    ENGINE.with(|e| f(&mut e.borrow_mut()))
}

fn input(mix: u16) -> Input {
    match (paths::is_demo(), mix) {
        (true, _) => Input::Custom(Box::new(Demo::new(2, 48_000))),
        (false, 0) => Input::Console,
        (false, id) => Input::Mix(id),
    }
}

/// The choices of what is streamed, with the number of the mix of each (0 for the console's own).
/// The main mix, then the mixes of this computer. `wanted`, the one chosen, stays in the list when it is
/// gone, and says so.
fn source_choices(wanted: u16) -> Vec<(u16, String)> {
    let mut all = vec![(0, tr!("Main mix of the console"))];
    all.extend(
        crate::softmix::shared()
            .list()
            .into_iter()
            .map(|(id, name)| (id, tr!("{name} (mix on this computer)", name = name))),
    );
    if !all.iter().any(|(id, _)| *id == wanted) {
        all.push((wanted, tr!("This mix does not exist any more")));
    }
    all
}

/// The radio servers and the mix each one gets (all of them the same one), for the Broadcast page.
pub fn radio_uses() -> Vec<crate::softmix::chips::OutputUse> {
    ENGINE
        .with(|e| {
            let e = e.try_borrow().ok()?;
            let on = e.streamer.is_some();
            Some(
                e.setup
                    .destinations
                    .iter()
                    .map(|d| crate::softmix::chips::OutputUse {
                        label: if d.name.is_empty() {
                            d.kind.label()
                        } else {
                            tr!("{kind}: {name}", kind = d.kind.label(), name = d.name)
                        },
                        mix: e.setup.source_mix,
                        on,
                    })
                    .collect(),
            )
        })
        .unwrap_or_default()
}

/// The level of the mix on air, from 0 to 1000; -1 when it is the console's own main mix.
pub fn radio_meter() -> i32 {
    match ENGINE.with(|e| e.try_borrow().map_or(0, |e| e.setup.source_mix)) {
        0 => -1,
        id => crate::softmix::shared()
            .get(id)
            .map_or(-1, |live| crate::softmix::rows::meter_value(live.meters.out())),
    }
}

/// Moves the meter of the mix on air in a window.
pub fn show_meter(ui: &openstentor_ui::AppWindow) {
    ui.global::<StreamingPage>().set_mix_meter(radio_meter());
}

fn show_sources(ui: &AppWindow) {
    let wanted = with(|e| e.setup.source_mix);
    let all = source_choices(wanted);
    let p = ui.global::<StreamingPage>();
    let names: Vec<SharedString> = all.iter().map(|(_, name)| name.as_str().into()).collect();
    set_rows(p.get_source_names(), names, |m| p.set_source_names(m));
    p.set_source_index(all.iter().position(|(id, _)| *id == wanted).unwrap_or(0) as i32);
}

impl Engine {
    fn load(&mut self) {
        if !self.loaded {
            self.setup = store::load();
            self.editing = (!self.setup.destinations.is_empty()).then_some(0);
            self.loaded = true;
        }
    }

    fn start(&mut self) {
        self.start_only(None);
    }

    /// Starts the stream to every destination, or to the one called `only` by its identity.
    fn start_only(&mut self, only: Option<&str>) {
        if self.streamer.is_some() {
            return;
        }
        let all: Vec<(Destination, Secret)> = self
            .setup
            .destinations
            .iter()
            .filter(|d| only.is_none_or(|id| d.id == id))
            .map(|d| (d.clone(), store::secret(&d.id)))
            .collect();
        if all.is_empty() {
            self.message = tr!("Add a server first: fill in the address and the password.");
            return;
        }
        self.message.clear();
        if engine::mix_is_gone(self.setup.source_mix) && !paths::is_demo() {
            self.message = Problem::NoMix.words();
            return;
        }
        let streamer = Streamer::start(all, input(self.setup.source_mix));
        streamer.set_title(&self.setup.show_name);
        self.streamer = Some(streamer);
    }

    fn stop(&mut self) {
        if let Some(s) = &self.streamer {
            s.request_stop();
        }
        self.started_by_recording = false;
    }

    fn retire(&mut self) {
        if let Some(streamer) = self.streamer.take_if(|s| s.finished())
            && let Phase::Ended(Some(problem)) = streamer.phase()
        {
            self.message = problem.words();
        }
    }
}

/// Stops the stream and waits for it. For the exit of the application.
pub fn shutdown() {
    let streamer = ENGINE.with(|e| e.try_borrow_mut().ok().and_then(|mut e| e.streamer.take()));
    if let Some(mut streamer) = streamer {
        streamer.stop_and_wait();
    }
}

fn kind_code(kind: Kind) -> &'static str {
    match kind {
        Kind::Icecast => "icecast",
        Kind::Shoutcast1 => "shoutcast1",
        Kind::Shoutcast2 => "shoutcast2",
    }
}

/// The name a destination goes by for a caller on the network: the name the person gave, else
/// "Destination N". Never the address of the server.
fn network_name(destination: &Destination, index: usize) -> String {
    let name = destination.name.trim();
    if name.is_empty() { tr!("Destination {n}", n = index + 1) } else { name.to_string() }
}

/// The destination that `pick` names: its position from 1, its name, its identity and, on the local
/// socket only, its address.
fn destination_named(setup: &Setup, pick: &Pick, local: bool) -> Result<String, ApiError> {
    let count = setup.destinations.len();
    let by_number = |n: u32| match usize::try_from(n).ok().and_then(|n| n.checked_sub(1)) {
        Some(i) if i < count => Ok(setup.destinations[i].id.clone()),
        _ => Err(ApiError::new(
            ErrorCode::InvalidParams,
            format!("destination {n} does not exist; destinations are numbered 1 to {count}"),
        )),
    };
    let name = match pick {
        Pick::Number(n) => return by_number(*n),
        Pick::Name(name) => name.trim(),
    };
    if let Ok(n) = name.parse::<u32>() {
        return by_number(n);
    }
    let wanted = name.to_lowercase();
    let found: Vec<&Destination> = setup
        .destinations
        .iter()
        .enumerate()
        .filter(|(i, d)| {
            let shown = if local { d.label() } else { network_name(d, *i) };
            [shown, d.name.clone(), d.id.clone()].iter().any(|n| !n.is_empty() && n.to_lowercase() == wanted)
        })
        .map(|(_, d)| d)
        .collect();
    match found.as_slice() {
        [one] => Ok(one.id.clone()),
        [] => Err(ApiError::new(
            ErrorCode::InvalidParams,
            format!("no destination is called \"{name}\"; use its number from streaming.state or its name"),
        )),
        _ => Err(ApiError::new(
            ErrorCode::InvalidParams,
            format!("\"{name}\" names several destinations; use the number"),
        )),
    }
}

/// Radio streaming as the automation interface tells it. Runs on the interface thread. The address
/// of a server is given on the local socket only.
pub fn api_report(local: bool) -> StreamingInfo {
    with(|e| {
        e.load();
        e.retire();
        let view = e.streamer.as_ref().map(Streamer::view);
        let now = std::time::Instant::now();
        let destinations: Vec<DestinationInfo> = e
            .setup
            .destinations
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let live = view.as_ref().and_then(|v| v.destinations.iter().find(|x| x.id == d.id));
                let (code, state, is_live, trouble) = match live {
                    Some(l) => (l.code, l.words.clone(), l.live, l.trouble),
                    None => {
                        let missing = d.missing(&store::secret(&d.id));
                        let words =
                            missing.map_or_else(|| session::words(Link::Idle, now, d.bitrate), |m| m.words());
                        (if missing.is_some() { "incomplete" } else { "off" }, words, false, false)
                    }
                };
                let server = format!(
                    "{}:{}{}",
                    d.host.trim(),
                    d.port,
                    if d.kind == Kind::Icecast { d.mount.as_str() } else { "" }
                );
                DestinationInfo {
                    index: u32::try_from(i + 1).unwrap_or(u32::MAX),
                    name: if local { d.label() } else { network_name(d, i) },
                    kind: kind_code(d.kind).into(),
                    code: code.into(),
                    state,
                    live: is_live,
                    trouble,
                    server: local.then_some(server),
                }
            })
            .collect();
        let (code, state) = match (&e.streamer, &view) {
            (Some(s), Some(v)) => (
                match s.phase() {
                    Phase::Starting => "starting",
                    Phase::On => "on",
                    Phase::Ended(_) => "ended",
                },
                v.words.clone(),
            ),
            _ => ("off", tr!("Not on air")),
        };
        StreamingInfo {
            code: code.into(),
            state,
            running: view.as_ref().is_some_and(|v| v.running),
            on_air: destinations.iter().any(|d| d.live),
            destinations,
        }
    })
}

fn wrong_state(why: &str) -> ApiError {
    ApiError::new(ErrorCode::WrongState, why)
}

/// Starts radio streaming for the automation interface: every destination, or one.
pub fn api_start(destination: Option<&Pick>, local: bool) -> Result<(), ApiError> {
    with(|e| {
        e.load();
        e.retire();
        let only = destination.map(|pick| destination_named(&e.setup, pick, local)).transpose()?;
        if e.streamer.is_some() {
            return Err(wrong_state("the stream is already running; stop it first"));
        }
        if e.setup.destinations.is_empty() {
            return Err(wrong_state("no destination is set up: add a server in Broadcast, Radio"));
        }
        e.start_only(only.as_deref());
        if e.streamer.is_none() {
            let why = if e.message.is_empty() {
                "the stream could not start".to_string()
            } else {
                e.message.clone()
            };
            return Err(ApiError::new(ErrorCode::Failed, why));
        }
        Ok(())
    })
}

/// Stops radio streaming for the automation interface: all of it, or one destination.
pub fn api_stop(destination: Option<&Pick>, local: bool) -> Result<(), ApiError> {
    with(|e| {
        e.load();
        e.retire();
        let only = destination.map(|pick| destination_named(&e.setup, pick, local)).transpose()?;
        if e.streamer.is_none() {
            return Err(wrong_state("no stream is running"));
        }
        match only {
            None => e.stop(),
            Some(id) => {
                if !e.streamer.as_ref().is_some_and(|s| s.stop_destination(&id)) {
                    return Err(wrong_state("this destination is not part of the stream that runs"));
                }
            }
        }
        Ok(())
    })
}

fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn read_draft(ui: &AppWindow) -> Draft {
    let p = ui.global::<StreamingPage>();
    Draft {
        id: with(|e| {
            e.editing.and_then(|i| e.setup.destinations.get(i)).map(|d| d.id.clone()).unwrap_or_default()
        }),
        place: p.get_where(),
        host: p.get_host().into(),
        port: p.get_port().into(),
        mount: p.get_mount().into(),
        username: p.get_username().into(),
        stream_id: p.get_stream_id().into(),
        password: p.get_password().into(),
        admin_password: p.get_admin_password().into(),
        name: p.get_name().into(),
        stream_name: p.get_stream_name().into(),
        description: p.get_description().into(),
        genre: p.get_genre().into(),
        url: p.get_url().into(),
        public: p.get_public(),
        version: p.get_version(),
        codec: p.get_codec(),
        bitrate: p.get_bitrate(),
        method: p.get_method(),
    }
}

fn write_draft(ui: &AppWindow, d: &Draft) {
    let p = ui.global::<StreamingPage>();
    p.set_where(d.place);
    p.set_host(d.host.as_str().into());
    p.set_port(d.port.as_str().into());
    p.set_mount(d.mount.as_str().into());
    p.set_username(d.username.as_str().into());
    p.set_stream_id(d.stream_id.as_str().into());
    p.set_password(d.password.as_str().into());
    p.set_admin_password(d.admin_password.as_str().into());
    p.set_name(d.name.as_str().into());
    p.set_stream_name(d.stream_name.as_str().into());
    p.set_description(d.description.as_str().into());
    p.set_genre(d.genre.as_str().into());
    p.set_url(d.url.as_str().into());
    p.set_public(d.public);
    p.set_version(d.version);
    p.set_codec(d.codec);
    p.set_bitrates(strings(d.destination().codec.bitrates().iter().map(|b| format!("{b} kbit/s"))));
    p.set_bitrate(d.bitrate);
    p.set_method(d.method);
}

/// Shows the destination at `index` in the fields, or an empty one.
fn load_into(ui: &AppWindow, index: Option<usize>) {
    let (draft, has_password, origin) = with(|e| {
        e.editing = index;
        match index.and_then(|i| e.setup.destinations.get(i)) {
            Some(d) => {
                (Draft::from_destination(d), !store::secret(&d.id).password.is_empty(), d.azuracast.clone())
            }
            None => (Draft::fresh(), false, None),
        }
    });
    write_draft(ui, &draft);
    let p = ui.global::<StreamingPage>();
    p.set_password_set(has_password);
    p.set_streamer_password("".into());
    p.set_test_result("".into());
    if let Some(origin) = origin {
        show_origin(ui, &origin);
    }
}

/// Shows the station a server was made from, as it was chosen, without asking AzuraCast again.
fn show_origin(ui: &AppWindow, origin: &Origin) {
    let p = ui.global::<StreamingPage>();
    p.set_azura_url(origin.panel.as_str().into());
    p.set_azura_result("".into());
    p.set_streamer(origin.user.as_str().into());
    p.set_stations(strings([origin.station.name.clone()]));
    with(|e| e.stations = vec![origin.station.clone()]);
    choose_station(ui, Some(0));
}

/// The station chosen.
fn chosen(ui: &AppWindow) -> Option<Station> {
    let index = usize::try_from(ui.global::<StreamingPage>().get_station()).ok()?;
    with(|e| e.stations.get(index).cloned())
}

/// Gives the stream the format that listeners of the station just chosen get first.
fn fill_from_station(ui: &AppWindow) {
    let Some(station) = chosen(ui) else { return };
    let base: String = ui.global::<StreamingPage>().get_azura_url().into();
    let Some((made, _)) = azuracast::destination(&base, &station, station.main_mount(), "", "") else {
        return;
    };
    let from = Draft::from_destination(&made);
    write_draft(ui, &Draft { codec: from.codec, bitrate: from.bitrate, ..read_draft(ui) });
}

/// The password of the DJ account kept for the server `id`. SHOUTcast keeps it after the name of the account.
fn kept_dj_password(id: &str) -> String {
    if id.is_empty() {
        return String::new();
    }
    let kept = store::secret(id).password;
    let kind = with(|e| e.setup.destinations.iter().find(|d| d.id == id).map(|d| d.kind));
    match kind {
        Some(Kind::Shoutcast1 | Kind::Shoutcast2) => {
            kept.split_once(':').map(|(_, password)| password.to_string()).unwrap_or(kept)
        }
        _ => kept,
    }
}

/// What the person typed, with the password kept when none was typed.
fn secret_for(draft: &Draft) -> Secret {
    let kept = if draft.id.is_empty() { Secret::default() } else { store::secret(&draft.id) };
    Secret {
        password: if draft.password.is_empty() { kept.password } else { draft.password.clone() },
        admin_password: if draft.admin_password.is_empty() {
            kept.admin_password
        } else {
            draft.admin_password.clone()
        },
    }
}

/// The destination the fields describe. In the AzuraCast place it is the one the chosen station gives.
fn build(ui: &AppWindow) -> Result<(Destination, Secret), String> {
    let p = ui.global::<StreamingPage>();
    let draft = read_draft(ui);
    if p.get_where() != 0 {
        return Ok((draft.destination(), secret_for(&draft)));
    }
    let Some(station) = chosen(ui) else {
        return Err(tr!("Find your stations and choose one first."));
    };
    let user: String = p.get_streamer().into();
    let typed: String = p.get_streamer_password().into();
    let password = if typed.is_empty() { kept_dj_password(&draft.id) } else { typed };
    if user.trim().is_empty() || password.is_empty() {
        return Err(tr!("Type the name and the password of the DJ account."));
    }
    let base: String = p.get_azura_url().into();
    let (made, secret) = azuracast::destination(&base, &station, station.main_mount(), &user, &password)
        .ok_or_else(|| tr!("This station relays another stream: nobody can connect to it as a DJ."))?;
    Ok((draft.over(made), secret))
}

/// Keeps the destination of the fields. The passwords typed are cleared from the fields.
fn commit(ui: &AppWindow) -> Result<(), String> {
    let (destination, secret) = build(ui)?;
    let result = with(|e| {
        let index = e.editing.filter(|i| *i < e.setup.destinations.len());
        let id = match index {
            Some(i) => {
                let mut d = destination.clone();
                d.id = e.setup.destinations[i].id.clone();
                e.setup.destinations[i] = d.clone();
                d.id
            }
            None => {
                let id = e.setup.put(destination.clone());
                e.editing = e.setup.destinations.iter().position(|d| d.id == id);
                id
            }
        };
        store::save_secret(&id, &secret).and_then(|()| store::save(&e.setup))
    });
    result.map_err(|e| tr!("The settings could not be saved: {error}", error = e))?;
    load_into(ui, with(|e| e.editing));
    Ok(())
}

fn tell(ui: &AppWindow, text: &str) {
    ui.global::<StreamingPage>().set_test_result(text.into());
}

fn rows(setup: &Setup, streamer: Option<&Streamer>) -> Vec<StreamRow> {
    let view = streamer.map(Streamer::view);
    let now = std::time::Instant::now();
    setup
        .destinations
        .iter()
        .map(|d| {
            let live = view.as_ref().and_then(|v| v.destinations.iter().find(|x| x.id == d.id));
            let words = match live {
                Some(l) => l.words.clone(),
                None => d
                    .missing(&store::secret(&d.id))
                    .map_or_else(|| session::words(Link::Idle, now, d.bitrate), |m| m.words()),
            };
            StreamRow {
                id: d.id.as_str().into(),
                label: d.label().into(),
                words: words.into(),
                live: live.is_some_and(|l| l.live),
                trouble: live.is_some_and(|l| l.trouble),
            }
        })
        .collect()
}

/// The text the servers get as what is playing: the sound that plays, else the show name.
fn title(ui: &AppWindow, engine: &Engine) -> String {
    let setup = &engine.setup;
    if setup.pad_names {
        let tiles = ui.global::<Soundboard>().get_tiles();
        if let Some(tile) = tiles.iter().find(|t| t.playing && !t.name.is_empty()) {
            return tile.name.to_string();
        }
    }
    let players = engine.watch.as_ref().map(Watch::players).unwrap_or_default();
    song_or_show(setup, &engine.typed, &players)
}

/// The song of the application chosen or the title typed; the show name when there is none.
fn song_or_show(setup: &Setup, typed: &str, players: &[Player]) -> String {
    let song = match setup.song_from.as_str() {
        "" => String::new(),
        TYPED => typed.trim().to_string(),
        id => players.iter().find(|p| p.id == id).map(Player::song).unwrap_or_default(),
    };
    if song.is_empty() { setup.show_name.clone() } else { song }
}

/// What can give the title: the show name alone, what is typed, then each application that can play.
/// The one chosen stays in the list while it is closed.
fn title_choices(engine: &Engine) -> Vec<(String, String)> {
    let mut all =
        vec![(String::new(), tr!("The show name only")), (TYPED.to_string(), tr!("What I type below"))];
    let players = engine.watch.as_ref().map(Watch::players).unwrap_or_default();
    all.extend(players.into_iter().map(|p| (p.id, p.name)));
    let wanted = &engine.setup.song_from;
    if !all.iter().any(|(id, _)| id == wanted) {
        all.push((wanted.clone(), tr!("{application} (closed)", application = wanted)));
    }
    all
}

/// Looks at the players of this computer while the Radio tab is open or one of them gives the title.
fn follow_players(ui: &AppWindow) {
    if !now_playing::KNOWN {
        return;
    }
    let on_tab = ui.get_page() == ui.global::<crate::Pages>().get_broadcast()
        && ui.global::<crate::BroadcastPage>().get_tab() == 0;
    with(|e| {
        let chosen = !e.setup.song_from.is_empty() && e.setup.song_from != TYPED;
        let now = Instant::now();
        if on_tab || chosen {
            e.watch_until = Some(now + LINGER);
            e.watch.get_or_insert_with(Watch::start);
        } else if e.watch_until.is_none_or(|until| now > until) {
            e.watch = None;
        }
    });
}

fn show_title(ui: &AppWindow) {
    let (all, wanted, now) = with(|e| (title_choices(e), e.setup.song_from.clone(), title(ui, e)));
    let p = ui.global::<StreamingPage>();
    let names: Vec<SharedString> = all.iter().map(|(_, name)| name.as_str().into()).collect();
    set_rows(p.get_title_names(), names, |m| p.set_title_names(m));
    p.set_title_index(all.iter().position(|(id, _)| *id == wanted).unwrap_or(0) as i32);
    p.set_title_now(now.trim().into());
}

fn collect(ui: &AppWindow) {
    let p = ui.global::<StreamingPage>();
    let tested = with(|e| {
        let got = e.test.as_ref().map(Receiver::try_recv);
        match got {
            Some(Ok(t)) => {
                e.test = None;
                Some(t)
            }
            Some(Err(TryRecvError::Disconnected)) => {
                e.test = None;
                p.set_testing(false);
                None
            }
            _ => None,
        }
    });
    if let Some(t) = tested {
        p.set_testing(false);
        p.set_test_result(session::test_words(t.result).into());
        if let Some(kind) = t.kind {
            p.set_version(if kind == Kind::Shoutcast2 { 2 } else { 1 });
        }
    }
    let fetched = with(|e| {
        let got = e.azura.as_ref().map(Receiver::try_recv);
        match got {
            Some(Ok(r)) => {
                e.azura = None;
                Some(r)
            }
            Some(Err(TryRecvError::Disconnected)) => {
                e.azura = None;
                Some(Err(Trouble::Unreachable))
            }
            _ => None,
        }
    });
    if let Some(result) = fetched {
        p.set_azura_busy(false);
        match result {
            Ok(stations) => {
                p.set_azura_result(
                    trn!("{n} station found.", "{n} stations found.", stations.len()).as_str().into(),
                );
                p.set_stations(strings(stations.iter().map(|s| s.name.clone())));
                let before = chosen(ui).map(|s| s.id);
                let again = stations.iter().position(|s| Some(s.id) == before);
                let index = again.or((!stations.is_empty()).then_some(0));
                with(|e| e.stations = stations);
                choose_station(ui, index);
                if again.is_none() {
                    fill_from_station(ui);
                }
            }
            Err(trouble) => {
                p.set_azura_result(trouble.words().as_str().into());
                p.set_stations(strings(Vec::new()));
                with(|e| e.stations.clear());
                choose_station(ui, None);
            }
        }
    }
}

fn choose_station(ui: &AppWindow, index: Option<usize>) {
    let p = ui.global::<StreamingPage>();
    let station = with(|e| index.and_then(|i| e.stations.get(i).cloned()));
    p.set_station(index.and_then(|i| i32::try_from(i).ok()).unwrap_or(-1));
    if station.is_some_and(|s| s.frontend.kind().is_none()) {
        p.set_azura_result(
            tr!("This station relays another stream: nobody can connect to it as a DJ.").as_str().into(),
        );
    }
}

/// Brings the page up to date with the stream. Runs twice a second in each window.
pub fn show(ui: &AppWindow) {
    collect(ui);
    follow_players(ui);
    let recording = ui.get_recording();
    let (view, rows, flags, note) = with(|e| {
        e.retire();
        if e.setup.follow_recording {
            if recording && !e.recording_before && e.streamer.is_none() {
                e.start();
                e.started_by_recording = e.streamer.is_some();
            } else if !recording && e.recording_before && e.started_by_recording {
                e.stop();
            }
        }
        e.recording_before = recording;
        let title = title(ui, e);
        if let Some(s) = &e.streamer {
            s.set_title(&title);
        }
        let opus_on_icecast = e.setup.destinations.iter().any(|d| d.codec == Codec::Opus);
        let note = if opus_on_icecast {
            tr!(
                "An Opus stream carries its own title: the server cannot be told what is playing while it runs."
            )
        } else {
            String::new()
        };
        let view = e.streamer.as_ref().map(Streamer::view);
        let rows = rows(&e.setup, e.streamer.as_ref());
        (view, rows, (e.setup.follow_recording, e.setup.pad_names), (note, e.message.clone()))
    });
    let p = ui.global::<StreamingPage>();
    match &view {
        Some(v) => {
            p.set_status(v.words.as_str().into());
            p.set_running(v.running);
        }
        None => {
            p.set_status(if note.1.is_empty() {
                tr!("Not on air").as_str().into()
            } else {
                note.1.as_str().into()
            });
            p.set_running(false);
        }
    }
    p.set_note(note.0.as_str().into());
    p.set_follow_recording(flags.0);
    p.set_pad_names(flags.1);
    set_rows(p.get_rows(), rows, |m| p.set_rows(m));
    show_sources(ui);
    show_title(ui);
}

fn change_setup(ui: &AppWindow, edit: impl FnOnce(&mut Setup)) {
    let saved = with(|e| {
        edit(&mut e.setup);
        store::save(&e.setup)
    });
    if let Err(e) = saved {
        tell(ui, &tr!("The settings could not be saved: {error}", error = e));
    }
    show(ui);
}

/// Connects the section of one window.
pub fn wire(ui: &AppWindow) {
    with(Engine::load);
    let p = ui.global::<StreamingPage>();
    p.set_azura_url(with(|e| e.setup.azuracast_url.clone()).as_str().into());
    let first = with(|e| e.editing);
    load_into(ui, first);
    let (show_name, key_set) = with(|e| (e.setup.show_name.clone(), store::azuracast_key_set()));
    p.set_show_name(show_name.as_str().into());
    p.set_azura_key_set(key_set);

    let weak = ui.as_weak();
    p.on_where_selected(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let mut draft = read_draft(&ui);
        draft.place = i;
        if i == 2 && draft.codec == 0 {
            draft.codec = 1;
            draft.bitrate = 2;
        }
        write_draft(&ui, &draft);
    });
    let weak = ui.as_weak();
    p.on_codec_selected(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let mut draft = read_draft(&ui);
        let wanted = usize::try_from(i).ok().and_then(|n| Codec::ALL.get(n)).copied().unwrap_or(Codec::Mp3);
        draft.codec = i;
        let codec = draft.codec();
        draft.codec =
            Codec::ALL.iter().position(|c| *c == codec).map_or(1, |n| i32::try_from(n).unwrap_or(1));
        draft.bitrate = codec
            .bitrates()
            .iter()
            .position(|b| *b == codec.default_bitrate())
            .map_or(0, |n| i32::try_from(n).unwrap_or(0));
        write_draft(&ui, &draft);
        if codec != wanted {
            tell(&ui, &tr!("SHOUTcast takes MP3 and AAC, not Opus."));
        }
    });
    let weak = ui.as_weak();
    p.on_address_pasted(move |text| {
        let Some(ui) = weak.upgrade() else { return };
        let mut draft = read_draft(&ui);
        match draft.apply_address(text.as_str()) {
            Applied::Filled => {
                write_draft(&ui, &draft);
                let page = ui.global::<StreamingPage>();
                page.set_address("".into());
                tell(&ui, &tr!("Filled in. Check the password, then press Test."));
            }
            Applied::AzuraCast(url) => {
                let page = ui.global::<StreamingPage>();
                page.set_where(0);
                page.set_azura_url(url.as_str().into());
                page.set_address("".into());
                tell(&ui, &tr!("This is an AzuraCast address. Give your API key, then find your stations."));
            }
            Applied::Invalid => {
                tell(&ui, &tr!("This is not an address. Write it like icecast://radio.example:8000/live"))
            }
        }
    });
    let weak = ui.as_weak();
    p.on_test(move || {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<StreamingPage>();
        let (mut destination, secret) = match build(&ui) {
            Ok(built) => built,
            Err(why) => return tell(&ui, &why),
        };
        if let Some(missing) =
            destination.missing(&secret).filter(|m| *m != crate::streaming::Missing::CodecForKind)
        {
            return tell(&ui, &missing.words());
        }
        let detect = page.get_where() == 2 && page.get_version() == 0;
        page.set_testing(true);
        page.set_test_result("".into());
        let (tx, rx) = std::sync::mpsc::channel();
        with(|e| e.test = Some(rx));
        thread::spawn(move || {
            let kind = detect.then(|| address::detect(&destination.host, destination.port)).flatten();
            if let Some(k) = kind.filter(|k| *k != Kind::Icecast) {
                destination.kind = k;
            }
            let _ = tx.send(Tested {
                kind: kind.filter(|k| *k != Kind::Icecast),
                result: session::test(&destination, &secret),
            });
        });
    });
    let weak = ui.as_weak();
    p.on_go(move || {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<StreamingPage>();
        let azura = page.get_where() == 0;
        let have = with(|e| !e.setup.destinations.is_empty());
        let typed = if azura {
            page.get_editor_open() || !page.get_streamer_password().is_empty()
        } else {
            !page.get_host().is_empty()
        };
        if typed || !have {
            if let Err(why) = commit(&ui) {
                return tell(&ui, &why);
            }
            page.set_editor_open(false);
        }
        with(Engine::start);
        show(&ui);
    });
    let weak = ui.as_weak();
    p.on_go_one(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let id = with(|e| {
            let i = usize::try_from(i).ok()?;
            e.setup.destinations.get(i).map(|d| d.id.clone())
        });
        if let Some(id) = id {
            with(|e| e.start_only(Some(&id)));
        }
        show(&ui);
    });
    let weak = ui.as_weak();
    p.on_stop(move || {
        with(Engine::stop);
        if let Some(ui) = weak.upgrade() {
            show(&ui);
        }
    });
    let weak = ui.as_weak();
    p.on_save(move || {
        let Some(ui) = weak.upgrade() else { return };
        match commit(&ui) {
            Ok(()) => {
                ui.global::<StreamingPage>().set_editor_open(false);
                tell(&ui, &tr!("Saved."));
            }
            Err(why) => tell(&ui, &why),
        }
        show(&ui);
    });
    let weak = ui.as_weak();
    p.on_add(move || {
        if let Some(ui) = weak.upgrade() {
            load_into(&ui, None);
        }
    });
    let weak = ui.as_weak();
    p.on_edit(move |i| {
        if let Some(ui) = weak.upgrade() {
            load_into(&ui, usize::try_from(i).ok());
        }
    });
    let weak = ui.as_weak();
    p.on_remove(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let Some(i) = usize::try_from(i).ok() else { return };
        let id = with(|e| e.setup.destinations.get(i).map(|d| d.id.clone()));
        let Some(id) = id else { return };
        let _ = store::save_secret(&id, &Secret::default());
        change_setup(&ui, |s| s.remove(&id));
        load_into(&ui, with(|e| (!e.setup.destinations.is_empty()).then_some(0)));
    });
    let weak = ui.as_weak();
    p.on_show_name_changed(move |text| {
        if let Some(ui) = weak.upgrade() {
            change_setup(&ui, |s| s.show_name = text.trim().to_string());
        }
    });
    let weak = ui.as_weak();
    p.on_title_selected(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let all = with(|e| title_choices(e));
        let id = usize::try_from(i).ok().and_then(|i| all.get(i)).map(|(id, _)| id.clone());
        change_setup(&ui, |s| s.song_from = id.unwrap_or_default());
        show_title(&ui);
    });
    let weak = ui.as_weak();
    p.on_title_typed(move |text| {
        with(|e| e.typed = text.trim().to_string());
        if let Some(ui) = weak.upgrade() {
            show(&ui);
        }
    });
    let weak = ui.as_weak();
    p.on_source_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            let all = source_choices(with(|e| e.setup.source_mix));
            let id = usize::try_from(i).ok().and_then(|i| all.get(i)).map_or(0, |(id, _)| *id);
            change_setup(&ui, |s| s.source_mix = id);
        }
    });
    let weak = ui.as_weak();
    p.on_make_mix(move || {
        let Some(ui) = weak.upgrade() else { return };
        let made = crate::softmix::desk::make_for(
            crate::softmix::shared(),
            &crate::softmix::rows::console_sources(),
            &tr!("Radio"),
        );
        match made {
            Ok(id) => change_setup(&ui, |s| s.source_mix = id),
            Err(why) => tell(&ui, &why),
        }
    });
    let weak = ui.as_weak();
    p.on_follow_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change_setup(&ui, |s| s.follow_recording = on);
        }
    });
    let weak = ui.as_weak();
    p.on_pad_names_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change_setup(&ui, |s| s.pad_names = on);
        }
    });
    let weak = ui.as_weak();
    p.on_azura_look(move || {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<StreamingPage>();
        let typed: String = page.get_azura_key().into();
        let url: String = page.get_azura_url().into();
        if !typed.trim().is_empty() {
            if let Err(e) = store::save_azuracast_key(&url, &typed) {
                return page.set_azura_result(
                    tr!("The settings could not be saved: {error}", error = e).as_str().into(),
                );
            }
            page.set_azura_key("".into());
            page.set_azura_key_set(true);
        } else if store::azuracast_key_set() && !store::azuracast_key_fits(&url) {
            return page.set_azura_result(
                tr!("The saved key is for another server. Type the key of this one, or forget the saved key")
                    .as_str()
                    .into(),
            );
        }
        change_setup(&ui, |s| s.azuracast_url = url.trim().to_string());
        let key = store::azuracast_key(&url);
        page.set_azura_busy(true);
        page.set_azura_result(tr!("Looking…").as_str().into());
        let (tx, rx) = std::sync::mpsc::channel();
        with(|e| e.azura = Some(rx));
        thread::spawn(move || {
            let _ = tx.send(azuracast::fetch(&url, &key));
        });
    });
    let weak = ui.as_weak();
    p.on_azura_forget_key(move || {
        let Some(ui) = weak.upgrade() else { return };
        let _ = store::save_azuracast_key("", "");
        ui.global::<StreamingPage>().set_azura_key_set(false);
    });
    let weak = ui.as_weak();
    p.on_station_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            choose_station(&ui, usize::try_from(i).ok());
            fill_from_station(&ui);
        }
    });

    let weak = ui.as_weak();
    ui.state::<Tick>().borrow().timer.start(TimerMode::Repeated, LOOK, move || {
        if let Some(ui) = weak.upgrade() {
            show(&ui);
        }
    });
    show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_draft_is_mp3_at_128_for_icecast() {
        let d = Draft::fresh();
        let dest = d.destination();
        assert_eq!((d.place, dest.kind, dest.codec, dest.bitrate), (1, Kind::Icecast, Codec::Mp3, 128));
    }

    #[test]
    fn an_icecast_address_fills_the_fields() {
        let mut d = Draft::fresh();
        assert_eq!(d.apply_address("icecast://source:s3cret@radio.example:8001/live.mp3"), Applied::Filled);
        let dest = d.destination();
        assert_eq!(
            (dest.host.as_str(), dest.port, dest.mount.as_str()),
            ("radio.example", 8001, "/live.mp3")
        );
        assert_eq!(
            (d.password.as_str(), dest.username.as_str(), dest.kind),
            ("s3cret", "source", Kind::Icecast)
        );
    }

    #[test]
    fn a_shoutcast_address_switches_the_place_and_leaves_opus() {
        let mut d = Draft::fresh();
        d.codec = 0;
        assert_eq!(d.apply_address("shoutcast://:pw@radio.example:9000"), Applied::Filled);
        let dest = d.destination();
        assert_eq!((d.place, dest.kind, dest.codec, dest.port), (2, Kind::Shoutcast1, Codec::Mp3, 9000));
        assert_eq!(d.apply_address("shoutcast2://radio.example"), Applied::Filled);
        assert_eq!(d.destination().kind, Kind::Shoutcast2);
        assert_eq!(d.destination().port, 8000);
    }

    #[test]
    fn an_azuracast_address_is_handed_to_the_connector() {
        let mut d = Draft::fresh();
        assert_eq!(
            d.apply_address("https://radio.example/public/late_show"),
            Applied::AzuraCast("https://radio.example".into())
        );
        assert_eq!(d.apply_address("not an address"), Applied::Invalid);
        assert_eq!(d.host, "");
    }

    #[test]
    fn opus_is_not_kept_for_shoutcast_and_a_bad_port_is_zero() {
        let mut d = Draft::fresh();
        d.codec = 0;
        d.place = 2;
        assert_eq!(d.destination().codec, Codec::Mp3);
        d.place = 1;
        assert_eq!(d.destination().codec, Codec::Opus);
        d.port = "99999".into();
        assert_eq!(d.destination().port, 0);
        d.port = "".into();
        assert_eq!(d.destination().port, 8000);
    }

    #[test]
    fn a_destination_goes_into_the_fields_and_back() {
        let d = Destination {
            id: "d4".into(),
            name: "Main".into(),
            kind: Kind::Shoutcast2,
            host: "radio.example".into(),
            port: 8100,
            stream_id: 3,
            codec: Codec::Aac,
            bitrate: 96,
            genre: "Talk".into(),
            ..Destination::default()
        };
        let back = Draft::from_destination(&d).destination();
        assert_eq!(back.kind, Kind::Shoutcast2);
        assert_eq!((back.stream_id, back.codec, back.bitrate, back.port), (3, Codec::Aac, 96, 8100));
        assert_eq!((back.id.as_str(), back.name.as_str(), back.genre.as_str()), ("d4", "Main", "Talk"));
    }

    #[test]
    fn an_azuracast_server_opens_again_as_one_and_keeps_what_was_set() {
        let station = Station {
            id: 1,
            name: "Late show".into(),
            shortcode: "late_show".into(),
            description: "At night".into(),
            frontend: azuracast::Frontend::Icecast,
            mounts: Vec::new(),
            streamers: None,
        };
        let (made, secret) =
            azuracast::destination("http://azura.lan", &station, None, "dj", "pw").expect("destination");
        assert_eq!(made.missing(&secret), None);
        let mut draft = Draft::from_destination(&made);
        assert_eq!(draft.place, 0, "AzuraCast, not Icecast");
        draft.id = "d2".into();
        draft.bitrate =
            i32::try_from(Codec::Mp3.bitrates().iter().position(|b| *b == 320).expect("320")).expect("small");
        draft.name = "Typed for another server".into();
        let kept = draft.over(made.clone());
        assert_eq!((kept.id.as_str(), kept.bitrate), ("d2", 320));
        assert_eq!(
            (kept.name.as_str(), kept.description.as_str()),
            ("Late show", "At night"),
            "the station's own"
        );
        assert_eq!((kept.port, kept.mount.as_str(), kept.username.as_str()), (8005, "/", "dj"));
        let text = serde_json::to_string(&kept).expect("written");
        assert_eq!(serde_json::from_str::<Destination>(&text).expect("read"), kept);
        assert!(!text.contains("pw"));
        let old: Destination =
            serde_json::from_str(r#"{"id":"d1","host":"radio.example"}"#).expect("an old file");
        assert_eq!(old.azuracast, None);
    }

    #[test]
    fn the_title_is_the_song_chosen_then_the_show_name() {
        let player = |id: &str, playing: bool, title: &str| Player {
            id: id.into(),
            name: id.into(),
            playing,
            artist: "Jean-Jacques Goldman".into(),
            title: title.into(),
            process: None,
            known_as: Vec::new(),
        };
        let mut setup = Setup { show_name: "Late show".into(), ..Setup::default() };
        let playing = [player("chromium", true, "Envole-moi"), player("firefox", true, "Positif")];
        assert_eq!(
            song_or_show(&setup, "Typed", &playing),
            "Late show",
            "nothing is told unless it is chosen"
        );
        setup.song_from = "chromium".into();
        assert_eq!(song_or_show(&setup, "", &playing), "Jean-Jacques Goldman - Envole-moi");
        assert_eq!(
            song_or_show(&setup, "", &[player("chromium", false, "Envole-moi")]),
            "Late show",
            "on pause"
        );
        assert_eq!(song_or_show(&setup, "", &playing[1..]), "Late show", "another application is not told");
        setup.song_from = TYPED.into();
        assert_eq!(song_or_show(&setup, " Positif ", &playing), "Positif");
        assert_eq!(song_or_show(&setup, " ", &playing), "Late show");
    }

    #[test]
    fn a_stream_that_could_not_start_leaves_its_reason() {
        let server = Destination { host: "radio.example".into(), ..Destination::default() };
        let mut engine = Engine {
            streamer: Some(Streamer::start(vec![(server, Secret::default())], Input::Console)),
            ..Engine::default()
        };
        let limit = Instant::now() + Duration::from_secs(10);
        while engine.streamer.is_some() && Instant::now() < limit {
            engine.retire();
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(engine.message, Problem::NothingToStart.words());
    }

    #[test]
    fn the_mix_of_the_radio_that_is_gone_is_not_taken_for_the_main_mix() {
        let all = source_choices(60_000);
        assert_eq!(all[0].0, 0);
        let (id, name) = all.last().expect("the one chosen");
        assert_eq!((*id, name.as_str()), (60_000, "This mix does not exist any more"));
        assert_eq!(source_choices(0).iter().filter(|(id, _)| *id == 0).count(), 1);
    }

    fn setup_of(names: &[&str]) -> Setup {
        let mut setup = Setup::default();
        for (i, name) in names.iter().enumerate() {
            setup.put(Destination {
                name: (*name).into(),
                host: format!("radio{i}.example"),
                ..Destination::default()
            });
        }
        setup
    }

    #[test]
    fn a_destination_is_named_by_position_name_or_identity() {
        let setup = setup_of(&["Main", "Backup"]);
        let named = |pick: Pick| destination_named(&setup, &pick, true);
        assert_eq!(named(Pick::Number(2)), Ok("d2".to_string()));
        assert_eq!(named(Pick::from("backup")), Ok("d2".to_string()));
        assert_eq!(named(Pick::from("2")), Ok("d2".to_string()));
        assert_eq!(named(Pick::from("D1")), Ok("d1".to_string()));
        for wrong in [Pick::Number(0), Pick::Number(3), Pick::from("nothing")] {
            assert_eq!(named(wrong).map_err(|e| e.code), Err(ErrorCode::InvalidParams));
        }
    }

    #[test]
    fn two_destinations_with_one_name_need_the_number() {
        let setup = setup_of(&["Radio", "Radio"]);
        assert_eq!(
            destination_named(&setup, &Pick::from("radio"), true).map_err(|e| e.code),
            Err(ErrorCode::InvalidParams)
        );
        assert_eq!(destination_named(&setup, &Pick::Number(1), true), Ok("d1".to_string()));
    }

    #[test]
    fn a_caller_on_the_network_never_sees_nor_uses_the_address_of_a_server() {
        let mut setup = setup_of(&["Main", ""]);
        setup.destinations[1].port = 8000;
        let local = |text: &str| destination_named(&setup, &Pick::from(text), true);
        let network = |text: &str| destination_named(&setup, &Pick::from(text), false);
        assert_eq!(local("radio1.example:8000"), Ok("d2".to_string()));
        assert_eq!(network("radio1.example:8000").map_err(|e| e.code), Err(ErrorCode::InvalidParams));
        assert_eq!(network("Destination 2"), Ok("d2".to_string()));
        assert_eq!(network("destination 2"), Ok("d2".to_string()));
        assert_eq!(network("main"), Ok("d1".to_string()));
        assert_eq!(network("2"), Ok("d2".to_string()));
        assert_eq!(network("d2"), Ok("d2".to_string()));
        assert_eq!(network_name(&setup.destinations[1], 1), "Destination 2");
        assert_eq!(network_name(&setup.destinations[0], 0), "Main");
        assert!(!network_name(&setup.destinations[1], 1).contains("radio1.example"));
    }
}
