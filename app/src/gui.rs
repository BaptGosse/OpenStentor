use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::time::Duration;

use opencaster_device::level;
use opencaster_device::safety::KERNEL_PARAMETER;
use opencaster_device::{Capabilities, Capability, Show};
use slint::{ComponentHandle, Rgba8Pixel, SharedPixelBuffer};

use std::os::unix::net::UnixListener;

use crate::prefs::{self, Preferences};
use crate::worker::{Command, Purpose, Source, Worker};
use crate::{
    AppWindow, Connection, PadsPage, Selection, ShowRestore, Theme, ToastKind, Ui, api, bridge, paths, shows,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    pub demo: bool,
    pub page: i32,
    /// Saves a PNG of the window shortly after start-up, then quits.
    pub screenshot: Option<PathBuf>,
    /// Size of the window in logical pixels.
    pub size: Option<(u32, u32)>,
    /// Opens in advanced mode, whatever the saved preference.
    pub advanced: bool,
    /// Records, plays, listens and mutes on the demo console, to show its lamps lit.
    pub busy: bool,
}

/// Parses `WIDTHxHEIGHT`.
pub fn parse_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok().filter(|w| *w > 0)?, h.parse().ok().filter(|h| *h > 0)?))
}

/// The command that enables freeze protection on this system, or the grubby one when the boot
/// loader is not recognised.
fn freeze_command() -> String {
    use opencaster_device::discovery::known_product_ids;
    use opencaster_device::safety::{BootEnv, freeze_remedy};
    freeze_remedy(&BootEnv::probe(), &known_product_ids()).commands().first().map_or_else(
        || format!("sudo grubby --update-kernel=ALL --args='{KERNEL_PARAMETER}'"),
        |c| c.to_string(),
    )
}

pub fn prepare(ui: &AppWindow, shows_dir: &Path) {
    wire_levels(ui);
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_kernel_parameter(KERNEL_PARAMETER.into());
    ui.set_kernel_command(freeze_command().into());
    shows::set_library_dir(shows_dir);
    bridge::refresh_shows(ui, shows_dir);
}

/// Connects the drawn console: levels, mutes, listen, record, pads and banks become commands for
/// the console. Pads send their press and release as the mouse button goes down and up, so that
/// a hold pad plays only while it is held.
pub fn wire_console(ui: &AppWindow, send: std::rc::Rc<dyn Fn(Command)>) {
    use opencaster_device::controls::{self, Button};
    use opencaster_device::pads::PADS_PER_BANK;
    ui.set_physical_level(Capabilities::from_env().has(Capability::PhysicalLevel));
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
    let s = send.clone();
    ui.on_pad_held(move |slot, down| {
        if let Ok(slot) = usize::try_from(slot) {
            s(Command::Edit(Box::new(move |tree| {
                let bank = opencaster_device::pads::selected_bank(tree).unwrap_or(0);
                controls::hold_writes(tree, Button::Pad(bank * PADS_PER_BANK + slot), down)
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
    ui.on_hand_back(move |strip| {
        if let Ok(strip) = usize::try_from(strip) {
            send(Command::Edit(Box::new(move |tree| {
                controls::strips(tree).get(strip).map(|s| controls::hand_back(tree, s)).unwrap_or_default()
            })));
        }
    });
}

/// Gives the interface the fader scale of the console: positions shown and typed in decibels.
pub fn wire_levels(ui: &AppWindow) {
    let state = ui.global::<Ui>();
    state.on_level_text(|position| level::format_db(level::position_to_db(f64::from(position))).into());
    state.on_level_number(|position| {
        level::format_db_value(level::position_to_db(f64::from(position))).into()
    });
    state.on_parse_level(|text| level::parse_position(&text).map_or(-1.0, |p| p as f32));
}

/// Restores the interface mode and saves it each time the user changes it.
pub fn wire_preferences(ui: &AppWindow, path: PathBuf, force_advanced: bool) {
    let state = ui.global::<Ui>();
    state.set_advanced(force_advanced || Preferences::load(&path).advanced);
    let weak = ui.as_weak();
    state.on_advanced_changed(move |advanced| {
        let preferences = Preferences { advanced, ..Preferences::load(&path) };
        if let Err(e) = preferences.save(&path)
            && let Some(ui) = weak.upgrade()
        {
            let text = format!("The interface mode could not be saved: {e}");
            ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
        }
    });
}

/// Whether the desktop asks for less motion: GNOME and GTK desktops, then KDE Plasma.
fn reduced_motion() -> bool {
    let gnome = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .is_ok_and(|o| o.stdout.trim_ascii() == b"false");
    gnome
        || std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".config/kdeglobals"))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .is_some_and(|text| text.lines().any(|l| l.trim() == "AnimationDurationFactor=0"))
}

/// Connects the restore panel: comparisons, then the restore itself once confirmed, followed
/// by a check of the console.
pub fn wire_restore(ui: &AppWindow, send: impl Fn(Command) + 'static) {
    let send = std::rc::Rc::new(send);
    let panel = ui.global::<ShowRestore>();
    let s = send.clone();
    panel.on_compare(move |path, restore| {
        let purpose = if restore { Purpose::Restore } else { Purpose::Compare };
        s(Command::CompareShow { path: PathBuf::from(path.as_str()), purpose });
    });
    let weak = ui.as_weak();
    panel.on_confirm(move |path| {
        let path = PathBuf::from(path.as_str());
        match Show::load(&path) {
            Ok(show) => {
                send(Command::Edit(shows::restore_edit(show)));
                send(Command::CompareShow { path, purpose: Purpose::Verify });
            }
            Err(e) => {
                if let Some(ui) = weak.upgrade() {
                    let panel = ui.global::<ShowRestore>();
                    panel.set_pending(false);
                    panel.set_error(format!("Could not read the show: {e}").into());
                }
            }
        }
    });
}

/// Takes the control socket. `Ok(None)` when it is turned off or cannot be created; an error
/// when another OpenCaster holds it, after asking that one to show its window.
fn claim_socket(options: &Options, prefs: &Preferences) -> Result<Option<(UnixListener, PathBuf)>, ()> {
    if options.screenshot.is_some() || !prefs.api_socket {
        return Ok(None);
    }
    let path = api::socket::socket_path(options.demo);
    match api::socket::bind(&path) {
        Ok(listener) => Ok(Some((listener, path))),
        Err(api::socket::BindError::AlreadyRunning) => {
            let _ = api::socket::activate_existing(&path);
            Err(())
        }
        Err(e) => {
            eprintln!("opencaster: {e}");
            Ok(None)
        }
    }
}

/// Identifier of the desktop entry, of the icon and of the packages.
pub const APP_ID: &str = "io.github.baptgosse.OpenCaster";

pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let prefs = Preferences::load(&prefs::path());
    let Ok(socket) = claim_socket(&options, &prefs) else { return Ok(()) };
    let ui = AppWindow::new()?;
    // The desktop finds the name and the icon of the window through this identifier.
    slint::set_xdg_app_id(APP_ID)?;
    let shows_dir = paths::shows_dir();
    let hub = api::Hub::new();
    prepare(&ui, &shows_dir);
    ui.set_page(options.page);
    wire_preferences(&ui, prefs::path(), options.advanced);
    if let Some((w, h)) = options.size {
        ui.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let reduced = reduced_motion();
        let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Theme>().set_reduced_motion(reduced));
    });

    let weak = ui.as_weak();
    let dir = shows_dir.clone();
    let source = if options.demo { Source::Demo } else { Source::Device };
    let feed = hub.clone();
    let worker = Worker::spawn(source, shows_dir.clone(), move |update| {
        feed.publish(&update);
        let weak = weak.clone();
        let dir = dir.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                bridge::apply(&ui, update, &dir);
            }
        });
    });

    let commands = worker.sender();
    ui.on_save_show(move |include_sensitive| {
        let _ = commands.send(Command::SaveShow { include_sensitive });
    });
    let commands = worker.sender();
    ui.global::<Connection>().on_choose(move |index| {
        if let Some(key) = bridge::choice(index) {
            let _ = commands.send(Command::ChooseConsole(key));
        }
    });
    let commands = worker.sender();
    ui.global::<Connection>().on_diagnose(move || {
        let _ = commands.send(Command::Diagnose);
    });
    let commands = worker.sender();
    wire_restore(&ui, move |command| {
        let _ = commands.send(command);
    });
    let commands = worker.sender();
    let editor: crate::pages::Editor = std::rc::Rc::new(move |edit| {
        let _ = commands.send(Command::Edit(edit));
    });
    crate::pages::wire_all(&ui, &editor);
    let commands = std::sync::Mutex::new(worker.sender());
    let sender: crate::pages::pads::Sender = std::sync::Arc::new(move |command| {
        if let Ok(c) = commands.lock() {
            let _ = c.send(command);
        }
    });
    crate::pages::trim::wire(
        &ui,
        sender.clone(),
        crate::pages::trim::Options {
            dir: paths::cache_dir().join(crate::worker::CONVERTED_DIR),
            player: opencaster_device::transfer::find_program("pw-play"),
            background: true,
        },
    );
    crate::pages::pads::wire_transfer(&ui, sender, crate::pages::pads::Picker::find());
    let commands = worker.sender();
    wire_console(
        &ui,
        std::rc::Rc::new(move |command| {
            let _ = commands.send(command);
        }),
    );
    let weak = ui.as_weak();
    let dir = shows_dir.clone();
    ui.on_open_shows_folder(move || {
        if let Err(e) = paths::open_folder(&dir)
            && let Some(ui) = weak.upgrade()
        {
            let text = format!("{} could not be opened: {e}", dir.display());
            ui.global::<Ui>().invoke_notify(ToastKind::Error, text.into());
        }
    });

    if options.busy && options.demo {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(500), move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_record_pressed();
                ui.invoke_listen_toggled(0);
                ui.invoke_mute_toggled(3);
                ui.invoke_mute_toggled(7);
                ui.invoke_pad_pressed(6);
                ui.global::<PadsPage>().set_selected_slot(6);
                ui.global::<Selection>().set_panel(true);
            }
        });
    }

    let window = std::sync::Mutex::new(ui.as_weak());
    let service = api::Service::start(
        &prefs,
        hub,
        worker.sender(),
        shows_dir.clone(),
        move || {
            if let Ok(weak) = window.lock() {
                let _ = weak.upgrade_in_event_loop(|ui| {
                    let _ = ui.show();
                    ui.window().set_minimized(false);
                });
            }
        },
        socket,
    );
    for warning in &service.warnings {
        eprintln!("opencaster: {warning}");
    }

    if let Some(path) = options.screenshot {
        if let Some((w, h)) = options.size {
            let weak = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(700), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
                }
            });
        }
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(1500), move || {
            if let Some(ui) = weak.upgrade() {
                let result =
                    ui.window().take_snapshot().map_err(io::Error::other).and_then(|b| save_png(&path, &b));
                if let Err(e) = result {
                    eprintln!("screenshot failed: {e}");
                }
            }
            let _ = slint::quit_event_loop();
        });
    }

    ui.run()?;
    service.stop();
    worker.stop();
    Ok(())
}

fn save_png(path: &Path, buffer: &SharedPixelBuffer<Rgba8Pixel>) -> io::Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), buffer.width(), buffer.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(buffer.as_bytes()).map_err(io::Error::other)
}
