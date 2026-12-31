//! The settings of OpenStentor itself: interface, background, remote control, MIDI bindings,
//! protection and diagnostics. Preferences are saved at each change and applied at once where
//! the thing they control can change while the application runs.

use std::cell::{Cell, RefCell};
use std::io;
use std::net::IpAddr;
use std::ops::Deref;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use openstentor_device::Capability;
use openstentor_device::remedy::{Problem, Remedy};
use openstentor_device::safety::{self, Protection};
use openstentor_i18n::{self as i18n, tr, tr_noop, trn};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::api::Service;
use crate::api::midi::{self, Binding, Kind, Message};
use crate::api::obs;
use crate::api::{dock, remote, token};
use crate::background::{self, Tray, TrayActions};
use crate::chord::{Chord, Modifiers};
use crate::desk;
use crate::desktop::{self, Keys};
use crate::language;
use crate::pages::midi_bindings::{
    ActionKind, Draft, KINDS, action_summary, action_summary_named, classify, kind_label, trigger_summary,
};
use crate::pages::settings::open_url;
use crate::prefs::Preferences;
use crate::shortcuts::Action;
use crate::window::{self, At, Component};
use crate::worker::Command;

mod obs_page;
mod pad_link;
mod streaming_page;
mod updates;
use crate::{
    AppWindow, BindingRow, FolderRow, GuidePage, LanRow, Pages, PrefsPage, ShortcutRow, Theme, ThemeChoice,
    ToastKind, Ui, UnderTest, paths, portable, theme, zoom,
};
pub use obs_page::wire as wire_obs;

/// Reads the preferences from another page.
pub fn read_prefs<R>(read: impl FnOnce(&Preferences) -> R) -> Option<R> {
    let mut shared = None;
    crate::desk::with(|desk| shared = desk.settings());
    shared.map(|s| read(&s.prefs.borrow()))
}

/// Changes the preferences from another page, keeps them and applies them. The error says why they
/// could not be kept.
pub fn change_prefs(edit: impl FnOnce(&mut Preferences)) -> Result<(), String> {
    let mut shared = None;
    crate::desk::with(|desk| shared = desk.settings());
    let Some(shared) = shared else { return Err(tr!("The settings are not ready yet.")) };
    shared.change(edit).map_err(|e| tr!("The settings could not be saved: {error}", error = e))
}
pub use pad_link::{Bound, bind_tile, give_back, shown_console, trigger_pads};
pub use streaming_page::{
    api_report as streaming_report, api_start as streaming_start, api_stop as streaming_stop, radio_uses,
    show_meter as show_radio_meter, shutdown as shutdown_streaming, wire as wire_streaming,
};

/// Longest wait for a pad press while the editor learns a trigger.
const LEARN_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Default)]
struct Editor {
    index: Option<usize>,
    original: Option<Binding>,
}

struct Learning {
    stop: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<Message>>>,
    since: Instant,
    timer: slint::Timer,
}

/// Everything the page needs, shared by its handlers in every window. It lives on the interface
/// thread.
pub struct Shared {
    path: PathBuf,
    prefs: RefCell<Preferences>,
    service: Rc<RefCell<Option<Service>>>,
    tray: Tray,
    keep: Cell<bool>,
    editor: RefCell<Editor>,
    deleted: RefCell<Option<(usize, Binding)>>,
    learning: RefCell<Option<Learning>>,
    windows: RefCell<Vec<slint::Weak<Component>>>,
    /// What the language choice is now: the saved word, or the one of a command line.
    language: RefCell<String>,
    update: updates::State,
    /// The row of the local network settings whose last change was refused, and why.
    lan_error: RefCell<(String, String)>,
    /// What was said last about the outputs that are on and do not run.
    lan_alert: RefCell<String>,
    /// The lines of the mixes made on this computer, kept in place so that a meter moving does not
    /// rebuild the page.
    mix_model: Rc<VecModel<LanRow>>,
    /// The rows of the local network, kept in place so that a state changing does not rebuild them.
    lan_model: Rc<VecModel<LanRow>>,
    /// The beats of the timer of the mixes, to do some work once in four.
    ticks: Cell<u32>,
    /// Shows invented outputs that run, for pictures of the page; nothing is started nor kept.
    lan_sample: Cell<bool>,
    mix_timer: slint::Timer,
    mix_listen: Cell<bool>,
    mix_monitor: RefCell<crate::softmix::monitor::Monitor>,
    desk: DeskModels,
    desk_listen: RefCell<Option<crate::softmix::listen::Listener>>,
    desk_other: Cell<Option<u16>>,
    desk_error: RefCell<String>,
}

/// What the mixing desk of the Broadcast page shows, kept in place so that a meter moving does not
/// rebuild the strips under the pointer.
#[derive(Default)]
struct DeskModels {
    strips: Rc<VecModel<crate::DeskStrip>>,
    mixes: Rc<VecModel<SharedString>>,
    chips: Rc<VecModel<SharedString>>,
    presets: Rc<VecModel<SharedString>>,
    others: Rc<VecModel<SharedString>>,
    channels: Rc<VecModel<SharedString>>,
    on_air: Rc<VecModel<crate::OnAirItem>>,
}

/// Makes `model` hold `wanted`: row by row when the list has the same shape, so that what is on screen
/// stays in place (a field being typed in, a slider in hand), whole otherwise.
fn keep_rows<T: Clone + PartialEq + 'static>(
    model: &VecModel<T>,
    wanted: Vec<T>,
    same: impl Fn(&T, &T) -> bool,
) {
    let same_shape = model.row_count() == wanted.len()
        && wanted.iter().enumerate().all(|(i, w)| model.row_data(i).is_some_and(|r| same(&r, w)));
    if !same_shape {
        model.set_vec(wanted);
        return;
    }
    for (i, row) in wanted.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}

/// [`keep_rows`] for the lines of the network and of the mixes. A new list of choices never equals the one
/// on screen, even with the same words, so the old one is kept when the words are the same.
fn keep_lines(model: &VecModel<LanRow>, mut wanted: Vec<LanRow>) {
    for (i, line) in wanted.iter_mut().enumerate() {
        if let Some(shown) = model.row_data(i)
            && shown.key == line.key
            && shown.choices.iter().eq(line.choices.iter())
        {
            line.choices = shown.choices;
        }
    }
    keep_rows(model, wanted, |a, b| a.key == b.key && a.kind == b.kind);
}

/// The key of each channel in the bar above the pages, by the name it shows there: its text ("1",
/// "V1") and its colour, so that a strip of the desk looks like the same channel everywhere.
fn console_keys(ui: &Component) -> std::collections::HashMap<String, (SharedString, Option<slint::Color>)> {
    let mut keys = std::collections::HashMap::new();
    for model in [ui.get_physical_strips(), ui.get_virtual_strips()] {
        for strip in model.iter() {
            keys.entry(strip.name.to_string())
                .or_insert_with(|| (strip.label.clone(), strip.has_colour.then_some(strip.colour)));
        }
    }
    keys
}

/// Makes `model` hold `wanted`, touching it only when it differs.
fn keep_strings(model: &VecModel<SharedString>, wanted: Vec<String>) {
    let same = model.row_count() == wanted.len()
        && wanted.iter().enumerate().all(|(i, w)| model.row_data(i).is_some_and(|r| r.as_str() == w));
    if !same {
        model.set_vec(wanted.into_iter().map(SharedString::from).collect::<Vec<_>>());
    }
}

/// The page in one window. The preferences are the same in all of them; the editor, the messages
/// and what is asked of a console stay in the window where the user acts.
#[derive(Clone)]
struct Panel {
    shared: Rc<Shared>,
    window: slint::Weak<Component>,
}

impl Deref for Panel {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.shared
    }
}

fn notify(ui: &AppWindow, kind: ToastKind, text: impl Into<SharedString>) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

/// The texts of the page that Rust makes for each window: the names of the choices and of the folders.
fn texts(ui: &Component) {
    let page = ui.global::<PrefsPage>();
    page.set_theme_choices(strings(theme::CHOICES.iter().map(|(_, _, name)| i18n::t(name))));
    page.set_size_choices(strings(zoom::names()));
    page.set_contrast_choices(strings(theme::CONTRASTS.iter().map(|(_, _, name)| i18n::t(name))));
    page.set_language_choices(strings(language::choices()));
    page.set_kind_choices(strings(KINDS.iter().map(|k| i18n::t(kind_label(*k)))));
    page.set_action_choices(strings(ActionKind::CHOICES.iter().map(|k| i18n::t(k.label()))));
    page.set_channel_choices(strings(
        std::iter::once(tr!("Any channel"))
            .chain((1..=16).map(|channel| tr!("Channel {channel}", channel = channel))),
    ));
    page.set_portable(portable::root().is_some());
    page.set_portable_note(portable::note().into());
    page.set_folders(ModelRc::new(VecModel::from(
        folder_list()
            .into_iter()
            .map(|(label, dir)| FolderRow {
                label: i18n::t(label).into(),
                path: dir.to_string_lossy().as_ref().into(),
            })
            .collect::<Vec<_>>(),
    )));
}

/// The choice in force, which a command line may have set over the saved one.
fn theme_index(ui: &Component) -> i32 {
    match ui.global::<Theme>().get_choice() {
        ThemeChoice::System => theme::Choice::System,
        ThemeChoice::Light => theme::Choice::Light,
        ThemeChoice::Dark => theme::Choice::Dark,
    }
    .index()
}

fn folder_list() -> Vec<(&'static str, PathBuf)> {
    let mut list = vec![
        (tr_noop!("Shows"), paths::shows_dir()),
        (tr_noop!("Data"), paths::data_dir()),
        (tr_noop!("Settings"), paths::config_dir()),
        (tr_noop!("Cache"), paths::cache_dir()),
        (tr_noop!("State"), paths::state_dir()),
    ];
    if let Some(root) = portable::root() {
        list.push((tr_noop!("Portable folder"), root.to_path_buf()));
    }
    list
}

/// What the page of the shortcuts says, in the language in force.
struct ShortcutsText {
    keys_portal: bool,
    own: bool,
    ok: bool,
    state: String,
    note: String,
    rows: Vec<ShortcutRow>,
}

fn shortcuts_text() -> ShortcutsText {
    let view = desktop::shortcut_view();
    let own = crate::platform::shortcuts::own_keys();
    let (state, note) = match &view.keys {
        Keys::Asking => (tr!("Looking for the portal of your desktop"), String::new()),
        Keys::NoPortal => (
            tr!("No way to register shortcuts"),
            tr!(
                "This desktop has no portal for global shortcuts, and a Wayland session offers no other way. Bind the commands below in the keyboard settings of your system."
            ),
        ),
        Keys::NotChosen if own => (
            tr!("No shortcut set"),
            tr!(
                "Record the keys of each action below: they work whatever program is in front. OpenStentor never picks a key for you."
            ),
        ),
        Keys::NotChosen => (
            tr!("No shortcut set"),
            tr!("Choose the keys: your desktop shows its own dialog. OpenStentor never picks a key for you."),
        ),
        Keys::Waiting => (tr!("Waiting for your desktop"), tr!("Answer the dialog of your desktop.")),
        Keys::Bound if own => (
            tr!("Shortcuts registered"),
            tr!("OpenStentor keeps these keys while it runs. Record another key to change one, or clear it."),
        ),
        Keys::Bound => (
            tr!("Shortcuts registered"),
            tr!("Your desktop keeps the keys. Change them in its dialog or in its keyboard settings."),
        ),
        Keys::Failed(why) if own => {
            (tr!("Not registered"), tr!("The shortcuts were not registered: {why}", why = why))
        }
        Keys::Failed(why) => {
            (tr!("Not registered"), tr!("The desktop did not register the shortcuts: {why}", why = why))
        }
        Keys::Stopped => (tr!("Not registered"), desktop::shortcuts_stopped()),
    };
    let rows = view
        .rows
        .iter()
        .map(|(action, key)| {
            let shown = if own {
                Chord::parse(key).map(|chord| chord.shown()).unwrap_or_default()
            } else {
                key.clone()
            };
            ShortcutRow { name: action.name().into(), key: shown.into(), command: action.command().into() }
        })
        .collect();
    ShortcutsText {
        keys_portal: !matches!(view.keys, Keys::Asking | Keys::NoPortal),
        own,
        ok: view.keys == Keys::Bound,
        state,
        note,
        rows,
    }
}

/// A web page origin as the WebSocket compares it: scheme, host and port, no path.
pub fn clean_origin(text: &str) -> Result<String, String> {
    let text = text.trim().trim_end_matches('/');
    let rest = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .ok_or_else(|| tr!("An origin starts with http:// or https://"))?;
    if rest.is_empty() || rest.contains(['/', ' ', '?', '#']) {
        return Err(tr!("An origin is a scheme, a host and perhaps a port, without a path"));
    }
    Ok(text.to_string())
}

/// Whether `text` listens beyond this computer.
pub fn exposes_network(text: &str) -> bool {
    text.trim().parse::<IpAddr>().is_ok_and(|ip| !ip.is_loopback())
}

fn repository() -> String {
    env!("CARGO_PKG_REPOSITORY").trim_end_matches('/').trim_end_matches(".git").to_string()
}

pub fn protection_text(protection: Option<Protection>) -> (String, bool) {
    match protection {
        Some(Protection::KernelQuirk) => (tr!("Protected by the kernel setting"), true),
        Some(Protection::Guarded) => (tr!("Protected: its guard is listening"), true),
        Some(Protection::GuardStopped) => {
            (tr!("Not protected: its guard is installed but is not listening"), false)
        }
        Some(Protection::Incomplete) => {
            (tr!("Protected in this USB mode, but not in every other one"), false)
        }
        Some(Protection::SharedReader) => {
            (tr!("Not protected: another program listens to the console, and may stop"), false)
        }
        Some(Protection::HeldOpen) => (tr!("OpenStentor listens to the console until it quits"), true),
        Some(Protection::Unprotected) => {
            (tr!("Not protected: closing OpenStentor could freeze the console"), false)
        }
        None => (tr!("Known once a console is connected"), false),
    }
}

/// Shows the freeze protection of the console in use, and the command of `remedy` that provides or
/// completes it.
pub fn show_protection(ui: &AppWindow, protection: Option<Protection>, remedy: Option<&Remedy>) {
    let page = ui.global::<PrefsPage>();
    let remedy = remedy.filter(|r| r.problem == Problem::Unprotected);
    let (text, ok) = match remedy {
        Some(r) if protection_text(protection).1 => (r.title.clone(), false),
        _ => protection_text(protection),
    };
    page.set_protection_state(text.into());
    page.set_protection_ok(ok);
    page.set_protection_command(remedy.map(|r| r.commands().join(" && ")).unwrap_or_default().into());
    let held = match openstentor_device::platform::HAS_BOOT_PROTECTION {
        true => kernel_list(&safety::running_quirks()),
        false => tr!("This system has no such setting"),
    };
    page.set_protection_parameter(held.into());
}

/// The entries the running kernel holds, for the advanced view.
fn kernel_list(list: &str) -> String {
    let entries: Vec<&str> = list.trim().split(',').filter(|e| !e.is_empty() && *e != "(null)").collect();
    if entries.is_empty() { tr!("Not set") } else { entries.join(", ") }
}

/// Puts the page in a state named on the command line, for screenshots: `section=N`,
/// `search=TEXT`, `editor`, `report`, and `mixes-tab=N` for the tab of the Mixes page and `broadcast-tab=N`
/// and `obs-tab=N` for those of the Broadcast and OBS pages, `goxlr-tab=N` for that of the GoXLR page.
/// `desk-mix` adds a mix when there is none, for pictures of the mixing desk; `lan-sample` shows invented
/// outputs of the local network that run, and `lan-open=KEY` opens the settings of one (`http.on`).
/// `obs-sample=video` or `obs-sample=pads` shows OBS connected with invented scenes and that function on.
pub fn apply_state(ui: &AppWindow, states: &[String]) {
    let page = ui.global::<crate::SettingsPage>();
    let prefs = ui.global::<PrefsPage>();
    for state in states {
        match state.split_once('=') {
            Some(("section", n)) => page.set_section(n.parse().unwrap_or(0)),
            Some(("broadcast-tab", n)) => ui.global::<crate::BroadcastPage>().set_tab(n.parse().unwrap_or(0)),
            Some(("obs-tab", n)) => ui.global::<crate::ObsPage>().set_tab(n.parse().unwrap_or(0)),
            Some(("obs-sample", function)) => obs_page::sample(ui, function),
            Some(("goxlr-tab", n)) => ui.global::<crate::MixerPage>().set_tab(n.parse().unwrap_or(0)),
            Some(("mixes-tab", n)) => ui.global::<crate::MixesPage>().set_tab(n.parse().unwrap_or(0)),
            Some(("search", text)) => {
                page.set_query(text.into());
                page.invoke_query_changed(text.into());
            }
            _ if state == "tray-gnome" => {
                prefs.set_keep_background(true);
                prefs.set_tray_ok(false);
                prefs.set_tray_state(background::gnome_extension_hint().into());
            }
            _ if state == "tray-ok" => {
                prefs.set_keep_background(true);
                prefs.set_tray_ok(true);
                prefs.set_tray_state(tr!("Icon shown in the notification area").into());
            }
            Some(("lan-open", key)) => ui.global::<crate::BroadcastPage>().set_lan_open(key.into()),
            _ if state == "lan-sample" => {
                crate::desk::with(|desk| {
                    if let Some(shared) = desk.settings() {
                        shared.lan_sample.set(true);
                        shared.refresh_lan();
                        shared.show_on_air();
                    }
                });
            }
            _ if state == "desk-mix" => desk_mix(50),
            _ if state == "editor" => prefs.invoke_binding_new(),
            _ if state == "report" => prefs.invoke_report_requested(),
            _ => {}
        }
    }
}

/// Adds a mix once the folder of the console is known, unless there is one already. It looks for the
/// window each time: the session of the first one is gone by the time the console is there.
fn desk_mix(tries: u32) {
    slint::Timer::single_shot(Duration::from_millis(100), move || {
        let registry = crate::softmix::shared();
        if registry.folder().is_none() && tries > 0 {
            return desk_mix(tries - 1);
        }
        let mut shown = None;
        crate::desk::with(|desk| shown = desk.main_window());
        if let Some(ui) = shown
            && registry.list().is_empty()
        {
            ui.global::<crate::BroadcastPage>().invoke_desk_pressed("mix.new".into());
        }
    });
}

/// Shows the diagnostics report that was asked for, so that it can be read before it is copied.
pub fn show_report(ui: &AppWindow, text: &str) {
    let page = ui.global::<PrefsPage>();
    page.set_report(text.into());
    page.set_report_loading(false);
}

impl Shared {
    /// Takes the language of a command line as the choice in force.
    pub fn force_language(&self, word: &str) {
        self.language.replace(word.to_string());
        self.show();
    }

    /// Writes again, in the language in force, the texts of the page that Rust made once for each window.
    pub fn retext(&self) {
        self.everywhere(texts);
        self.tray.refresh();
        self.show();
    }

    fn everywhere(&self, f: impl Fn(&Component)) {
        for window in self.windows.borrow().iter().filter_map(slint::Weak::upgrade) {
            f(&window);
        }
    }

    /// The same change as a switch of the page, for the automation interface: checked, kept,
    /// applied. The reason is told when the change is refused.
    fn lan_switch_from_api(&self, key: &str, on: bool) -> Result<(), String> {
        use crate::lan::rows::{self, Change};
        let mut prefs = self.prefs.borrow().clone();
        let path = crate::lan::access::secrets_path();
        let mut secrets = crate::lan::access::Secrets::load(&path);
        let secrets_changed = rows::change(&mut prefs.lan, &mut secrets, key, Change::Switch(on))?;
        if secrets_changed {
            secrets.save(&path).map_err(|e| tr!("The keys could not be saved: {error}", error = e))?;
        }
        let lan = prefs.lan;
        *self.lan_error.borrow_mut() = Default::default();
        self.change(|p| p.lan = lan).map_err(|e| tr!("The settings could not be saved: {error}", error = e))
    }

    /// Changes the preferences, writes them and applies them, for a page that has no panel of its own.
    pub(crate) fn change(&self, edit: impl FnOnce(&mut Preferences)) -> io::Result<()> {
        edit(&mut self.prefs.borrow_mut());
        let written = self.write();
        self.reconfigure();
        written
    }

    fn reconfigure(&self) {
        let prefs = self.prefs.borrow().clone();
        crate::desktop::prefs_changed(&prefs);
        if let Some(service) = self.service.borrow_mut().as_mut() {
            service.reconfigure(&prefs);
        }
        self.show();
    }

    /// The icon of the notification area, which says what the application is doing.
    pub fn tray(&self) -> Tray {
        self.tray.clone()
    }

    fn write(&self) -> io::Result<()> {
        let mut prefs = self.prefs.borrow_mut();
        prefs.take_shared(&self.path);
        prefs.save(&self.path)
    }

    /// The person chose the keys of the global shortcuts: they are registered again at each start.
    pub fn keys_chosen(&self) {
        self.prefs.borrow_mut().shortcuts_chosen = true;
        if let Err(e) = self.write() {
            eprintln!("openstentor: the settings could not be saved: {e}");
        }
    }

    /// Whether closing the window leaves the application running.
    pub fn keeps_running(&self) -> bool {
        self.keep.get() && self.tray.active()
    }

    /// Creates the icon of the notification area when the application is to stay in the
    /// background. When it cannot be shown and the window was to start hidden, the window opens.
    pub fn begin(&self, hidden: bool) {
        if self.keep.get() {
            self.start_tray(hidden);
        }
    }

    /// Starts the clock of the daily look for a new version.
    pub fn watch_updates(self: &Rc<Self>) {
        updates::watch(self);
    }

    /// Takes the states of a demonstration that concern the look for a new version.
    pub fn simulate_updates(self: &Rc<Self>, states: &[String]) {
        updates::simulate(self, states);
    }

    pub fn wants_hidden(&self) -> bool {
        let prefs = self.prefs.borrow();
        prefs.keep_in_background && prefs.start_hidden
    }

    fn start_tray(&self, open_on_failure: bool) {
        let actions = TrayActions {
            show: Arc::new(|| {
                let _ = slint::invoke_from_event_loop(desk::raise);
            }),
            quit: Arc::new(|| {
                let _ = slint::invoke_from_event_loop(|| {
                    let _ = slint::quit_event_loop();
                });
            }),
            act: Arc::new(crate::desktop::tray_action),
        };
        self.everywhere(|ui| {
            ui.global::<PrefsPage>().set_tray_state(tr!("Looking for the notification area").into())
        });
        let windows = self.windows.borrow().clone();
        self.tray.start(actions, move |outcome| {
            let _ = slint::invoke_from_event_loop(move || {
                let text = match outcome {
                    Ok(()) => tr!("Icon shown in the notification area"),
                    Err(_) => crate::platform::tray::missing_host_hint().unwrap_or_else(|| {
                        tr!("No notification area found: closing the window quits OpenStentor")
                    }),
                };
                for ui in windows.iter().filter_map(slint::Weak::upgrade) {
                    let page = ui.global::<PrefsPage>();
                    page.set_tray_ok(outcome.is_ok());
                    page.set_tray_state(text.as_str().into());
                }
                if outcome.is_err() && open_on_failure {
                    desk::raise();
                }
            });
        });
    }

    /// The rows of the local network settings, drawn by the page.
    fn lan_rows(&self) -> Vec<LanRow> {
        use crate::lan::rows::{self, Kind};
        let secrets = crate::lan::access::Secrets::load(&crate::lan::access::secrets_path());
        rows::rows(&self.lan_prefs(), &secrets, true, &|id: &str| self.lan_state(id))
            .into_iter()
            .map(|r| LanRow {
                key: r.key.into(),
                kind: match r.kind {
                    Kind::Output => 11,
                    Kind::Switch => 1,
                    Kind::Choice => 2,
                    Kind::Text => 3,
                    Kind::Number => 4,
                    Kind::Secret => 5,
                    Kind::Action => 6,
                    Kind::Copy => 7,
                    Kind::Note => 8,
                },
                label: r.label.into(),
                tip: r.tip.into(),
                checked: r.checked,
                text: r.text.into(),
                choices: strings(r.choices),
                current: r.current,
                min: r.min,
                max: r.max,
                value: r.value,
                group: r.group.into(),
                advanced: r.advanced,
                state: r.state.into(),
                tone: r.tone.code(),
                detail: r.detail.into(),
                action: r.action.into(),
                action_text: r.action_text.into(),
            })
            .collect()
    }

    /// The settings of the outputs of the local network.
    fn lan_prefs(&self) -> crate::lan::LanPrefs {
        let mut lan = self.prefs.borrow().lan.clone();
        if self.lan_sample.get() {
            (lan.http_on, lan.rtsp_on, lan.ndi_on, lan.vban_send_on) = (true, true, true, true);
        }
        lan
    }

    /// What an output of the local network is doing.
    fn lan_state(&self, id: &str) -> crate::lan::State {
        use crate::lan::State;
        if !self.lan_sample.get() {
            return self.service.borrow().as_ref().map(|s| s.lan().state(id)).unwrap_or_default();
        }
        let running = State { running: true, ..State::default() };
        match id {
            "http" => State {
                address: "http://192.168.1.20:9174/listen".into(),
                who: tr!("Anyone on your network"),
                count: 3,
                ..running
            },
            "rtsp" => State {
                address: "rtsp://192.168.1.20:8554/mix".into(),
                who: tr!("Anyone on your network"),
                count: 1,
                ..running
            },
            "ndi" => {
                State { text: tr!("Looking for GStreamer and the NDI plugin"), starting: true, ..running }
            }
            "vban-send" => State {
                text: tr!("Type the address of the computer that receives the intercom"),
                ..State::default()
            },
            _ => State::default(),
        }
    }

    /// Brings the rows of the local network up to date without rebuilding the lines that did not change.
    fn refresh_lan(&self) {
        keep_lines(&self.lan_model, self.lan_rows());
    }

    /// The tabs of the Broadcast page that the windows show.
    fn broadcast_tabs(&self) -> Vec<i32> {
        self.windows
            .borrow()
            .iter()
            .filter_map(slint::Weak::upgrade)
            .filter(|ui| ui.get_page() == ui.global::<Pages>().get_broadcast())
            .map(|ui| ui.global::<crate::BroadcastPage>().get_tab())
            .collect()
    }

    /// Brings the line of what is on air up to date: the radio, then each output of the network
    /// that is on, with the mix it sends.
    fn show_on_air(&self) {
        use crate::lan::rows::{self, Tone};
        let registry = crate::softmix::shared();
        let mix_name = |id: u16| match id {
            0 => tr!("Main mix"),
            id => registry.get(id).map(|live| live.mix().name).unwrap_or_default(),
        };
        let mut items = Vec::new();
        let radio = radio_uses();
        if let Some(first) = radio.iter().find(|u| u.on) {
            items.push(crate::OnAirItem {
                key: "radio".into(),
                label: tr!("Radio").into(),
                detail: mix_name(first.mix).into(),
                tone: Tone::On.code(),
            });
        }
        let live = rows::on_air(&self.lan_prefs(), &|id: &str| self.lan_state(id));
        items.extend(live.into_iter().map(|live| {
            crate::OnAirItem {
                key: live.key.into(),
                label: live.name.into(),
                detail: match live.tone {
                    Tone::Problem => tr!("Problem"),
                    Tone::Starting => tr!("Starting"),
                    _ => mix_name(crate::softmix::chips::mix_of_set(&live.set)),
                }
                .into(),
                tone: live.tone.code(),
            }
        }));
        let now = items.iter().any(|item| item.tone == Tone::On.code());
        self.everywhere(|ui| ui.global::<crate::BroadcastPage>().set_on_air_now(now));
        keep_rows(&self.desk.on_air, items, |a, b| a.key == b.key);
        self.show_alert();
    }

    /// Stops the outputs whose mix went away, starts them again once it is back, and warns about the
    /// ones that do not run.
    fn watch_outputs(&self) {
        let lost = crate::lan::lost_outputs(&self.prefs.borrow().lan);
        let changed = self.service.borrow().as_ref().is_some_and(|s| s.lan().lost() != lost.as_slice());
        if changed {
            self.reconfigure();
        } else if let Some(service) = self.service.borrow_mut().as_mut() {
            service.try_lan_again(&self.prefs.borrow());
        }
        self.show_on_air();
    }

    /// The outputs that are on and do not run: a warning on the Broadcast page, and a notice the first
    /// time when another page is shown.
    fn show_alert(&self) {
        let failed = crate::lan::rows::failed(&self.lan_prefs(), &|id: &str| self.lan_state(id));
        let text = failed.iter().map(|f| f.text.as_str()).collect::<Vec<_>>().join("\n");
        let key = failed.first().map_or("", |f| f.key);
        self.everywhere(|ui| {
            let page = ui.global::<crate::BroadcastPage>();
            page.set_alert(text.as_str().into());
            page.set_alert_key(key.into());
        });
        let before = self.lan_alert.replace(text.clone());
        if before != text && !text.is_empty() && self.broadcast_tabs().is_empty() {
            let first = self.windows.borrow().iter().find_map(slint::Weak::upgrade);
            if let Some(ui) = first.and_then(|window| window::showing(&window)) {
                notify(&ui, ToastKind::Warning, &text);
            }
        }
    }

    /// The lines of the mixes made on this computer, as the page draws them.
    fn mix_lines(&self) -> Vec<LanRow> {
        use crate::softmix::rows;
        let advanced = self.prefs.borrow().advanced;
        rows::lines(crate::softmix::shared(), advanced, self.mix_listen.get())
            .into_iter()
            .map(|l| LanRow {
                key: l.key.into(),
                kind: l.kind.code(),
                label: l.label.into(),
                tip: l.tip.into(),
                checked: l.checked,
                text: l.text.into(),
                choices: strings(l.choices),
                current: l.current,
                min: l.min,
                max: l.max,
                value: l.value,
                ..LanRow::default()
            })
            .collect()
    }

    /// Brings the lines of the mixes up to date, replacing only the lines that changed when the
    /// page has the same shape (a meter, a level), so that a slider being dragged stays in hand.
    fn refresh_mix(&self) {
        keep_lines(&self.mix_model, self.mix_lines());
    }

    /// Whether a window shows the mixing desk.
    fn desk_shown(&self) -> bool {
        self.windows.borrow().iter().filter_map(slint::Weak::upgrade).any(|ui| {
            ui.get_page() == ui.global::<Pages>().get_broadcast()
                && ui.global::<crate::BroadcastPage>().get_tab() == 2
        })
    }

    /// Every few moments: listens to the mix being edited while the settings or the desk are on
    /// screen, and moves its meters.
    fn tick_mix(&self) {
        let on_page = self
            .windows
            .borrow()
            .iter()
            .filter_map(slint::Weak::upgrade)
            .any(|ui| ui.get_page() == ui.global::<Pages>().get_settings());
        let on_desk = self.desk_shown();
        let ticks = self.ticks.get().wrapping_add(1);
        self.ticks.set(ticks);
        if ticks.is_multiple_of(4) {
            self.watch_outputs();
            if self.broadcast_tabs().contains(&1) {
                self.refresh_lan();
            }
        }
        let registry = crate::softmix::shared();
        let wanted = if (on_page && self.mix_listen.get()) || on_desk { registry.selected() } else { None };
        self.mix_monitor.borrow_mut().follow(wanted);
        if on_page {
            self.refresh_mix();
        }
        self.follow_listener(on_desk);
        self.everywhere(show_radio_meter);
        if on_desk {
            self.show_desk();
        }
    }

    /// Keeps the "listen here" playback on the mix shown, and ends it when the desk is left.
    fn follow_listener(&self, on_desk: bool) {
        use crate::softmix::listen::Listener;
        let playing = self.desk_listen.borrow().as_ref().map(Listener::mix);
        let Some(playing) = playing else { return };
        let selected = crate::softmix::shared().selected();
        if on_desk && selected == Some(playing) {
            return;
        }
        *self.desk_listen.borrow_mut() = None;
        if let (true, Some(id)) = (on_desk, selected) {
            match Listener::start(id) {
                Ok(listener) => *self.desk_listen.borrow_mut() = Some(listener),
                Err(why) => *self.desk_error.borrow_mut() = why,
            }
        }
    }

    /// The outputs and the mix each one sends: the radio servers, then those of the local network.
    fn output_uses(&self) -> Vec<crate::softmix::chips::OutputUse> {
        let service = self.service.borrow();
        let running = |id: &str| service.as_ref().is_some_and(|s| s.lan().state(id).running);
        let mut all = radio_uses();
        all.extend(crate::softmix::chips::lan_uses(&self.prefs.borrow().lan, &running));
        all
    }

    /// Brings the mixing desk and the line of what is on air up to date in every window.
    fn show_desk(&self) {
        use crate::softmix::{chips, desk, presets};
        let registry = crate::softmix::shared();
        let uses = self.output_uses();
        let shown = desk::desk(registry, &uses);
        let list = registry.list();
        let saved: Vec<String> = registry
            .folder()
            .map(|dir| presets::load(&dir).into_iter().map(|m| m.name).collect())
            .unwrap_or_default();
        let mut others = vec![tr!("None")];
        others.extend(list.iter().map(|(_, name)| name.clone()));
        let other = self
            .desk_other
            .get()
            .and_then(|id| list.iter().position(|(i, _)| *i == id))
            .map_or(0, |p| p as i32 + 1);
        let line =
            chips::on_air_line(&uses, &|id| registry.get(id).map(|live| live.mix().name).unwrap_or_default());
        self.show_on_air();
        let keys = self.windows.borrow().iter().find_map(slint::Weak::upgrade).map(|ui| console_keys(&ui));
        let columns: Vec<crate::DeskStrip> = shown
            .columns
            .iter()
            .map(|c| {
                let own =
                    slint::Color::from_rgb_u8((c.colour >> 16) as u8, (c.colour >> 8) as u8, c.colour as u8);
                let (label, colour) = match keys.as_ref().and_then(|k| k.get(&c.name)) {
                    Some((label, colour)) => (label.clone(), colour.unwrap_or(own)),
                    None => (desk::initial(&c.name).into(), own),
                };
                crate::DeskStrip {
                    index: c.index as i32,
                    label,
                    name: c.name.as_str().into(),
                    colour,
                    in_mix: c.in_mix,
                    mute: c.mute,
                    level: c.level,
                    level_text: c.level_text.as_str().into(),
                    pan: c.pan,
                    trim: c.trim,
                    hpf: c.hpf,
                    low: c.low,
                    mid: c.mid,
                    high: c.high,
                    comp: c.comp,
                    meter: c.meter,
                }
            })
            .collect();
        let strips = &self.desk.strips;
        if strips.row_count() != columns.len() {
            strips.set_vec(columns);
        } else {
            for (i, column) in columns.into_iter().enumerate() {
                if strips.row_data(i).as_ref() != Some(&column) {
                    strips.set_row_data(i, column);
                }
            }
        }
        keep_strings(&self.desk.mixes, shown.names.clone());
        keep_strings(&self.desk.chips, shown.chips.clone());
        keep_strings(&self.desk.presets, saved);
        keep_strings(&self.desk.others, others);
        keep_strings(&self.desk.channels, shown.columns.iter().map(|c| c.name.clone()).collect());
        let listening = self.desk_listen.borrow().is_some();
        let error = self.desk_error.borrow().clone();
        self.everywhere(|ui| {
            let b = ui.global::<crate::BroadcastPage>();
            b.set_on_air(line.as_str().into());
            b.set_desk_current(shown.current);
            b.set_desk_name(shown.name.as_str().into());
            b.set_desk_can_add(shown.can_add);
            b.set_desk_stereo(shown.stereo);
            b.set_desk_limiter(shown.limiter);
            b.set_desk_offer(shown.offer);
            b.set_desk_master(shown.master);
            b.set_desk_master_text(shown.master_text.as_str().into());
            b.set_desk_delay(shown.delay);
            b.set_desk_meter(shown.meter);
            b.set_desk_other(other);
            b.set_desk_listening(listening);
            b.set_desk_error(error.as_str().into());
        });
    }

    /// A change of a line of the mixes made on this computer, or of the desk.
    fn mix_change(&self, key: &str, change: crate::lan::rows::Change) {
        use crate::lan::rows::Change;
        use crate::softmix::rows::{self, Outcome};
        use crate::softmix::{listen::Listener, presets};
        let registry = crate::softmix::shared();
        if key == "mix.listen" {
            if let Change::Switch(on) = change {
                self.mix_listen.set(on);
            }
            self.refresh_mix();
            return;
        }
        let done = match (key, &change) {
            ("desk.listen", Change::Switch(on)) => {
                *self.desk_listen.borrow_mut() = None;
                match (*on, registry.selected()) {
                    (true, Some(id)) => Listener::start(id).map(|l| {
                        *self.desk_listen.borrow_mut() = Some(l);
                        Outcome::Sound
                    }),
                    _ => Ok(Outcome::Sound),
                }
            }
            ("desk.other", Change::Choice(i)) => {
                let wanted = i.checked_sub(1).and_then(|n| registry.list().get(n).map(|(id, _)| *id));
                self.desk_other.set(wanted);
                Ok(Outcome::Sound)
            }
            ("desk.swap", Change::Press) => match (self.desk_other.get(), registry.selected()) {
                (Some(other), Some(shown)) if registry.get(other).is_some() => {
                    registry.select(other);
                    self.desk_other.set(Some(shown));
                    Ok(Outcome::Sound)
                }
                _ => Err(tr!("Choose another mix to compare with")),
            },
            ("preset.load", Change::Choice(i)) => (|| {
                let id = registry.selected().ok_or_else(|| tr!("Add a mix first"))?;
                let dir = registry.folder().ok_or_else(|| tr!("No preset can be kept without a console"))?;
                let preset = presets::load(&dir).into_iter().nth(*i).ok_or_else(|| tr!("Not a choice"))?;
                registry.edit(id, |m| presets::apply(&preset, m)).map(|()| Outcome::Sound)
            })(),
            ("preset.save", Change::Text(name)) => (|| {
                let id = registry.selected().ok_or_else(|| tr!("Add a mix first"))?;
                let mix = registry.get(id).ok_or_else(|| tr!("Add a mix first"))?.mix();
                let dir = registry.folder().ok_or_else(|| tr!("No preset can be kept without a console"))?;
                presets::save(&dir, name, &mix).map(|()| Outcome::Sound)
            })(),
            _ => rows::change(registry, &rows::console_sources, key, change),
        };
        match done {
            Ok(Outcome::Sound) => {
                *self.lan_error.borrow_mut() = Default::default();
                self.desk_error.borrow_mut().clear();
                self.refresh_mix();
                self.show_desk();
            }
            Ok(Outcome::Lists) => {
                *self.lan_error.borrow_mut() = Default::default();
                self.desk_error.borrow_mut().clear();
                self.reconfigure();
                self.show();
                self.show_desk();
            }
            Err(why) => {
                *self.desk_error.borrow_mut() = why.clone();
                *self.lan_error.borrow_mut() = (key.to_string(), why);
                self.show();
                self.show_desk();
            }
        }
    }

    /// Fills the page from the preferences and the state of what they control.
    pub fn show(&self) {
        let prefs = self.prefs.borrow().clone();
        let running = self.service.borrow().as_ref().map_or((false, false), Service::running);
        let warnings = self.service.borrow().as_ref().map(|s| s.warnings.join("\n")).unwrap_or_default();
        let remote = self.service.borrow().as_ref().map(|s| (s.remote_running(), s.pairing().clone()));
        let (remote_code, remote_devices) = match &remote {
            Some((_, pairing)) if prefs.remote_enabled => (pairing.code(), pairing.device_count()),
            _ => (String::new(), 0),
        };
        let dock_state = self.service.borrow().as_ref().map(|s| (s.dock_running(), s.dock_error().cloned()));
        let dock_running = dock_state.as_ref().is_some_and(|d| d.0);
        let dock_error = match dock_state.and_then(|d| d.1) {
            Some(e) if e.in_use => {
                tr!("The port {port} is already in use. Choose another port.", port = e.port)
            }
            Some(e) => tr!("The dock could not start: {error}", error = e.detail),
            None => String::new(),
        };
        let remote_address = if prefs.remote_enabled {
            remote::lan_address(prefs.remote_port)
                .map(|address| tr!("On the phone, open {address}", address = address))
                .unwrap_or_default()
        } else {
            String::new()
        };
        let deleted = self.deleted.borrow().as_ref().map(|(_, b)| binding_name(b)).unwrap_or_default();
        let midi_state = if !prefs.midi_enabled {
            String::new()
        } else if prefs.midi_bindings.is_empty() {
            tr!("No binding to run yet")
        } else if midi::any_device() {
            tr!("Listening to the console")
        } else {
            tr!("Waiting for the console's MIDI port")
        };
        self.refresh_lan();
        self.refresh_mix();
        self.show_desk();
        let (lan_error_key, lan_error) = self.lan_error.borrow().clone();
        let keys = shortcuts_text();
        self.everywhere(|ui| {
            let page = ui.global::<PrefsPage>();
            page.set_theme(theme_index(ui));
            page.set_size(zoom::index(zoom::percent(ui)));
            page.set_contrast(theme::contrast_of(ui).index());
            page.set_language(language::index(&self.language.borrow()));
            page.set_auto_backup(prefs.auto_backup);
            page.set_backups_kept(prefs.backups_kept as i32);
            page.set_keep_background(prefs.keep_in_background);
            page.set_start_hidden(prefs.start_hidden);
            page.set_autostart(background::autostart_enabled());
            page.set_notify_lost(prefs.notify_lost);
            page.set_notify_full(prefs.notify_full);
            page.set_notify_ended(prefs.notify_ended);
            page.set_notify_copied(prefs.notify_copied);
            page.set_notify_back(prefs.notify_back);
            page.set_notify_ok(desktop::notifications_available() == Some(true));
            page.set_notify_note(desktop::notifications_note().into());
            page.set_keys_portal(keys.keys_portal);
            page.set_keys_own(keys.own);
            page.set_keys_ok(keys.ok);
            page.set_keys_state(keys.state.as_str().into());
            page.set_keys_note(keys.note.as_str().into());
            page.set_shortcuts(ModelRc::new(VecModel::from(keys.rows.clone())));
            page.set_shortcut_names(strings(keys.rows.iter().map(|row| row.name.to_string())));
            page.set_ws_enabled(prefs.websocket_enabled);
            page.set_ws_running(running.0);
            page.set_ws_port(i32::from(prefs.websocket_port));
            page.set_listen(prefs.bridge_listen.as_str().into());
            page.set_listen_exposed(exposes_network(&prefs.bridge_listen));
            page.set_origins(strings(prefs.websocket_origins.iter().cloned()));
            page.set_remote_enabled(prefs.remote_enabled);
            page.set_remote_running(remote.as_ref().is_some_and(|r| r.0));
            page.set_remote_port(i32::from(prefs.remote_port));
            page.set_remote_code(remote_code.as_str().into());
            page.set_remote_address(remote_address.as_str().into());
            page.set_remote_has_devices(remote_devices > 0);
            page.set_dock_enabled(prefs.obs_dock_enabled);
            page.set_dock_running(prefs.obs_dock_enabled && dock_running);
            page.set_dock_port(i32::from(prefs.obs_dock_port));
            page.set_dock_address(
                if prefs.obs_dock_enabled && dock_running {
                    dock::shown_address(prefs.obs_dock_port)
                } else {
                    String::new()
                }
                .into(),
            );
            page.set_dock_error(dock_error.as_str().into());
            page.set_dock_in_browser(crate::platform::obs_hides_its_docks());
            page.set_lan_rows(ModelRc::from(self.lan_model.clone()));
            page.set_mix_rows(ModelRc::from(self.mix_model.clone()));
            page.set_lan_error_key(lan_error_key.as_str().into());
            page.set_lan_error(lan_error.as_str().into());
            page.set_remote_devices(
                match remote_devices {
                    0 => tr!("No paired device"),
                    n => trn!("{n} paired device", "{n} paired devices", n),
                }
                .into(),
            );
            page.set_osc_enabled(prefs.osc_enabled);
            page.set_osc_running(running.1);
            page.set_osc_port(i32::from(prefs.osc_port));
            page.set_osc_feedback(prefs.osc_feedback.as_str().into());
            page.set_obs_address(prefs.obs_address.as_str().into());
            page.set_obs_password_set(obs::password_path().is_file());
            page.set_bridge_warning(warnings.as_str().into());
            page.set_midi_enabled(prefs.midi_enabled);
            page.set_midi_state(midi_state.as_str().into());
            page.set_bindings(ModelRc::new(VecModel::from(Self::bindings_rows(&prefs, ui))));
            page.set_deleted_binding(deleted.as_str().into());
            page.set_physical_level(prefs.physical_level);
            let test = ui.global::<UnderTest>();
            let on = prefs.capabilities();
            ui.set_physical_level(on.has(Capability::PhysicalLevel));
            test.set_restore(on.has(Capability::Restore));
            test.set_board_import(on.has(Capability::BoardImport));
            test.set_unused_files(on.has(Capability::UnusedFiles));
            test.set_voice_effects(on.has(Capability::VoiceEffects));
            test.set_clock_display(on.has(Capability::ClockDisplay));
        });
        pad_link::show_everywhere(self);
        self.render_update();
    }

    /// The bindings, with the names given to the channels of the console that this window shows.
    fn bindings_rows(prefs: &Preferences, ui: &Component) -> Vec<BindingRow> {
        let given = given_names(ui);
        let name_of = |n: i32| usize::try_from(n - 1).ok().and_then(|i| given.get(i).cloned().flatten());
        prefs
            .midi_bindings
            .iter()
            .map(|b| BindingRow {
                name: b.name.as_str().into(),
                trigger: trigger_summary(&b.trigger).into(),
                action: action_summary_named(&b.action, &name_of).into(),
            })
            .collect()
    }
}

/// The names the person gave to the channels of the console shown, the physical faders first.
fn given_names(ui: &Component) -> Vec<Option<String>> {
    let named = |s: crate::Strip| s.given.then(|| s.name.to_string());
    let mut all: Vec<Option<String>> = ui.get_physical_strips().iter().map(named).collect();
    all.extend(ui.get_virtual_strips().iter().map(named));
    all
}

impl Panel {
    fn with_ui(&self, f: impl FnOnce(&AppWindow)) {
        if let Some(ui) = self.ui() {
            f(&ui);
        }
    }

    fn with_ui_value<T>(&self, f: impl FnOnce(&AppWindow) -> T) -> Option<T> {
        self.ui().map(|ui| f(&ui))
    }

    /// The window, with the console it shows now.
    fn ui(&self) -> Option<AppWindow> {
        window::showing(&self.window.upgrade()?)
    }

    fn save(&self) {
        if let Err(e) = self.write() {
            self.with_ui(|ui| {
                notify(ui, ToastKind::Warning, tr!("The settings could not be saved: {error}", error = e))
            });
        }
    }

    fn load_draft(&self, draft: &Draft, custom: bool) {
        self.with_ui(|ui| {
            let page = ui.global::<PrefsPage>();
            page.set_e_name(draft.name.as_str().into());
            page.set_e_kind(super::midi_bindings::kind_index(draft.kind));
            page.set_e_number(draft.number);
            page.set_e_channel(draft.channel);
            page.set_e_value_any(draft.value.is_none());
            page.set_e_value(draft.value.unwrap_or(127));
            page.set_e_action(if custom { -1 } else { draft.action.index() });
            page.set_e_p1(draft.params[0]);
            page.set_e_p2(draft.params[1]);
            page.set_e_program(draft.program.as_str().into());
            page.set_e_args(draft.args.as_str().into());
            page.set_e_custom(custom);
            let from_pad =
                self.editor.borrow().original.as_ref().is_some_and(|b| classify(&b.action).0.from_pad());
            page.set_e_from_pad(from_pad);
            page.set_e_error(SharedString::new());
            self.set_labels(&page, draft.action);
        });
    }

    fn set_labels(&self, page: &PrefsPage, action: ActionKind) {
        let labels = action.parameters();
        page.set_e_p1_label(labels.first().copied().unwrap_or_default().into());
        page.set_e_p2_label(labels.get(1).copied().unwrap_or_default().into());
    }

    fn read_draft(&self, ui: &AppWindow) -> Draft {
        let page = ui.global::<PrefsPage>();
        let action = ActionKind::from_index(page.get_e_action());
        Draft {
            name: page.get_e_name().to_string(),
            kind: usize::try_from(page.get_e_kind())
                .ok()
                .and_then(|i| KINDS.get(i))
                .copied()
                .unwrap_or(Kind::NoteOn),
            number: page.get_e_number(),
            channel: page.get_e_channel(),
            value: if page.get_e_value_any() || page.get_e_kind() == 3 {
                None
            } else {
                Some(page.get_e_value())
            },
            action: action.unwrap_or(ActionKind::Custom),
            params: [page.get_e_p1(), page.get_e_p2()],
            program: page.get_e_program().to_string(),
            args: page.get_e_args().to_string(),
            scene: String::new(),
        }
    }

    fn stop_learning(&self) {
        if let Some(learning) = self.learning.borrow_mut().take() {
            learning.stop.store(true, Ordering::Relaxed);
            drop(learning.timer);
            self.with_ui(|ui| ui.global::<PrefsPage>().set_learning(false));
            self.reconfigure();
        }
    }

    fn start_learning(&self) {
        if self.learning.borrow().is_some() {
            return;
        }
        let session = self.ui().map(|ui| ui.session());
        let owner = session.as_ref().and_then(|s| s.seat()?.owner());
        let from = session.as_ref().and_then(|s| s.seat()?.key());
        let Some(path) = midi::find_device(owner.as_ref()) else {
            self.with_ui(|ui| {
                ui.global::<PrefsPage>()
                    .set_e_error(tr!("The console's MIDI port was not found. Is it plugged in?").into());
            });
            return;
        };
        if let Some(service) = self.service.borrow_mut().as_mut() {
            service.pause_midi();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let slot: Arc<Mutex<Option<Message>>> = Arc::default();
        let (flag, found) = (stop.clone(), slot.clone());
        std::thread::spawn(move || {
            let _ = midi::read_messages(&path, &flag, |message| {
                let pad = matches!(message.kind, Kind::NoteOn | Kind::ControlChange | Kind::ProgramChange);
                if pad && let Ok(mut slot) = found.lock() {
                    slot.get_or_insert(message);
                }
            });
        });
        let timer = slint::Timer::default();
        let (shared, window) = (Rc::downgrade(&self.shared), self.window.clone());
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
            let Some(shared) = shared.upgrade() else { return };
            let this = Panel { shared, window: window.clone() };
            let (message, late) = {
                let learning = this.learning.borrow();
                let Some(l) = learning.as_ref() else { return };
                (l.slot.lock().ok().and_then(|s| *s), l.since.elapsed() > LEARN_TIMEOUT)
            };
            if let Some(message) = message {
                if let Some(ui) = this.ui() {
                    let mut draft = this.read_draft(&ui);
                    draft.learn(&message);
                    if let Some(b) = this.editor.borrow_mut().original.as_mut()
                        && b.source.is_some()
                    {
                        b.source = from.map(|key| key.to_hex());
                    }
                    let custom = ui.global::<PrefsPage>().get_e_custom();
                    this.load_draft(&draft, custom);
                }
                this.stop_learning();
            } else if late {
                this.stop_learning();
                this.with_ui(|ui| {
                    ui.global::<PrefsPage>().set_e_error(
                        tr!("Nothing was received. Set a pad of the console to send a MIDI note, then try again.")
                            .into(),
                    );
                });
            }
        });
        *self.learning.borrow_mut() = Some(Learning { stop, slot, since: Instant::now(), timer });
        self.with_ui(|ui| {
            let page = ui.global::<PrefsPage>();
            page.set_learning(true);
            page.set_e_error(SharedString::new());
        });
    }

    fn open_editor(&self, index: Option<usize>) {
        let original = index.and_then(|i| self.prefs.borrow().midi_bindings.get(i).cloned());
        let draft = original.as_ref().map(Draft::of).unwrap_or_default();
        let custom = draft.action == ActionKind::Custom || draft.action.from_pad();
        *self.editor.borrow_mut() = Editor { index, original };
        self.load_draft(&draft, custom);
        self.with_ui(|ui| {
            let page = ui.global::<PrefsPage>();
            page.set_editing_new(index.is_none());
            page.set_editing(true);
        });
    }

    fn save_binding(&self) {
        let Some(ui) = self.ui() else { return };
        let draft = self.read_draft(&ui);
        let (index, original) = {
            let editor = self.editor.borrow();
            (editor.index, editor.original.clone())
        };
        match draft.build(original.as_ref()) {
            Err(why) => ui.global::<PrefsPage>().set_e_error(why.into()),
            Ok(binding) => {
                {
                    let mut prefs = self.prefs.borrow_mut();
                    match index.filter(|i| *i < prefs.midi_bindings.len()) {
                        Some(i) => prefs.midi_bindings[i] = binding,
                        None => prefs.midi_bindings.push(binding),
                    }
                }
                self.save();
                self.close_editor();
                self.reconfigure();
            }
        }
    }

    fn close_editor(&self) {
        self.stop_learning();
        self.with_ui(|ui| ui.global::<PrefsPage>().set_editing(false));
    }

    fn delete_binding(&self, index: usize) {
        let removed = {
            let mut prefs = self.prefs.borrow_mut();
            (index < prefs.midi_bindings.len()).then(|| prefs.midi_bindings.remove(index))
        };
        if let Some(binding) = removed {
            *self.deleted.borrow_mut() = Some((index, binding));
            self.save();
            self.reconfigure();
        }
    }

    fn undo_delete(&self) {
        let restored = self.deleted.borrow_mut().take();
        if let Some((index, binding)) = restored {
            {
                let mut prefs = self.prefs.borrow_mut();
                let at = index.min(prefs.midi_bindings.len());
                prefs.midi_bindings.insert(at, binding);
            }
            self.save();
            self.reconfigure();
        }
    }

    fn change(&self, edit: impl FnOnce(&mut Preferences)) {
        edit(&mut self.prefs.borrow_mut());
        self.save();
        self.reconfigure();
    }

    /// A change of a row of the local network settings: checked, kept, applied. A refused value
    /// is said under its row and nothing changes.
    fn lan_change(&self, key: &str, change: crate::lan::rows::Change) {
        if key.starts_with("mix.") || key.starts_with("desk.") || key.starts_with("preset.") {
            return self.mix_change(key, change);
        }
        if key == "rtp.sdp.save" {
            return self.save_sdp();
        }
        let mut prefs = self.prefs.borrow().clone();
        let path = crate::lan::access::secrets_path();
        let mut secrets = crate::lan::access::Secrets::load(&path);
        match crate::lan::rows::change(&mut prefs.lan, &mut secrets, key, change) {
            Ok(secrets_changed) => {
                *self.lan_error.borrow_mut() = Default::default();
                if secrets_changed && let Err(e) = secrets.save(&path) {
                    self.bad_input(&tr!("The keys could not be saved: {error}", error = e));
                    self.show();
                    return;
                }
                let lan = prefs.lan;
                self.change(|p| p.lan = lan);
            }
            Err(why) => {
                *self.lan_error.borrow_mut() = (key.to_string(), why);
                self.show();
            }
        }
    }

    /// Writes the description of the RTP stream into the Downloads folder, for players that cannot
    /// read it from the network, and says where it went.
    fn save_sdp(&self) {
        let sdp = self.service.borrow().as_ref().and_then(|s| s.lan().sdp());
        let result = match (sdp, crate::paths::downloads_dir()) {
            (None, _) => Err(tr!("The low-latency stream is not running")),
            (_, None) => Err(tr!("The Downloads folder was not found")),
            (Some(sdp), Some(dir)) => crate::lan::rtp::save_sdp(&dir, &sdp),
        };
        match result {
            Ok(file) => {
                let text = tr!("Saved as {file}", file = file.display());
                self.with_ui(|ui| notify(ui, ToastKind::Success, text.clone()));
            }
            Err(why) => self.bad_input(&why),
        }
    }

    /// The keys heard for the shortcut of row `row`, which the person was recording.
    fn record_key(&self, row: i32, text: &str, ctrl: bool, alt: bool, shift: bool, meta: bool) {
        let Some(chord) = Chord::from_event(text, Modifiers { ctrl, alt, shift, meta }) else { return };
        if !chord.is_global_safe() {
            self.bad_input(&tr!(
                "{keys} would take a key from every program: add Ctrl, Alt or Super",
                keys = chord.shown()
            ));
            return;
        }
        self.set_key(row, Some(chord.text()));
    }

    /// Keeps the keys of the shortcut of row `row`, or none, and registers the shortcuts again.
    fn set_key(&self, row: i32, keys: Option<String>) {
        let Some(action) = usize::try_from(row).ok().and_then(|i| Action::all().get(i).copied()) else {
            return;
        };
        self.everywhere(|ui| ui.global::<PrefsPage>().set_shortcut_recording(-1));
        let taken = keys.as_ref().and_then(|text| {
            let prefs = self.prefs.borrow();
            let (id, _) =
                prefs.shortcut_keys.iter().find(|(id, other)| *other == text && **id != action.id())?;
            Action::from_id(id)
        });
        if let Some(other) = taken {
            let text = keys.unwrap_or_default();
            self.bad_input(&tr!(
                "{keys} already belongs to {action}",
                keys = Chord::parse(&text).map(|chord| chord.shown()).unwrap_or(text),
                action = other.name()
            ));
            return;
        }
        self.change(|p| match keys {
            Some(text) => {
                p.shortcut_keys.insert(action.id(), text);
            }
            None => {
                p.shortcut_keys.remove(&action.id());
            }
        });
    }

    fn bad_input(&self, text: &str) {
        self.with_ui(|ui| notify(ui, ToastKind::Warning, text));
    }
}

fn binding_name(b: &Binding) -> String {
    if b.name.is_empty() { action_summary(&b.action) } else { b.name.clone() }
}

/// The settings kept in `path`, and the bridges they turn on and off. Connect the page of each
/// window with [`wire`].
pub fn open(path: PathBuf, service: Rc<RefCell<Option<Service>>>) -> Rc<Shared> {
    let prefs = Preferences::load(&path);
    let shared = Rc::new(Shared {
        language: RefCell::new(prefs.language.clone()),
        path,
        keep: Cell::new(prefs.keep_in_background),
        prefs: RefCell::new(prefs),
        service,
        tray: Tray::default(),
        editor: RefCell::default(),
        deleted: RefCell::default(),
        learning: RefCell::default(),
        windows: RefCell::default(),
        update: updates::State::new(),
        lan_error: RefCell::default(),
        lan_alert: RefCell::default(),
        mix_model: Rc::new(VecModel::default()),
        lan_model: Rc::new(VecModel::default()),
        ticks: Cell::new(0),
        lan_sample: Cell::new(false),
        mix_timer: slint::Timer::default(),
        mix_listen: Cell::new(true),
        mix_monitor: RefCell::default(),
        desk: DeskModels::default(),
        desk_listen: RefCell::default(),
        desk_other: Cell::new(None),
        desk_error: RefCell::default(),
    });
    CURRENT.with(|current| *current.borrow_mut() = Rc::downgrade(&shared));
    shared
}

thread_local! {
    static CURRENT: RefCell<std::rc::Weak<Shared>> = const { RefCell::new(std::rc::Weak::new()) };
}

/// Runs `f` with the settings of the application. Only on the interface thread; `None` while they
/// are not open.
fn with_current<R>(f: impl FnOnce(&Shared) -> R) -> Option<R> {
    let shared = CURRENT.with(|current| current.borrow().upgrade())?;
    Some(f(&shared))
}

/// The sharing on the local network, for the automation interface. Only on the interface thread.
pub fn lan_report(access: crate::api::exec::Access) -> Option<crate::api::types::LanInfo> {
    with_current(|shared| {
        let prefs = shared.prefs.borrow();
        let service = shared.service.borrow();
        let state = |id: &str| service.as_ref().map(|s| s.lan().state(id)).unwrap_or_default();
        crate::api::broadcast::lan_info(&prefs.lan, &state, access)
    })
}

/// Turns the output `name` on or off as its switch in the settings does, for the automation
/// interface, and says what it does then. Only on the interface thread.
pub fn lan_switch(
    name: &str,
    on: bool,
    access: crate::api::exec::Access,
) -> Option<Result<crate::api::types::LanOutputInfo, crate::api::ApiError>> {
    use crate::api::{ApiError, ErrorCode};
    with_current(|shared| {
        let key = crate::api::broadcast::lan_switch_key(name).ok_or_else(|| {
            ApiError::new(ErrorCode::InvalidParams, format!("no output is called \"{name}\""))
        })?;
        shared.lan_switch_from_api(key, on).map_err(|why| ApiError::new(ErrorCode::Failed, why))?;
        let prefs = shared.prefs.borrow();
        let service = shared.service.borrow();
        let state = |id: &str| service.as_ref().map(|s| s.lan().state(id)).unwrap_or_default();
        crate::api::broadcast::lan_info(&prefs.lan, &state, access)
            .outputs
            .into_iter()
            .find(|o| o.name == name)
            .ok_or_else(|| ApiError::new(ErrorCode::Internal, "the output is not listed"))
    })
}

/// Connects what the settings of the application answer in the globals of a console: the desk
/// silences them when another console comes in the window, and connects them again here.
pub fn connect_console(ui: &AppWindow, shared: &Rc<Shared>) {
    let component: &Component = ui;
    wire_console(ui, &Panel { shared: shared.clone(), window: component.as_weak() });
}

fn wire_console(ui: &AppWindow, panel: &Panel) {
    pad_link::wire(ui, panel);
    updates::wire(ui, panel);
    wire_desk(ui, panel);
    let s = panel.clone();
    ui.global::<GuidePage>().on_seen(move || {
        if !s.prefs.borrow().guide_seen {
            s.prefs.borrow_mut().guide_seen = true;
            s.save();
        }
    });
}

/// The mixing desk of the Broadcast page, whose callbacks are silenced when another console comes in
/// the window.
fn wire_desk(ui: &AppWindow, panel: &Panel) {
    use crate::lan::rows::Change;
    let desk = ui.global::<crate::BroadcastPage>();
    let s = panel.clone();
    desk.on_desk_switched(move |key, on| s.lan_change(key.as_str(), Change::Switch(on)));
    let s = panel.clone();
    desk.on_desk_chosen(move |key, i| {
        s.lan_change(key.as_str(), Change::Choice(usize::try_from(i).unwrap_or(0)))
    });
    let s = panel.clone();
    desk.on_desk_texted(move |key, text| s.lan_change(key.as_str(), Change::Text(text.to_string())));
    let s = panel.clone();
    desk.on_desk_numbered(move |key, n| s.lan_change(key.as_str(), Change::Number(i64::from(n))));
    let s = panel.clone();
    desk.on_desk_pressed(move |key| s.lan_change(key.as_str(), Change::Press));
}

/// Connects the page of one window, once for as long as the window exists.
pub fn wire(ui: &AppWindow, shared: &Rc<Shared>) {
    let component: &Component = ui;
    shared.windows.borrow_mut().push(component.as_weak());
    let shared = Panel { shared: shared.clone(), window: component.as_weak() };
    let page = ui.global::<PrefsPage>();
    texts(component);
    page.set_socket_path(crate::api::socket::socket_path(&[]).to_string_lossy().as_ref().into());
    page.set_version(env!("CARGO_PKG_VERSION").into());
    page.set_repository(repository().into());
    page.set_notices(paths::notices().map(|f| f.display().to_string()).unwrap_or_default().into());
    show_protection(ui, None, None);
    shared.show();
    if !shared.mix_timer.running() {
        let weak = Rc::downgrade(&shared.shared);
        shared.mix_timer.start(slint::TimerMode::Repeated, Duration::from_millis(250), move || {
            if let Some(s) = weak.upgrade() {
                s.tick_mix();
            }
        });
    }
    wire_console(ui, &shared);
    page.set_tray_ok(false);

    let s = shared.clone();
    page.on_theme_selected(move |i| {
        let choice = theme::Choice::from_index(i);
        s.with_ui(|ui| theme::apply(ui, choice));
        crate::desk::with(|desk| desk.set_theme(choice));
        s.change(|p| p.theme = choice.saved().to_string());
    });
    let s = shared.clone();
    page.on_contrast_selected(move |i| {
        let choice = theme::Contrast::from_index(i);
        s.with_ui(|ui| theme::apply_contrast(ui, choice));
        crate::desk::with(|desk| desk.set_contrast(choice));
        s.change(|p| p.contrast = choice.saved().to_string());
        s.show();
    });
    let s = shared.clone();
    page.on_size_selected(move |i| {
        let percent = zoom::from_index(i);
        crate::desk::with(|desk| desk.set_size(percent));
        s.change(|p| p.size = percent);
        s.show();
    });
    let s = shared.clone();
    page.on_size_step(move |direction| {
        let percent = zoom::step(s.with_ui_value(|ui| zoom::percent(ui)).unwrap_or(zoom::DEFAULT), direction);
        crate::desk::with(|desk| desk.set_size(percent));
        s.change(|p| p.size = percent);
        s.show();
    });
    let s = shared.clone();
    page.on_language_selected(move |i| {
        let word = language::saved(i);
        s.language.replace(word.to_string());
        crate::desk::with(|desk| desk.set_language(word));
        s.change(|p| p.language = word.to_string());
    });
    let s = shared.clone();
    page.on_auto_backup_toggled(move |on| s.change(|p| p.auto_backup = on));
    let s = shared.clone();
    page.on_backups_kept_changed(move |n| {
        s.change(|p| p.backups_kept = u32::try_from(n.max(1)).unwrap_or(1))
    });
    page.on_open_folder(|i| {
        if let Some((_, dir)) = usize::try_from(i).ok().and_then(|i| folder_list().into_iter().nth(i))
            && let Err(e) = paths::open_folder(&dir)
        {
            eprintln!("could not open {}: {e}", dir.display());
        }
    });

    let s = shared.clone();
    page.on_keep_toggled(move |on| {
        s.keep.set(on);
        s.change(|p| p.keep_in_background = on);
        if on {
            s.start_tray(false);
        } else {
            s.tray.stop();
            s.everywhere(|ui| {
                let page = ui.global::<PrefsPage>();
                page.set_tray_ok(false);
                page.set_tray_state(SharedString::new());
            });
        }
    });
    let s = shared.clone();
    page.on_hidden_toggled(move |on| s.change(|p| p.start_hidden = on));
    let s = shared.clone();
    page.on_notify_toggled(move |which, on| {
        s.change(|p| match which {
            0 => p.notify_lost = on,
            1 => p.notify_full = on,
            2 => p.notify_ended = on,
            3 => p.notify_copied = on,
            _ => p.notify_back = on,
        });
    });
    page.on_keys_choose(desktop::choose_keys);
    let s = shared.clone();
    page.on_shortcut_key_recorded(move |row, text, ctrl, alt, shift, meta| {
        s.record_key(row, &text, ctrl, alt, shift, meta)
    });
    let s = shared.clone();
    page.on_shortcut_key_clear(move |row| s.set_key(row, None));
    let s = shared.clone();
    page.on_autostart_toggled(move |on| {
        if let Err(e) = background::set_autostart(on) {
            s.with_ui(|ui| {
                notify(
                    ui,
                    ToastKind::Error,
                    tr!("Starting at login could not be changed: {error}", error = e),
                )
            });
        }
        s.show();
    });

    let s = shared.clone();
    page.on_ws_toggled(move |on| s.change(|p| p.websocket_enabled = on));
    let s = shared.clone();
    page.on_ws_port_changed(move |n| s.change(|p| p.websocket_port = u16::try_from(n).unwrap_or(9171)));
    {
        use crate::lan::rows::Change;
        let s = shared.clone();
        page.on_lan_switched(move |key, on| s.lan_change(key.as_str(), Change::Switch(on)));
        let s = shared.clone();
        page.on_lan_chosen(move |key, i| {
            s.lan_change(key.as_str(), Change::Choice(usize::try_from(i).unwrap_or(0)))
        });
        let s = shared.clone();
        page.on_lan_texted(move |key, text| s.lan_change(key.as_str(), Change::Text(text.to_string())));
        let s = shared.clone();
        page.on_lan_numbered(move |key, n| s.lan_change(key.as_str(), Change::Number(i64::from(n))));
        let s = shared.clone();
        page.on_lan_pressed(move |key| s.lan_change(key.as_str(), Change::Press));
        let desk = ui.global::<crate::BroadcastPage>();
        desk.set_desk_strips(ModelRc::from(shared.desk.strips.clone()));
        desk.set_desk_mixes(ModelRc::from(shared.desk.mixes.clone()));
        desk.set_desk_chips(ModelRc::from(shared.desk.chips.clone()));
        desk.set_desk_presets(ModelRc::from(shared.desk.presets.clone()));
        desk.set_desk_others(ModelRc::from(shared.desk.others.clone()));
        desk.set_desk_channels(ModelRc::from(shared.desk.channels.clone()));
        desk.set_on_air_items(ModelRc::from(shared.desk.on_air.clone()));
    }
    let s = shared.clone();
    page.on_remote_toggled(move |on| s.change(|p| p.remote_enabled = on));
    let s = shared.clone();
    page.on_remote_port_changed(move |n| {
        s.change(|p| p.remote_port = u16::try_from(n).unwrap_or(remote::DEFAULT_PORT))
    });
    let s = shared.clone();
    page.on_remote_new_code(move || {
        if let Some(service) = s.service.borrow().as_ref() {
            service.pairing().new_code();
        }
        s.show();
    });
    let s = shared.clone();
    page.on_remote_forget(move || {
        let forgotten = s.service.borrow().as_ref().map(|service| service.pairing().forget_all());
        match forgotten {
            Some(Err(e)) => s.with_ui(|ui| {
                notify(
                    ui,
                    ToastKind::Error,
                    tr!("The paired devices could not be forgotten: {error}", error = e),
                )
            }),
            _ => s.with_ui(|ui| notify(ui, ToastKind::Success, tr!("Paired devices forgotten."))),
        }
        s.show();
    });
    let s = shared.clone();
    page.on_dock_toggled(move |on| s.change(|p| p.obs_dock_enabled = on));
    let s = shared.clone();
    page.on_dock_port_changed(move |n| {
        s.change(|p| p.obs_dock_port = u16::try_from(n).unwrap_or(dock::DEFAULT_PORT))
    });
    let s = shared.clone();
    page.on_dock_wanted(move || {
        let port = s.prefs.borrow().obs_dock_port;
        let address = s
            .service
            .borrow()
            .as_ref()
            .and_then(|service| service.dock().map(|d| dock::full_address(port, &d.secret())))
            .unwrap_or_default();
        s.with_ui(|ui| ui.global::<PrefsPage>().set_dock_copy(address.into()));
    });
    let s = shared.clone();
    page.on_dock_forget(move || s.with_ui(|ui| ui.global::<PrefsPage>().set_dock_copy(SharedString::new())));
    let s = shared.clone();
    page.on_dock_new_address(move || {
        let renewed = s.service.borrow().as_ref().and_then(|service| service.dock().map(|d| d.renew()));
        match renewed {
            Some(Err(e)) => s.with_ui(|ui| {
                notify(ui, ToastKind::Error, tr!("The address could not be replaced: {error}", error = e))
            }),
            Some(Ok(_)) => s.with_ui(|ui| {
                notify(
                    ui,
                    ToastKind::Success,
                    tr!("New address made. Copy it and paste it again in OBS: the docks that were open are cut."),
                )
            }),
            None => {}
        }
        s.show();
    });
    let s = shared.clone();
    page.on_osc_toggled(move |on| s.change(|p| p.osc_enabled = on));
    let s = shared.clone();
    page.on_osc_port_changed(move |n| s.change(|p| p.osc_port = u16::try_from(n).unwrap_or(9172)));
    let s = shared.clone();
    page.on_osc_feedback_applied(move |text| s.change(|p| p.osc_feedback = text.trim().to_string()));
    let s = shared.clone();
    page.on_obs_address_applied(move |text| s.change(|p| p.obs_address = text.trim().to_string()));
    let s = shared.clone();
    page.on_obs_password_applied(move |text| match obs::save_password(text.trim()) {
        Err(e) => s.with_ui(|ui| {
            notify(ui, ToastKind::Error, tr!("The password could not be saved: {error}", error = e))
        }),
        Ok(()) => {
            s.reconfigure();
            s.with_ui(|ui| {
                ui.global::<PrefsPage>().set_obs_password_set(obs::password_path().is_file());
            });
        }
    });
    let s = shared.clone();
    page.on_listen_applied(move |text| {
        let text = text.trim().to_string();
        if text.parse::<IpAddr>().is_err() {
            s.bad_input(&tr!(
                "\"{text}\" is not an IP address. Use 127.0.0.1 for this computer only.",
                text = text
            ));
            return;
        }
        s.change(|p| p.bridge_listen = text);
    });
    let s = shared.clone();
    page.on_origin_added(move |text| match clean_origin(&text) {
        Err(why) => s.bad_input(&why),
        Ok(origin) => s.change(|p| {
            if !p.websocket_origins.contains(&origin) {
                p.websocket_origins.push(origin);
            }
        }),
    });
    let s = shared.clone();
    page.on_origin_removed(move |i| {
        s.change(|p| {
            if let Ok(i) = usize::try_from(i)
                && i < p.websocket_origins.len()
            {
                p.websocket_origins.remove(i);
            }
        });
    });

    let s = shared.clone();
    page.on_token_wanted(move || {
        let text = token::load_or_create(&token::path()).unwrap_or_default();
        s.with_ui(|ui| ui.global::<PrefsPage>().set_token(text.into()));
    });
    let s = shared.clone();
    page.on_token_forget(move || s.with_ui(|ui| ui.global::<PrefsPage>().set_token(SharedString::new())));
    let s = shared.clone();
    page.on_token_regenerated(move || match token::regenerate(&token::path()) {
        Err(e) => s.with_ui(|ui| {
            notify(ui, ToastKind::Error, tr!("The token could not be replaced: {error}", error = e))
        }),
        Ok(new) => {
            let prefs = s.prefs.borrow().clone();
            if let Some(service) = s.service.borrow_mut().as_mut() {
                service.restart_websocket(&prefs);
            }
            s.with_ui(|ui| {
                let page = ui.global::<PrefsPage>();
                if page.get_token_shown() {
                    page.set_token(new.into());
                }
                notify(
                    ui,
                    ToastKind::Success,
                    tr!("New token created. Give it to the programs that need it."),
                );
            });
            s.show();
        }
    });

    let s = shared.clone();
    page.on_midi_toggled(move |on| s.change(|p| p.midi_enabled = on));
    let s = shared.clone();
    page.on_binding_new(move || s.open_editor(None));
    let s = shared.clone();
    page.on_binding_edit(move |i| s.open_editor(usize::try_from(i).ok()));
    let s = shared.clone();
    page.on_binding_saved(move || s.save_binding());
    let s = shared.clone();
    page.on_binding_deleted(move |i| {
        if let Ok(i) = usize::try_from(i) {
            s.delete_binding(i);
        }
    });
    let s = shared.clone();
    page.on_binding_undo(move || s.undo_delete());
    let s = shared.clone();
    page.on_editor_closed(move || s.close_editor());
    let s = shared.clone();
    page.on_learn_started(move || s.start_learning());
    let s = shared.clone();
    page.on_learn_cancelled(move || s.stop_learning());
    let s = shared.clone();
    page.on_action_changed(move |i| {
        if let Some(action) = ActionKind::from_index(i) {
            s.with_ui(|ui| s.set_labels(&ui.global::<PrefsPage>(), action));
        }
    });

    let s = shared.clone();
    page.on_physical_level_toggled(move |on| {
        s.change(|p| p.physical_level = on);
        let allowed = s.prefs.borrow().capabilities();
        desk::with(|desk| desk.allow(allowed));
    });
    let test = ui.global::<UnderTest>();
    let s = shared.clone();
    test.on_restore_toggled(move |on| s.change(|p| p.restore = on));
    let s = shared.clone();
    test.on_board_import_toggled(move |on| s.change(|p| p.board_import = on));
    let s = shared.clone();
    test.on_unused_files_toggled(move |on| s.change(|p| p.unused_files = on));
    let s = shared.clone();
    test.on_voice_effects_toggled(move |on| s.change(|p| p.voice_effects = on));
    let s = shared.clone();
    test.on_clock_display_toggled(move |on| s.change(|p| p.clock_display = on));

    let s = shared.clone();
    page.on_report_requested(move || {
        s.with_ui(|ui| {
            let page = ui.global::<PrefsPage>();
            page.set_report(SharedString::new());
            page.set_report_loading(true);
            ui.session().send(Command::Diagnose);
        });
    });
    page.on_open_link(|url| {
        if url.starts_with("https://") {
            open_url(&url);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice_line(words: &[&str], text: &str) -> LanRow {
        LanRow {
            key: "http.quality".into(),
            kind: 2,
            text: text.into(),
            choices: strings(words.iter().map(|w| w.to_string())),
            ..LanRow::default()
        }
    }

    #[test]
    fn a_refresh_with_the_same_content_tells_the_page_nothing() {
        let model = Rc::new(VecModel::default());
        keep_lines(&model, vec![choice_line(&["Normal", "High"], ""), choice_line(&[], "")]);
        let told = Rc::new(Cell::new(0));
        let seen = told.clone();
        let page = slint::FilterModel::new(model.clone(), move |_: &LanRow| {
            seen.set(seen.get() + 1);
            true
        });
        assert_eq!(page.row_count(), 2);
        told.set(0);
        keep_lines(&model, vec![choice_line(&["Normal", "High"], ""), choice_line(&[], "")]);
        assert_eq!((told.get(), page.row_count()), (0, 2), "the same words are not a change");
        keep_lines(&model, vec![choice_line(&["Normal", "Low"], ""), choice_line(&[], "")]);
        assert_eq!((told.get(), page.row_count()), (1, 2), "only the line that changed");
        assert_eq!(model.row_data(0).and_then(|l| l.choices.row_data(1)).as_deref(), Some("Low"));
        keep_lines(&model, vec![choice_line(&["Normal", "Low"], "new"), choice_line(&[], "")]);
        assert_eq!(told.get(), 2);
    }

    #[test]
    fn origins_are_cleaned_or_refused() {
        assert_eq!(clean_origin(" https://dock.example.com/ "), Ok("https://dock.example.com".into()));
        assert_eq!(clean_origin("http://localhost:8080"), Ok("http://localhost:8080".into()));
        assert!(clean_origin("dock.example.com").is_err());
        assert!(clean_origin("https://dock.example.com/page").is_err());
        assert!(clean_origin("https://").is_err());
        assert!(clean_origin("https://a b").is_err());
    }

    #[test]
    fn only_other_addresses_count_as_exposed() {
        assert!(!exposes_network("127.0.0.1"));
        assert!(!exposes_network("::1"));
        assert!(!exposes_network("not an address"));
        assert!(exposes_network("0.0.0.0"));
        assert!(exposes_network("192.168.1.20"));
    }

    #[test]
    fn protection_is_described_in_words() {
        assert!(protection_text(Some(Protection::KernelQuirk)).1);
        assert!(protection_text(Some(Protection::Guarded)).1);
        assert!(!protection_text(Some(Protection::GuardStopped)).1);
        assert!(!protection_text(Some(Protection::SharedReader)).1);
        assert!(!protection_text(Some(Protection::Unprotected)).1);
        assert!(!protection_text(None).1);
        assert_eq!(kernel_list("a,b,(null),(null)\n"), "a, b");
        assert_eq!(kernel_list("(null),(null),(null),(null)\n"), "Not set");
    }
}
