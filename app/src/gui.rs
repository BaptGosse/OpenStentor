use openstentor_i18n::tr;
use std::cell::RefCell;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use openstentor_device::level;
use openstentor_device::safety::KERNEL_PARAMETER;
use openstentor_goxlr::{FakeDaemon, Fixture};
use slint::{ComponentHandle, Model, Rgba8Pixel, SharedPixelBuffer};

use crate::computer::Scenario;
use crate::connection::Platform;
use crate::consoles::{Bases, Registry};
use crate::desk::{self, Desk, Post, Sound};
use crate::fleet::Fleet;
use crate::goxlr::{self, Goxlr};
use crate::pages::channels::arrange::Demo;
use crate::prefs::{self, Preferences};
use crate::window::{At, Component};
use crate::worker::{Command, Source};
use crate::{
    AppWindow, ComputerPage, PadsPage, Selection, StorageQuestion, ToastKind, Ui, api, language, pages,
    paths, platform, theme,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    /// Simulated consoles to show in place of the real ones.
    pub demo: Vec<crate::cli::DemoModel>,
    /// The console to show first: its name, or the beginning of its key.
    pub console: Option<String>,
    pub page: i32,
    /// Saves a PNG of the window shortly after start-up, then quits.
    pub screenshot: Option<PathBuf>,
    /// Size of the window in logical pixels.
    pub size: Option<(u32, u32)>,
    /// Opens in advanced mode, whatever the saved preference.
    pub advanced: bool,
    /// The theme of this session, whatever the saved one.
    pub theme: Option<crate::theme::Choice>,
    /// The language of this session, whatever the saved one.
    pub language: Option<String>,
    pub renderer: Renderer,
    /// Records, plays, listens and mutes on the demo console, to show its lamps lit.
    pub busy: bool,
    /// States of the Settings page that a screenshot cannot reach by itself.
    pub state: Vec<String>,
    /// What the simulated computer of the demo shows, for screenshots of every state.
    pub computer_state: Option<String>,
    /// Brings the Shows page of the demo console to a state, for screenshots.
    pub shows_state: Option<String>,
    /// The simulated GoXLR of `--demo-goxlr`.
    pub demo_goxlr: Option<crate::cli::DemoGoxlr>,
}

/// What draws the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum Renderer {
    /// The graphics card, or the processor when that fails
    #[default]
    Auto,
    /// The graphics card, through OpenGL
    Gpu,
    /// The processor: old graphics cards, virtual machines, remote desktops
    Software,
}

/// Parses `WIDTHxHEIGHT`.
pub fn parse_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok().filter(|w| *w > 0)?, h.parse().ok().filter(|h| *h > 0)?))
}

/// The command that enables freeze protection on this system for a Pro II, until a console is
/// known. Empty when there is no command for this system.
fn freeze_command() -> String {
    use openstentor_device::safety::{BootEnv, freeze_remedy};
    freeze_remedy(&BootEnv::probe(), &[0x0094]).commands().join(" && ")
}

/// What every window shows whatever its console: the fader scale, the version, the kernel parameter.
/// The size of the interface to start with: `--state size=130` over the saved one.
fn size_at_start(states: &[String], prefs: &Preferences) -> u32 {
    states
        .iter()
        .find_map(|state| state.strip_prefix("size=").and_then(crate::zoom::parse))
        .unwrap_or(prefs.size)
}

pub fn dress(window: &Component) {
    wire_levels(window);
    window.global::<Ui>().set_software(drawn_by_processor() || falls_back_to_processor(window));
    window.set_version(env!("CARGO_PKG_VERSION").into());
    window.set_kernel_parameter(KERNEL_PARAMETER.into());
    window.set_kernel_command(freeze_command().into());
}

pub fn prepare(ui: &AppWindow, shows_dir: &Path) {
    dress(ui);
    pages::shows::refresh(ui, shows_dir);
}

/// The strip of this console that was given back to its fader last, and the level it had.
#[derive(Default)]
struct GivenBack(Option<(usize, f32)>);

/// Forgets the strip that was given back: the link to its console changed.
pub fn forget(ui: &AppWindow) {
    ui.state::<GivenBack>().borrow_mut().0 = None;
}

/// Connects the drawn console: levels, mutes, listen, record, pads and banks become commands for
/// the console. Pads send their press and release as the mouse button goes down and up, so that
/// a hold pad plays only while it is held.
pub fn wire_console(ui: &AppWindow, send: std::rc::Rc<dyn Fn(Command)>) {
    use openstentor_device::controls::{self, Button};
    let s = send.clone();
    ui.on_level_changed(move |strip, level| {
        if let Ok(strip) = usize::try_from(strip) {
            s(Command::SetLevel { strip, level });
        }
    });
    let s = send.clone();
    ui.on_pad_pressed(move |slot| {
        if let Ok(slot) = usize::try_from(slot) {
            s(Command::Press(Button::Pad(slot)));
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    ui.on_pad_held(move |slot, down| {
        if let Ok(slot) = usize::try_from(slot) {
            pages::pad_held(&weak, slot, down);
            s(Command::Edit(Box::new(move |tree| {
                let bank = openstentor_device::pads::selected_bank(tree).unwrap_or(0);
                let per_bank = openstentor_device::pads::Grid::of(tree).per_bank();
                controls::hold_writes(tree, Button::Pad(bank * per_bank + slot), down)
            })));
        }
    });
    let s = send.clone();
    ui.on_listen_toggled(move |strip| {
        if let Ok(strip) = usize::try_from(strip) {
            s(Command::Press(Button::Listen(strip)));
        }
    });
    let s = send.clone();
    ui.on_pad_bank_previous(move || s(Command::StepBank(-1)));
    let s = send.clone();
    ui.on_pad_bank_next(move || s(Command::StepBank(1)));
    let s = send.clone();
    ui.on_mute_toggled(move |strip| {
        if let Ok(strip) = usize::try_from(strip) {
            s(Command::ToggleMute { strip });
        }
    });
    let (s, weak) = (send.clone(), ui.as_weak());
    ui.on_hand_back(move |index| {
        let (Some(ui), Ok(strip)) = (weak.upgrade(), usize::try_from(index)) else { return };
        let row = ui.get_physical_strips().row_data(strip).filter(|row| row.can_hand_back);
        let Some(row) = row else { return };
        ui.state::<GivenBack>().borrow_mut().0 = Some((strip, row.level));
        s(Command::HandBack { strip });
        let label = if row.given { format!("{} ({})", row.label, row.name) } else { row.label.to_string() };
        let text = tr!("Channel {label} follows its fader again.", label = label);
        pages::notify_action(
            &ui,
            pages::ToastOwner::Console,
            ToastKind::Success,
            &text,
            &pages::undo_action(),
        );
    });
    pages::on_toast_action(ui, pages::ToastOwner::Console, move |ui| {
        let given_back = ui.state::<GivenBack>().borrow_mut().0.take();
        if let Some((strip, level)) = given_back {
            send(Command::SetLevel { strip, level });
        }
    });
}

/// Gives the interface the fader scale of the console: positions shown and typed in decibels.
pub fn wire_levels(ui: &Component) {
    let state = ui.global::<Ui>();
    state.on_level_text(|position| level::format_db(level::position_to_db(f64::from(position))).into());
    state.on_level_number(|position| {
        level::format_db_value(level::position_to_db(f64::from(position))).into()
    });
    state.on_level_db(|position| level::position_to_db(f64::from(position)).max(level::FLOOR_DB) as f32);
    state.on_parse_level(|text| level::parse_position(&text).map_or(-1.0, |p| p as f32));
}

/// Restores the interface mode and saves it each time the user changes it, in every window.
pub fn wire_preferences(ui: &Component, path: PathBuf, force_advanced: bool) {
    let state = ui.global::<Ui>();
    state.set_advanced(force_advanced || Preferences::load(&path).advanced);
    let weak = ui.as_weak();
    state.on_advanced_changed(move |advanced| {
        let preferences = Preferences { advanced, ..Preferences::load(&path) };
        if let Err(e) = preferences.save(&path)
            && let Some(ui) = weak.upgrade()
        {
            let text = tr!("The interface mode could not be saved: {error}", error = e);
            ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
        }
        desk::with(|desk| desk.each_window(|window| window.global::<Ui>().set_advanced(advanced)));
    });
}

/// The answers to a transfer mode OpenStentor did not start.
pub fn wire_storage(ui: &AppWindow, send: impl Fn(Command) + 'static) {
    ui.global::<StorageQuestion>()
        .on_give_back(move |even_if_mounted| send(Command::TakeStorageBack { even_if_mounted }));
}

/// The controller of the GoXLR, with the fake daemon of `--demo-goxlr` when asked. A demonstration or a
/// picture without it touches no real GoXLR.
fn start_goxlr(options: &Options, prefs: &Preferences) -> io::Result<(Goxlr, Option<FakeDaemon>)> {
    let fake = options
        .demo_goxlr
        .map(|model| {
            FakeDaemon::start(match model {
                crate::cli::DemoGoxlr::Full => Fixture::Full,
                crate::cli::DemoGoxlr::Mini => Fixture::Mini,
                crate::cli::DemoGoxlr::Both => Fixture::Both,
            })
        })
        .transpose()?;
    let real = options.demo.is_empty() && options.screenshot.is_none();
    let config = goxlr::Config {
        enabled: prefs.goxlr || fake.is_some(),
        address: fake.as_ref().map_or_else(|| prefs.goxlr_address.clone(), FakeDaemon::address),
        usb: (real && fake.is_none() && cfg!(target_os = "linux")).then(|| goxlr::USB_DEVICES.into()),
        names: prefs.goxlr_names.clone(),
        connects: real || fake.is_some(),
    };
    let goxlr = Goxlr::new(config, |report| {
        let _ = slint::invoke_from_event_loop(move || goxlr::with(|goxlr| goxlr.handle(report)));
    });
    Ok((goxlr, fake))
}

/// Takes the control socket. `Ok(None)` when it is turned off or cannot be created; an error
/// when another OpenStentor holds it, after asking that one to show its window.
fn claim_socket(
    options: &Options,
    prefs: &Preferences,
) -> Result<Option<(api::socket::Listener, PathBuf)>, ()> {
    if options.screenshot.is_some() || options.demo_goxlr.is_some() || !prefs.api_socket {
        return Ok(None);
    }
    let path = api::socket::socket_path(&options.demo);
    match api::socket::bind(&path) {
        Ok(listener) => Ok(Some((listener, path))),
        Err(api::socket::BindError::AlreadyRunning) => {
            let _ = api::socket::activate_existing(&path);
            if let Some(program) = api::socket::copy_on(&path) {
                let text = tr!(
                    "Another copy of OpenStentor is already running, so its window is shown instead of this one: {program}. To use this copy, which keeps its files in {folder}, quit the other one first. With its window closed it may still run: its icon in the notification area quits it.",
                    program = program,
                    folder = paths::data_dir().display()
                );
                eprintln!("openstentor: {text}");
                platform::report_failure(&text);
            }
            Err(())
        }
        Err(e) => {
            eprintln!("openstentor: {e}");
            Ok(None)
        }
    }
}

/// Identifier of the desktop entry, of the icon and of the packages.
pub const APP_ID: &str = "io.github.baptgosse.OpenStentor";

/// Opens the window and returns when it closes. When the graphics card cannot draw it, starts
/// again with the processor: a window system can only be joined once per process.
pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let automatic = options.renderer == Renderer::Auto && std::env::var_os("SLINT_BACKEND").is_none();
    match open_window(options) {
        Err(why) if automatic => {
            eprintln!("openstentor: {why}; trying again without the graphics card");
            let status = openstentor_device::platform::command(std::env::current_exe()?)
                .args(std::env::args_os().skip(1))
                .args(["--renderer", "software"])
                .status()?;
            if status.success() { Ok(()) } else { Err(why) }
        }
        result => result,
    }
}

static SOFTWARE_CHOSEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the processor draws the window, which cannot round a gradient or blur a shadow.
fn drawn_by_processor() -> bool {
    SOFTWARE_CHOSEN.load(std::sync::atomic::Ordering::Relaxed)
        || std::env::var("SLINT_BACKEND").is_ok_and(|name| name.contains("software"))
}

/// Whether this window is drawn by the processor although the graphics card was asked for: Slint then
/// falls back by itself, without an error, and only the software renderer refuses a rendering notifier.
fn falls_back_to_processor(window: &Component) -> bool {
    refused_by_renderer(&window.window().set_rendering_notifier(|_, _| {}))
}

fn refused_by_renderer(result: &Result<(), slint::SetRenderingNotifierError>) -> bool {
    matches!(result, Err(slint::SetRenderingNotifierError::Unsupported))
}

fn choose_renderer(renderer: Renderer) -> Result<(), slint::PlatformError> {
    SOFTWARE_CHOSEN.store(renderer == Renderer::Software, std::sync::atomic::Ordering::Relaxed);
    let name = match renderer {
        Renderer::Auto => return Ok(()),
        Renderer::Gpu => "femtovg",
        Renderer::Software => "software",
    };
    slint::BackendSelector::new().backend_name("winit".into()).renderer_name(name.into()).select()
}

fn open_window(options: Options) -> Result<(), Box<dyn Error>> {
    let demo = !options.demo.is_empty();
    if demo {
        paths::set_demo(true);
    }
    let first_start = !demo
        && options.screenshot.is_none()
        && pages::guide::is_first_start(
            prefs::path().exists(),
            Bases::system().config.join(crate::consoles::FILE).exists(),
        );
    if first_start {
        pages::guide::expect_first_start();
    }
    let prefs = Preferences::load(&prefs::path());
    let pictured = demo || options.screenshot.is_some();
    let wanted = language::at_start(options.language.as_deref(), pictured, &prefs.language).to_string();
    language::choose(&wanted);
    let Ok(socket) = claim_socket(&options, &prefs) else { return Ok(()) };
    choose_renderer(options.renderer)?;
    let words: Vec<String> =
        options.computer_state.iter().flat_map(|s| s.split(',')).map(str::to_owned).collect();
    let registry = Arc::new(Registry::open(Bases::system()));
    let roster = api::Roster::new();
    let desk = Desk::open(desk::Setup {
        registry: registry.clone(),
        roster: roster.clone(),
        preferences: prefs::path(),
        demo,
        advanced: options.advanced,
        size: options.size,
        sound: if demo {
            Sound::Demo(words.iter().find_map(|w| Scenario::parse(w)).unwrap_or_default())
        } else {
            Sound::Real
        },
    })?;
    language::choose(&wanted);
    // The desktop finds the name and the icon of the window through this identifier.
    slint::set_xdg_app_id(APP_ID)?;
    desk.set_theme(theme::Choice::at_start(options.theme, pictured, &prefs.theme));
    desk.set_size(size_at_start(&options.state, &prefs));
    desk.set_contrast(theme::Contrast::at_start(&options.state, &prefs.contrast));
    theme::ask_system_contrast();
    std::thread::spawn(|| {
        let reduced = platform::reduced_motion();
        let _ = slint::invoke_from_event_loop(move || {
            desk::with(|desk| desk.set_reduced_motion(reduced));
        });
    });

    let (goxlr, _fake_goxlr) = start_goxlr(&options, &prefs)?;
    desk.each_window(|window| goxlr.attach(window));

    let desktop = crate::desktop::Desktop::start(roster.clone(), &prefs, pictured);
    let post = Post::default();
    let (letters, record) = (post.clone(), roster.clone());
    let notify = move |id, event| {
        record.record(id, &event);
        letters.send(id, event);
    };
    let fleet = if demo {
        let models: Vec<Source> = options.demo.iter().map(|m| m.source()).collect();
        Fleet::demo(&models, registry, notify)
    } else {
        Fleet::start(Platform::system(), registry, notify)
    };
    post.deliver();
    if let Some(wanted) = &options.console {
        match roster.find(wanted) {
            Ok(entry) => desk.choose(entry.remote.id()),
            Err(e) => eprintln!("openstentor: {e}"),
        }
    }
    let ui = desk.main_window().ok_or_else(|| tr!("no window could be made for the consoles"))?;
    ui.set_page(options.page);
    if let Some(note) = crate::portable::refusal() {
        ui.global::<Ui>().invoke_notify(ToastKind::Warning, note.into());
    }
    let settle = show_states(&ui, &options, &words);

    let service = api::Service::start(
        &prefs,
        roster,
        paths::shows_dir(),
        || {
            let _ = slint::invoke_from_event_loop(desk::raise);
        },
        socket,
    );
    for warning in &service.warnings {
        eprintln!("openstentor: {warning}");
    }
    desktop.attach(service.api().clone());
    let service = Rc::new(RefCell::new(Some(service)));
    let settings = pages::app_settings::open(prefs::path(), service.clone());
    desktop.use_tray(settings.tray());
    desk.set_settings(settings.clone());
    if options.demo_goxlr.is_none() && !demo {
        let settings = Rc::downgrade(&settings);
        goxlr.on_save(move |kept| {
            let Some(settings) = settings.upgrade() else { return };
            let kept = kept.clone();
            if let Err(e) = settings.change(|p| {
                p.goxlr = kept.enabled;
                p.goxlr_address = kept.address;
                p.goxlr_names = kept.names;
            }) {
                eprintln!("openstentor: the GoXLR settings could not be saved: {e}");
            }
        });
    }
    settings.force_language(&wanted);
    pages::app_settings::apply_state(&ui, &options.state);
    pages::guide::demo(&ui, &options.state);

    let interactive = options.screenshot.is_none();
    if let Some(path) = options.screenshot {
        if let Some((w, h)) = options.size {
            let weak = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(700), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
                }
            });
        }
        let wait = Duration::from_millis(1500) + settle + pages::pads::demo::settle();
        slint::Timer::single_shot(wait, move || take_picture(path, if demo { PICTURE_TRIES } else { 0 }));
    }

    settings.simulate_updates(&options.state);
    let hidden = interactive && settings.wants_hidden();
    if interactive {
        settings.begin(hidden);
        settings.watch_updates();
    }
    let mut result = Ok(());
    if !hidden {
        desk.raise();
        result = ui.show();
    }
    drop(ui);
    if result.is_ok() {
        result = slint::run_event_loop_until_quit();
    }
    crate::pages::app_settings::shutdown_streaming();
    desktop.stop();
    desk.stop();
    if let Some(service) = service.borrow_mut().take() {
        service.stop();
    }
    fleet.stop();
    Ok(result?)
}

/// How often the demo console is waited for before a picture: the first start is slow.
const PICTURE_TRIES: u32 = 20;

/// Saves a picture of the main window, then quits. While the demo console is not there yet, or the
/// window has not been drawn, tries again a little later.
fn take_picture(path: PathBuf, tries: u32) {
    let mut early = false;
    desk::with(|desk| {
        let Some(ui) = desk.main_window() else { return };
        early = tries > 0 && !ui.global::<Ui>().get_live();
        if early {
            return;
        }
        let result = ui.window().take_snapshot().map_err(io::Error::other).and_then(|b| save_png(&path, &b));
        match result {
            Ok(()) => {}
            Err(_) if tries > 0 => early = true,
            Err(e) => eprintln!("screenshot failed: {e}"),
        }
    });
    if early {
        return slint::Timer::single_shot(Duration::from_millis(250), move || take_picture(path, tries - 1));
    }
    let _ = slint::quit_event_loop();
}

/// Brings the window to the states asked on the command line, which a screenshot cannot reach by
/// itself. Returns how long that takes.
fn show_states(ui: &AppWindow, options: &Options, words: &[String]) -> Duration {
    let page = ui.global::<ComputerPage>();
    for word in words {
        match word.as_str() {
            "mics" => page.set_tab(1),
            "checks" => page.set_tab(2),
            "virtual" | "virtual-new" | "virtual-effect" => page.set_tab(pages::virtual_channels::TAB),
            _ => {}
        }
    }
    if words.iter().any(|w| w == "virtual-new" || w == "virtual-effect") {
        pages::virtual_channels::demo(ui, words.iter().any(|w| w == "virtual-effect"));
    }
    let (form, presets) = (words.iter().any(|w| w == "form"), words.iter().any(|w| w == "presets"));
    let weak = ui.as_weak();
    if form || presets {
        slint::Timer::single_shot(Duration::from_millis(500), move || {
            let Some(ui) = weak.upgrade() else { return };
            let page = ui.global::<ComputerPage>();
            if form {
                page.invoke_open_form();
            }
            if presets {
                page.set_presets_open(true);
                page.invoke_preview_preset("four-way".into());
            }
        });
    }
    let states =
        [("arrange-layouts", Demo::Layouts), ("arrange-question", Demo::Question), ("arrange", Demo::Page)];
    if let Some((_, shown)) = states.into_iter().find(|(name, _)| words.iter().any(|w| w == name)) {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(500), move || {
            if let Some(ui) = weak.upgrade() {
                pages::channels::arrange::demo(&ui, shown);
            }
        });
    }
    let Some(model) = options.demo.first() else { return Duration::ZERO };
    if options.busy {
        let busy_pad = match model {
            crate::cli::DemoModel::ProII => 6,
            crate::cli::DemoModel::Duo => 4,
        };
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(500), move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_record_pressed();
                ui.invoke_listen_toggled(0);
                ui.invoke_mute_toggled(3);
                ui.invoke_mute_toggled(7);
                ui.invoke_pad_pressed(busy_pad);
                ui.global::<PadsPage>().set_selected_slot(busy_pad);
                ui.global::<Selection>().set_panel(true);
            }
        });
    }
    match &options.shows_state {
        Some(state) => {
            let session = ui.session();
            pages::shows::demo::show(ui, state, &paths::shows_dir(), move |command| session.send(command))
        }
        None => Duration::ZERO,
    }
}

fn save_png(path: &Path, buffer: &SharedPixelBuffer<Rgba8Pixel>) -> io::Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), buffer.width(), buffer.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(buffer.as_bytes()).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_renderer_that_refuses_the_notifier_is_the_processor() {
        assert!(refused_by_renderer(&Err(slint::SetRenderingNotifierError::Unsupported)));
        assert!(!refused_by_renderer(&Err(slint::SetRenderingNotifierError::AlreadySet)));
        assert!(!refused_by_renderer(&Ok(())));
    }

    #[test]
    fn the_size_of_a_command_line_wins_over_the_saved_one() {
        let saved = Preferences { size: 150, ..Preferences::default() };
        assert_eq!(size_at_start(&[], &saved), 150);
        assert_eq!(size_at_start(&["size=130".into()], &saved), 130);
        assert_eq!(size_at_start(&["section=2".into(), "size=90".into()], &saved), 90);
        assert_eq!(size_at_start(&["size=big".into()], &saved), 150);
    }
}
