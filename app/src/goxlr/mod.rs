//! The GoXLR and GoXLR Mini, through GoXLR Utility (`docs/goxlr.md`).
//!
//! One controller for the whole application: it holds the only connection to the daemon, fills the
//! globals of its page in every window and answers what is pressed in any of them. It lives on the
//! thread of the interface; the connection has its own thread.

mod link;
pub mod rows;
pub mod view;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use openstentor_goxlr::model::Files;
use openstentor_goxlr::types::*;
use openstentor_goxlr::{Command, DEFAULT_ADDRESS, Error, Mixer, Status};
use openstentor_i18n::tr;
use serde_json::Value;
use slint::{ComponentHandle, Model as _, ModelRc, SharedString, VecModel};

use link::{Link, Message};
pub use link::{Model, Report, plugged};
use view::Lighting;

use crate::mixer::rows::{self as lines, Change};
use crate::window::Component;
use crate::{
    GoxlrDial, GoxlrDrawing, GoxlrFader, GoxlrKey, GoxlrMute, GoxlrSample, GoxlrState, GoxlrUtility,
    MixerPage, RouteCell, SettingRow, ToastKind, Ui,
};

/// Where the project of the daemon is, with how to install it.
pub const WEBSITE: &str = "https://github.com/GoXLR-on-Linux/goxlr-utility";
/// The folder of the USB devices of Linux.
pub const USB_DEVICES: &str = "/sys/bus/usb/devices";

/// What the page shows instead of a GoXLR, as `GoxlrUtility.phase` numbers it.
const READY: i32 = 0;
const SILENT: i32 = 1;
const LOST: i32 = 2;
const NONE: i32 = 3;
const UNREADABLE: i32 = 4;
const OFF: i32 = 5;
const LOOKING: i32 = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub enabled: bool,
    /// Address of the daemon; empty for the usual one.
    pub address: String,
    /// The folder of the USB devices, to tell a GoXLR whose daemon is closed.
    pub usb: Option<PathBuf>,
    /// The names given to the mixers, by serial number.
    pub names: BTreeMap<String, String>,
    /// Off in a demonstration without a fake daemon: nothing real is touched.
    pub connects: bool,
}

/// What is kept between two starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub enabled: bool,
    pub address: String,
    pub names: BTreeMap<String, String>,
}

/// What a window asks.
enum Action {
    Choose(i32),
    Retry,
    Switch(bool),
    Address(String),
    Name(String),
    FaderMoved(i32, f32),
    MutePressed(i32),
    MuteSet(i32, GoxlrMute),
    CoughPressed,
    CoughHeld(bool),
    CoughSet(GoxlrMute),
    OnlyOnDevice,
    Preset(i32),
    Effect(i32),
    Encoder(i32, f32),
    Bank(i32),
    Sample(i32),
    SampleHeld(i32, bool),
    Line(String, Change),
    Route(i32, i32, bool),
}

enum Daemon {
    Waiting,
    Absent(Error),
    Connected { status: Arc<Status>, lighting: Value },
    Lost(String),
}

struct State {
    config: Config,
    daemon: Daemon,
    plugged: Option<Model>,
    /// Serial number of the mixer chosen; the first one when it is not there.
    chosen: String,
    windows: Vec<slint::Weak<Component>>,
    /// The window something was last pressed in: it hears what the daemon refuses.
    pressed: slint::Weak<Component>,
}

#[derive(Default)]
struct Models {
    devices: Rc<VecModel<SharedString>>,
    faders: Rc<VecModel<GoxlrFader>>,
    presets: Rc<VecModel<GoxlrKey>>,
    effects: Rc<VecModel<GoxlrKey>>,
    dials: Rc<VecModel<GoxlrDial>>,
    banks: Rc<VecModel<GoxlrKey>>,
    samples: Rc<VecModel<GoxlrSample>>,
    channels: Rc<VecModel<SettingRow>>,
    monitor: Rc<VecModel<SettingRow>>,
    microphone: Rc<VecModel<SettingRow>>,
    effect_rows: Rc<VecModel<SettingRow>>,
    sampler: Rc<VecModel<SettingRow>>,
    profiles: Rc<VecModel<SettingRow>>,
    inputs: Rc<VecModel<SharedString>>,
    outputs: Rc<VecModel<SharedString>>,
    cells: Rc<VecModel<RouteCell>>,
}

type Saver = Rc<dyn Fn(&Kept)>;

struct Inner {
    link: Link,
    state: RefCell<State>,
    models: Models,
    saver: RefCell<Option<Saver>>,
}

#[derive(Clone)]
pub struct Goxlr(Rc<Inner>);

thread_local! {
    static CURRENT: RefCell<Weak<Inner>> = const { RefCell::new(Weak::new()) };
}

/// Runs `f` with the controller of this thread, if there is one.
pub fn with(f: impl FnOnce(&Goxlr)) {
    let current = CURRENT.with_borrow(Weak::upgrade).map(Goxlr);
    if let Some(goxlr) = current {
        f(&goxlr);
    }
}

/// Sets the rows of a model, keeping the elements drawn from it: a fader being dragged stays.
fn sync<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (i, row) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}

fn model_of(mixer: &Mixer) -> Model {
    match mixer.device_type() {
        DeviceType::Mini => Model::Mini,
        _ => Model::Full,
    }
}

/// The mixers that could be read, by serial number.
fn readable(status: &Status) -> impl Iterator<Item = (&String, &Mixer)> {
    status.mixers.iter().filter_map(|(serial, mixer)| Some((serial, mixer.as_ref().ok()?)))
}

impl State {
    fn selected(&self) -> Option<(&str, &Mixer)> {
        let Daemon::Connected { status, .. } = &self.daemon else { return None };
        let chosen = readable(status).find(|(serial, _)| **serial == self.chosen);
        chosen.or_else(|| readable(status).next()).map(|(serial, mixer)| (serial.as_str(), mixer))
    }

    fn phase(&self) -> i32 {
        if !self.config.enabled {
            return OFF;
        }
        match &self.daemon {
            Daemon::Waiting => LOOKING,
            Daemon::Absent(_) => SILENT,
            Daemon::Lost(_) => LOST,
            Daemon::Connected { status, .. } if readable(status).next().is_some() => READY,
            Daemon::Connected { status, .. } if status.mixers.is_empty() => NONE,
            Daemon::Connected { .. } => UNREADABLE,
        }
    }

    fn present(&self) -> bool {
        let seen = matches!(&self.daemon, Daemon::Connected { status, .. } if !status.mixers.is_empty());
        self.config.enabled && self.config.connects && (seen || self.plugged.is_some())
    }

    fn name_of(&self, serial: &str, mixer: &Mixer) -> String {
        let given = self.config.names.get(serial).filter(|n| !n.trim().is_empty());
        given.cloned().unwrap_or_else(|| model_of(mixer).name().to_string())
    }

    fn title(&self) -> String {
        match self.selected() {
            Some((serial, mixer)) => self.name_of(serial, mixer),
            None => self.plugged.map_or("GoXLR", Model::name).to_string(),
        }
    }

    /// The names of the mixers, told apart by their serial number when two are the same.
    fn devices(&self) -> Vec<SharedString> {
        let Daemon::Connected { status, .. } = &self.daemon else { return Vec::new() };
        let names: Vec<(&String, String)> =
            readable(status).map(|(serial, mixer)| (serial, self.name_of(serial, mixer))).collect();
        names
            .iter()
            .map(|(serial, name)| match names.iter().filter(|(_, n)| n == name).count() {
                0 | 1 => name.into(),
                _ => format!("{name} ({serial})").into(),
            })
            .collect()
    }

    fn detail(&self) -> String {
        let address = self.address();
        match &self.daemon {
            Daemon::Absent(Error::NotUtility(why)) => {
                tr!("Something else answers at {address}: {reason}", address = address, reason = why)
            }
            Daemon::Absent(_) => tr!("Nothing answers at {address}.", address = address),
            Daemon::Lost(why) => why.clone(),
            Daemon::Connected { status, .. } => status
                .mixers
                .iter()
                .filter_map(|(serial, mixer)| Some(format!("{serial}: {}", mixer.as_ref().err()?)))
                .collect::<Vec<_>>()
                .join("\n"),
            Daemon::Waiting => String::new(),
        }
    }

    fn address(&self) -> String {
        match self.config.address.trim() {
            "" => DEFAULT_ADDRESS.to_string(),
            address => address.to_string(),
        }
    }

    fn target(&self) -> Option<String> {
        (self.config.enabled && self.config.connects).then(|| self.address())
    }
}

impl Goxlr {
    /// Starts the controller of this thread. `report` receives, on another thread, what must come
    /// back to [`Goxlr::handle`] on this one.
    pub fn new(config: Config, report: impl Fn(Report) + Send + 'static) -> Goxlr {
        let link = Link::spawn(config.usb.clone(), report);
        let state = State {
            config,
            daemon: Daemon::Waiting,
            plugged: None,
            chosen: String::new(),
            windows: Vec::new(),
            pressed: slint::Weak::default(),
        };
        let goxlr = Goxlr(Rc::new(Inner {
            link,
            state: RefCell::new(state),
            models: Models::default(),
            saver: RefCell::default(),
        }));
        let target = goxlr.0.state.borrow().target();
        goxlr.0.link.tell(Message::Connect(target));
        CURRENT.set(Rc::downgrade(&goxlr.0));
        goxlr
    }

    /// Keeps what the person chooses.
    pub fn on_save(&self, save: impl Fn(&Kept) + 'static) {
        self.0.saver.replace(Some(Rc::new(save)));
    }

    /// Fills the page of a window now and after every change, and listens to it.
    pub fn attach(&self, window: &Component) {
        {
            let mut state = self.0.state.borrow_mut();
            state.windows.retain(|w| w.upgrade().is_some());
            let known = state
                .windows
                .iter()
                .filter_map(slint::Weak::upgrade)
                .any(|w| std::ptr::eq(w.window(), window.window()));
            if known {
                return;
            }
            state.windows.push(window.as_weak());
        }
        self.wire(window);
        self.show();
    }

    fn wire(&self, window: &Component) {
        let utility = window.global::<GoxlrUtility>();
        let page = window.global::<MixerPage>();
        let drawing = window.global::<GoxlrDrawing>();
        let models = &self.0.models;
        utility.set_devices(ModelRc::from(models.devices.clone()));
        page.set_channels(ModelRc::from(models.channels.clone()));
        page.set_monitor(ModelRc::from(models.monitor.clone()));
        page.set_microphone(ModelRc::from(models.microphone.clone()));
        page.set_effects(ModelRc::from(models.effect_rows.clone()));
        page.set_sampler(ModelRc::from(models.sampler.clone()));
        page.set_profiles(ModelRc::from(models.profiles.clone()));
        page.set_inputs(ModelRc::from(models.inputs.clone()));
        page.set_outputs(ModelRc::from(models.outputs.clone()));
        page.set_cells(ModelRc::from(models.cells.clone()));
        drawing.set_surface(GoxlrState {
            faders: ModelRc::from(models.faders.clone()),
            presets: ModelRc::from(models.presets.clone()),
            effects: ModelRc::from(models.effects.clone()),
            dials: ModelRc::from(models.dials.clone()),
            banks: ModelRc::from(models.banks.clone()),
            samples: ModelRc::from(models.samples.clone()),
            ..Default::default()
        });
        let act = {
            let (inner, from) = (Rc::downgrade(&self.0), window.as_weak());
            Rc::new(move |action: Action| {
                if let Some(inner) = inner.upgrade() {
                    inner.state.borrow_mut().pressed = from.clone();
                    Goxlr(inner).act(action);
                }
            })
        };
        macro_rules! connect {
            ($global:ident.$on:ident, || $action:expr) => {{
                let act = act.clone();
                $global.$on(move || act($action));
            }};
            ($global:ident.$on:ident, |$($arg:ident),*| $action:expr) => {{
                let act = act.clone();
                $global.$on(move |$($arg),*| act($action));
            }};
        }
        connect!(utility.on_chosen, |i| Action::Choose(i));
        connect!(utility.on_retry, || Action::Retry);
        connect!(utility.on_switched, |on| Action::Switch(on));
        connect!(utility.on_address_edited, |text| Action::Address(text.into()));
        connect!(utility.on_named, |text| Action::Name(text.into()));
        connect!(drawing.on_fader_moved, |i, v| Action::FaderMoved(i, v));
        connect!(drawing.on_mute_pressed, |i| Action::MutePressed(i));
        connect!(drawing.on_mute_set, |i, m| Action::MuteSet(i, m));
        connect!(drawing.on_cough_pressed, || Action::CoughPressed);
        connect!(drawing.on_cough_held, |down| Action::CoughHeld(down));
        connect!(drawing.on_cough_set, |m| Action::CoughSet(m));
        connect!(drawing.on_bleep_pressed, || Action::OnlyOnDevice);
        connect!(drawing.on_clear_pressed, || Action::OnlyOnDevice);
        connect!(drawing.on_preset_pressed, |n| Action::Preset(n));
        connect!(drawing.on_effect_toggled, |i| Action::Effect(i));
        connect!(drawing.on_encoder_changed, |i, v| Action::Encoder(i, v));
        connect!(drawing.on_bank_pressed, |i| Action::Bank(i));
        connect!(drawing.on_sample_pressed, |i| Action::Sample(i));
        connect!(drawing.on_sample_held, |i, down| Action::SampleHeld(i, down));
        connect!(page.on_line_moved, |key, v| Action::Line(key.into(), Change::Moved(v)));
        connect!(page.on_line_chosen, |key, i| {
            Action::Line(key.into(), Change::Chosen(usize::try_from(i).unwrap_or(usize::MAX)))
        });
        connect!(page.on_line_switched, |key, on| Action::Line(key.into(), Change::Switched(on)));
        connect!(page.on_line_pressed, |key, i| {
            Action::Line(key.into(), Change::Pressed(usize::try_from(i).unwrap_or_default()))
        });
        connect!(page.on_line_named, |key, name| Action::Line(key.into(), Change::Named(name.into())));
        connect!(page.on_route_toggled, |i, o, on| Action::Route(i, o, on));
        utility.on_open_website(|| crate::pages::settings::open_url(WEBSITE));
    }

    /// Takes what the thread of the connection reports.
    pub fn handle(&self, report: Report) {
        {
            let mut state = self.0.state.borrow_mut();
            match report {
                Report::Refused(why) => {
                    drop(state);
                    self.tell(ToastKind::Error, &refusal(&why));
                    return;
                }
                Report::Off => {
                    state.daemon = Daemon::Waiting;
                    state.plugged = None;
                }
                Report::Absent { why, plugged } => {
                    state.daemon = Daemon::Absent(why);
                    state.plugged = plugged;
                }
                Report::Connected { status, lighting } => {
                    state.daemon = Daemon::Connected { status, lighting };
                    state.plugged = None;
                }
                Report::Lost { why, plugged } => {
                    state.daemon = Daemon::Lost(why);
                    state.plugged = plugged;
                }
            }
        }
        self.show();
    }

    /// Writes the pages again, as after a change of language.
    pub fn show(&self) {
        let state = self.0.state.borrow();
        let models = &self.0.models;
        let devices = state.devices();
        let device = state.selected().map_or(0, |(serial, _)| match &state.daemon {
            Daemon::Connected { status, .. } => readable(status).position(|(s, _)| s == serial).unwrap_or(0),
            _ => 0,
        });
        sync(&models.devices, devices);
        let mut mini = state.plugged == Some(Model::Mini);
        let mut cough = GoxlrMute::Unmuted;
        let (mut cough_hold, mut cough_target, mut cough_colour) = (false, String::new(), None);
        let (mut bleep, mut clearing) = (GoxlrKey::default(), false);
        let mut name = SharedString::new();
        if let (Some((serial, mixer)), Daemon::Connected { status, lighting }) =
            (state.selected(), &state.daemon)
        {
            let lighting = Lighting(lighting.get(serial));
            mini = model_of(mixer) == Model::Mini;
            name = state.config.names.get(serial).map(SharedString::from).unwrap_or_default();
            sync(&models.faders, view::faders(mixer, lighting));
            sync(&models.presets, view::presets(mixer, lighting));
            sync(&models.effects, view::effects(mixer, lighting));
            sync(&models.dials, view::dials(mixer, lighting));
            sync(&models.banks, view::banks(mixer, lighting));
            sync(&models.samples, view::samples(mixer, lighting));
            lines::sync(&models.channels, rows::channels(mixer));
            lines::sync(&models.monitor, rows::monitor(mixer));
            lines::sync(&models.microphone, rows::microphone(mixer));
            lines::sync(&models.effect_rows, rows::effects(mixer));
            lines::sync(&models.sampler, rows::sampler(mixer));
            lines::sync(&models.profiles, rows::profiles(mixer, &status.files));
            let (inputs, outputs, cells) = rows::routing(mixer);
            sync(&models.inputs, inputs);
            sync(&models.outputs, outputs);
            sync(&models.cells, cells);
            cough = view::cough(mixer);
            cough_hold = !mixer.cough_button.is_toggle;
            cough_target = view::mute_target(mixer.cough_button.mute_type);
            cough_colour = view::cough_colour(lighting);
            bleep = view::bleep(mixer, lighting);
            clearing = view::clearing(mixer);
        }
        let (phase, present, title, detail) = (state.phase(), state.present(), state.title(), state.detail());
        for window in state.windows.iter().filter_map(slint::Weak::upgrade) {
            let utility = window.global::<GoxlrUtility>();
            let drawing = window.global::<GoxlrDrawing>();
            utility.set_enabled(state.config.enabled);
            utility.set_address(state.config.address.as_str().into());
            utility.set_usual_address(DEFAULT_ADDRESS.into());
            utility.set_name(name.clone());
            utility.set_phase(phase);
            utility.set_present(present);
            utility.set_title(title.as_str().into());
            utility.set_detail(detail.as_str().into());
            utility.set_device(i32::try_from(device).unwrap_or(0));
            drawing.set_mini(mini);
            let mut surface = drawing.get_surface();
            surface.cough = cough;
            surface.cough_hold = cough_hold;
            surface.cough_target = cough_target.as_str().into();
            surface.cough_colour = cough_colour.unwrap_or_default();
            surface.has_cough_colour = cough_colour.is_some();
            surface.bleep = bleep.clone();
            surface.clearing = clearing;
            drawing.set_surface(surface);
        }
    }

    fn tell(&self, kind: ToastKind, text: &str) {
        let window = self.0.state.borrow().pressed.upgrade();
        if let Some(window) = window {
            window.global::<Ui>().invoke_notify(kind, text.into());
        }
    }

    fn save(&self) {
        let kept = {
            let state = self.0.state.borrow();
            Kept {
                enabled: state.config.enabled,
                address: state.config.address.clone(),
                names: state.config.names.clone(),
            }
        };
        let saver = self.0.saver.borrow().clone();
        if let Some(save) = saver {
            save(&kept);
        }
    }

    /// Changes where the daemon is, or whether it is used, and connects again.
    fn configure(&self, change: impl FnOnce(&mut Config)) {
        let target = {
            let mut state = self.0.state.borrow_mut();
            change(&mut state.config);
            state.daemon = Daemon::Waiting;
            state.plugged = None;
            state.target()
        };
        self.save();
        self.0.link.tell(Message::Connect(target));
        self.show();
    }

    fn send(&self, command: impl FnOnce(&Mixer) -> Option<Command>) {
        let message = {
            let state = self.0.state.borrow();
            state
                .selected()
                .and_then(|(serial, mixer)| Some(Message::Send(serial.to_string(), command(mixer)?)))
        };
        if let Some(message) = message {
            self.0.link.tell(message);
        }
    }

    fn act(&self, action: Action) {
        match action {
            Action::Choose(i) => {
                let serial = match &self.0.state.borrow().daemon {
                    Daemon::Connected { status, .. } => usize::try_from(i)
                        .ok()
                        .and_then(|i| readable(status).nth(i))
                        .map(|(serial, _)| serial.clone()),
                    _ => None,
                };
                if let Some(serial) = serial {
                    self.0.state.borrow_mut().chosen = serial;
                    self.show();
                }
            }
            Action::Retry => self.0.link.tell(Message::Retry),
            Action::Switch(on) => self.configure(|c| c.enabled = on),
            Action::Address(address) => self.configure(|c| c.address = address.trim().to_string()),
            Action::Name(name) => {
                let serial = self.0.state.borrow().selected().map(|(serial, _)| serial.to_string());
                if let Some(serial) = serial {
                    let name = name.trim().to_string();
                    if name.is_empty() {
                        self.0.state.borrow_mut().config.names.remove(&serial);
                    } else {
                        self.0.state.borrow_mut().config.names.insert(serial, name);
                    }
                    self.save();
                    self.show();
                }
            }
            Action::FaderMoved(i, level) => self.send(|mixer| {
                let fader = mixer.fader_status.get(&fader_of(i)?)?;
                Some(Command::SetVolume(fader.channel, view::volume(level)))
            }),
            Action::MutePressed(i) => self.send(|mixer| {
                let name = fader_of(i)?;
                let fader = mixer.fader_status.get(&name)?;
                let next = view::pressed(fader.mute_state, fader.mute_type);
                Some(Command::SetFaderMuteState(name, next))
            }),
            Action::MuteSet(i, mute) => {
                self.send(|_| Some(Command::SetFaderMuteState(fader_of(i)?, view::state_of(mute))))
            }
            Action::CoughPressed => {
                self.cough(|mixer| view::pressed(mixer.cough_button.state, mixer.cough_button.mute_type))
            }
            Action::CoughSet(mute) => self.cough(|_| view::state_of(mute)),
            Action::CoughHeld(down) => {
                if down {
                    self.tell(ToastKind::Info, &hold_on_device());
                }
            }
            Action::OnlyOnDevice => self.tell(ToastKind::Info, &tr!("Press it on the GoXLR.")),
            Action::Preset(number) => self.send(|_| {
                let preset = usize::try_from(number - 1).ok().and_then(|i| EffectBankPresets::ALL.get(i))?;
                Some(Command::SetActiveEffectPreset(*preset))
            }),
            Action::Effect(i) => self.send(|mixer| {
                let i = usize::try_from(i).ok()?;
                let on = !*view::effects_on(mixer).get(i)?;
                Some(match i {
                    0 => Command::SetFXEnabled(on),
                    1 => Command::SetMegaphoneEnabled(on),
                    2 => Command::SetRobotEnabled(on),
                    _ => Command::SetHardTuneEnabled(on),
                })
            }),
            Action::Encoder(i, value) => {
                self.send(|mixer| view::turn(mixer, usize::try_from(i).ok()?, value))
            }
            Action::Bank(i) => self.send(|_| {
                let bank = usize::try_from(i).ok().and_then(|i| SampleBank::ALL.get(i))?;
                Some(Command::SetActiveSamplerBank(*bank))
            }),
            Action::Sample(i) => self.send(|mixer| {
                let (bank, button, playing) = sample(mixer, i)?;
                Some(match playing {
                    true => Command::StopSamplePlayback(bank, button),
                    false => Command::PlayNextSample(bank, button),
                })
            }),
            Action::SampleHeld(i, down) => self.send(|mixer| {
                let (bank, button, _) = sample(mixer, i)?;
                Some(match down {
                    true => Command::PlayNextSample(bank, button),
                    false => Command::StopSamplePlayback(bank, button),
                })
            }),
            Action::Line(key, change) => {
                let files = match &self.0.state.borrow().daemon {
                    Daemon::Connected { status, .. } => status.files.clone(),
                    _ => Files::default(),
                };
                self.send(|mixer| rows::command(mixer, &files, &key, &change));
            }
            Action::Route(input, output, on) => self.send(|mixer| {
                rows::route(mixer, usize::try_from(input).ok()?, usize::try_from(output).ok()?, on)
            }),
        }
    }

    /// The daemon refuses to set a cough key that works while it is held.
    fn cough(&self, next: impl FnOnce(&Mixer) -> MuteState) {
        let held = self.0.state.borrow().selected().is_some_and(|(_, m)| !m.cough_button.is_toggle);
        if held {
            self.tell(ToastKind::Info, &hold_on_device());
        } else {
            self.send(|mixer| Some(Command::SetCoughMuteState(next(mixer))));
        }
    }
}

fn hold_on_device() -> String {
    tr!("The cough key mutes while it is held: press it on the GoXLR.")
}

fn refusal(why: &Error) -> String {
    match why {
        Error::Rejected(reason) => tr!("GoXLR Utility refused: {reason}", reason = reason),
        Error::Timeout => tr!("GoXLR Utility did not answer in time."),
        _ => tr!("The connection to GoXLR Utility was lost."),
    }
}

fn fader_of(index: i32) -> Option<FaderName> {
    usize::try_from(index).ok().and_then(|i| FaderName::ALL.get(i)).copied()
}

/// The bank and the key pressed, and whether it plays.
fn sample(mixer: &Mixer, index: i32) -> Option<(SampleBank, SampleButtons, bool)> {
    let button = usize::try_from(index).ok().and_then(|i| SampleButtons::ALL.get(i)).copied()?;
    let sampler = mixer.sampler.as_ref()?;
    let bank = sampler.active_bank;
    let playing = sampler.banks.get(&bank).and_then(|b| b.get(&button)).is_some_and(|k| k.is_playing);
    Some((bank, button, playing))
}
