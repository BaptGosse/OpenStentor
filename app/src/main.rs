use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use opencaster_app::backend::Backend;
use opencaster_app::cli::{self, Action, USAGE};
use opencaster_app::{gui, paths};
use opencaster_device::{SimulatedConsole, Transport};

type AnyBackend = Backend<Box<dyn Transport>>;

const TIMEOUT: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match cli::parse(&args) {
        Ok(Action::Gui(options)) => gui::run(options).map_err(|e| e.to_string()),
        Ok(Action::SaveShow { demo, include_sensitive, output }) => {
            save_show(demo, include_sensitive, output)
        }
        Ok(Action::Info { demo }) => info(demo),
        Ok(Action::Watch { demo }) => watch(demo),
        Ok(Action::Realign { demo }) => realign(demo),
        Ok(Action::Pads { demo }) => list_pads(demo),
        Ok(Action::Recordings { demo }) => list_recordings(demo),
        Ok(Action::Set { demo, path, name, value }) => set(demo, path, &name, &value),
        Ok(Action::Help) => say(USAGE),
        Ok(Action::Version) => say(&format!("opencaster {}\n", env!("CARGO_PKG_VERSION"))),
        Err(e) => {
            eprintln!("opencaster: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("opencaster: {e}");
            ExitCode::FAILURE
        }
    }
}

fn say(text: &str) -> Result<(), String> {
    io::stdout().lock().write_all(text.as_bytes()).map_err(|e| e.to_string())
}

fn demo_backend() -> Result<AnyBackend, String> {
    let console: Box<dyn Transport> = Box::new(SimulatedConsole::realistic());
    Backend::connect(console, Some("1.7.7".into()), TIMEOUT).map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn device_backend(report: &mut String) -> Result<AnyBackend, String> {
    use opencaster_device::safety::{self, KERNEL_PARAMETER, Protection};
    use opencaster_device::transport::hidraw::{self, Hidraw};

    let path = hidraw::find().ok_or("no RØDECaster found; check that it is connected over USB")?;
    let protection = safety::check(&path);
    report.push_str(&format!(
        "Interface:   {}\nProtection:  {}\n",
        path.display(),
        match protection {
            Protection::KernelQuirk => "active (kernel parameter)",
            Protection::SharedReader => "temporary (another program keeps the console open)",
            Protection::Unprotected => "missing",
        }
    ));
    if !protection.is_safe() {
        return Err(format!(
            "freeze protection is not active, so OpenCaster will not open the console.\n\
             Add this kernel parameter, then restart your computer:\n  {KERNEL_PARAMETER}"
        ));
    }
    let transport: Box<dyn Transport> =
        Box::new(Hidraw::open(&path).map_err(|e| {
            format!("cannot open {}: {e} (see the README for the udev rule)", path.display())
        })?);
    Backend::connect(transport, hidraw::firmware_version(), TIMEOUT).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
fn device_backend(_report: &mut String) -> Result<AnyBackend, String> {
    Err("OpenCaster can only reach the console on Linux for now".into())
}

fn save_show(demo: bool, include_sensitive: bool, output: Option<PathBuf>) -> Result<(), String> {
    let backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    let dir = output.unwrap_or_else(paths::shows_dir);
    let path = backend.export(&dir, include_sensitive)?;
    say(&format!("{}\n", path.display()))
}

fn info(demo: bool) -> Result<(), String> {
    let mut report = String::new();
    let connected = if demo { demo_backend() } else { device_backend(&mut report) };
    match connected {
        Ok(backend) => {
            let state = backend.state();
            report.push_str(&format!(
                "Console:     {}\nFirmware:    {}\nShow:        {}\nFaders:      {}\n",
                state.device,
                state.firmware.as_deref().unwrap_or("unknown"),
                state.show,
                state.strips.len()
            ));
            for strip in &state.strips {
                report.push_str(&format!(
                    "  {:>3}  level {:.3}  fader {}  {}\n",
                    strip.label,
                    strip.level,
                    strip.anchor.map_or("-".to_string(), |a| format!("{a:.3}")),
                    if strip.muted { "muted" } else { "" }
                ));
            }
            say(&report)
        }
        Err(e) => {
            say(&report)?;
            Err(e)
        }
    }
}

fn describe(tree: Option<&opencaster_protocol::Node>, path: &[usize]) -> String {
    let mut out = String::new();
    let mut node = tree;
    for i in path {
        node = node.and_then(|n| n.children.get(*i));
        let name = node.map(|n| n.name.as_str()).unwrap_or("?");
        out.push_str(&format!("/{name}[{i}]"));
    }
    out
}

fn watch(demo: bool) -> Result<(), String> {
    use opencaster_device::Event;
    use opencaster_protocol::Change;
    let mut backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    say("Watching the console, press Ctrl+C to stop.\n")?;
    loop {
        for event in backend.events(Duration::from_millis(200)).map_err(|e| e.to_string())? {
            let line = match event {
                Event::Changed(Change::PropertyChanged { path, name, value }) => {
                    format!("{} {name} = {value:?}\n", describe(backend.tree(), &path))
                }
                Event::Changed(other) => format!("{other:?}\n"),
                Event::FullSync => "full sync\n".into(),
                Event::Name(n) => format!("name {n}\n"),
            };
            say(&line)?;
        }
    }
}

fn parse_value(text: &str) -> opencaster_protocol::Value {
    use opencaster_protocol::Value;
    match text {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(i) = text.parse::<i32>() {
                Value::Int(i)
            } else if let Ok(d) = text.parse::<f64>() {
                Value::Double(d)
            } else {
                Value::String(text.to_string())
            }
        }
    }
}

fn set(demo: bool, path: Vec<usize>, name: &str, value: &str) -> Result<(), String> {
    use opencaster_device::Event;
    use opencaster_protocol::Change;
    let mut backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    let before = backend.tree().and_then(|t| t.at(&path)).and_then(|n| n.prop(name)).cloned();
    let target = describe(backend.tree(), &path);
    let value = parse_value(value);
    say(&format!("{target} {name}: {before:?} -> {value:?}\n"))?;
    backend.set(path.clone(), name, value).map_err(|e| e.to_string())?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        for event in backend.events(Duration::from_millis(100)).map_err(|e| e.to_string())? {
            if let Event::Changed(Change::PropertyChanged { path: p, name: n, value: v }) = event {
                say(&format!("echo {} {n} = {v:?}\n", describe(backend.tree(), &p)))?;
            }
        }
    }
    Ok(())
}

fn realign(demo: bool) -> Result<(), String> {
    use opencaster_device::controls;
    use opencaster_protocol::Change;
    let mut backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    let tree = backend.tree().cloned().ok_or("the console state is not available")?;
    let mut count = 0;
    for strip in controls::strips(&tree).iter().filter(|s| !s.is_virtual) {
        for change in controls::realign_writes(&tree, strip) {
            if let Change::PropertyChanged { path, name, value } = change {
                say(&format!("{} {name} = {value:?}\n", describe(Some(&tree), &path)))?;
                backend.set(path, &name, value).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
    }
    say(&format!("{count} outputs realigned\n"))
}

fn list_pads(demo: bool) -> Result<(), String> {
    use opencaster_device::pads;
    let backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    let tree = backend.tree().ok_or("the console state is not available")?;
    let buttons = pads::pad_buttons(tree).len();
    let mut out = format!("selected bank {:?}, {buttons} pad buttons\n", pads::selected_bank(tree));
    for pad in pads::pads(tree) {
        out.push_str(&format!(
            "  idx {:>2} bank {:?} slot {:?}  {:?}  {:<20} active {} file {}\n",
            pad.index,
            pad.bank(),
            pad.slot(),
            pad.kind,
            pad.name,
            pad.active,
            pad.file_path
        ));
    }
    say(&out)
}

fn list_recordings(demo: bool) -> Result<(), String> {
    use opencaster_app::pages::recordings::{clock_text, date_text, remaining_text, totals_text};
    use opencaster_app::pages::settings::size_text;
    use opencaster_device::recordings;
    let backend = if demo { demo_backend()? } else { device_backend(&mut String::new())? };
    let tree = backend.tree().ok_or("the console state is not available")?;
    let mut out = String::from("Storage\n");
    for v in recordings::volumes(tree) {
        let detail = if v.present {
            format!("{} free of {}", size_text(v.free), size_text(v.capacity))
        } else {
            "absent".into()
        };
        out.push_str(&format!(
            "  {:<10} {detail}{}\n",
            v.kind.label(),
            if v.is_rec_destination && v.present { ", recording destination" } else { "" }
        ));
    }
    let r = recordings::recorder(tree);
    out.push_str(&format!(
        "Recorder\n  state {:?} (recordState {}, requestRecordState {})  elapsed {}\n",
        r.state,
        r.state_code.map_or("-".into(), |c| c.to_string()),
        r.requested_code.map_or("-".into(), |c| c.to_string()),
        clock_text(r.elapsed_ms)
    ));
    match (r.destination, r.remaining_s) {
        (Some(kind), Some(left)) => {
            out.push_str(&format!("  destination {}, {}\n", kind.label(), remaining_text(left)))
        }
        (Some(kind), None) => out.push_str(&format!("  destination {}\n", kind.label())),
        _ => out.push_str("  no storage to record to\n"),
    }
    let list = recordings::recordings(tree);
    out.push_str(&format!("Recordings: {}\n", totals_text(recordings::totals(tree), &list)));
    let tz = jiff::tz::TimeZone::system();
    for rec in &list {
        out.push_str(&format!(
            "  {:>3}  {:<20} {:<20} {:>8}  {}\n",
            rec.uid.map_or("-".into(), |u| u.to_string()),
            rec.name,
            date_text(rec.created_ms, &tz),
            rec.duration_s.map(|d| clock_text((d * 1000.0) as i64)).unwrap_or_default(),
            rec.folder.as_deref().unwrap_or("")
        ));
    }
    say(&out)
}
