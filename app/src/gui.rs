use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::time::Duration;

use opencaster_device::Show;
use opencaster_device::safety::KERNEL_PARAMETER;
use slint::{ComponentHandle, Rgba8Pixel, SharedPixelBuffer};

use std::os::unix::net::UnixListener;

use crate::prefs::{self, Preferences};
use crate::worker::{Command, Purpose, Source, Worker};
use crate::{AppWindow, ShowRestore, api, bridge, paths, shows};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    pub demo: bool,
    pub page: i32,
    /// Saves a PNG of the window shortly after start-up, then quits.
    pub screenshot: Option<PathBuf>,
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
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_kernel_parameter(KERNEL_PARAMETER.into());
    ui.set_kernel_command(freeze_command().into());
    shows::set_library_dir(shows_dir);
    bridge::refresh_shows(ui, shows_dir);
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

pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let prefs = Preferences::load(&prefs::path());
    let Ok(socket) = claim_socket(&options, &prefs) else { return Ok(()) };
    let ui = AppWindow::new()?;
    let shows_dir = paths::shows_dir();
    let hub = api::Hub::new();
    prepare(&ui, &shows_dir);
    ui.set_page(options.page);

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
    wire_restore(&ui, move |command| {
        let _ = commands.send(command);
    });
    let commands = worker.sender();
    ui.on_level_changed(move |strip, level| {
        if let Ok(strip) = usize::try_from(strip) {
            let _ = commands.send(Command::SetLevel { strip, level });
        }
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
    ui.on_pad_pressed(move |slot| {
        if let Ok(slot) = usize::try_from(slot) {
            let _ = commands.send(Command::Press(opencaster_device::controls::Button::Pad(slot)));
        }
    });
    let commands = worker.sender();
    ui.on_listen_toggled(move |strip| {
        if let Ok(strip) = usize::try_from(strip) {
            let _ = commands.send(Command::Press(opencaster_device::controls::Button::Listen(strip)));
        }
    });
    let commands = worker.sender();
    ui.on_pad_bank_previous(move || {
        let _ = commands.send(Command::StepBank(-1));
    });
    let commands = worker.sender();
    ui.on_pad_bank_next(move || {
        let _ = commands.send(Command::StepBank(1));
    });
    let commands = worker.sender();
    ui.on_mute_toggled(move |strip| {
        if let Ok(strip) = usize::try_from(strip) {
            let _ = commands.send(Command::ToggleMute { strip });
        }
    });
    let weak = ui.as_weak();
    let dir = shows_dir.clone();
    ui.on_open_shows_folder(move || {
        if let Err(e) = paths::open_folder(&dir)
            && let Some(ui) = weak.upgrade()
        {
            ui.set_message(format!("Could not open {}: {e}", dir.display()).into());
        }
    });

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
