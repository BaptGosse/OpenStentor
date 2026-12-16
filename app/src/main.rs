use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use clap::CommandFactory;
use opencaster_app::api::ApiError;
use opencaster_app::api::exec::{self, Access, Context, Outcome};
use opencaster_app::api::hub::{diff, summarize};
use opencaster_app::api::local::Local;
use opencaster_app::api::midi;
use opencaster_app::api::socket::{Client, socket_path_for};
use opencaster_app::api::types::{
    ChannelInfo, ChannelRef, Command, Event, ParamDoc, RecorderInfo, RecordingsInfo, ShowEntry, StateInfo,
};
use opencaster_app::backend::Backend;
use opencaster_app::cli::{self, Action, Cli, DemoModel, Run, Task, Toggled};
use opencaster_app::worker::Link;
use opencaster_app::{gui, paths};
use opencaster_device::{SimulatedConsole, Transport};
use serde_json::Value as Json;

type AnyBackend = Backend<Box<dyn Transport>>;

const TIMEOUT: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    paths::set_demo(args.iter().any(|a| a == "--demo"));
    let result = match cli::parse(&args) {
        Ok(Action::Gui(options)) => gui::run(options).map_err(|e| e.to_string()),
        Ok(Action::Run(run)) => execute(run),
        Ok(Action::Completions(shell)) => {
            clap_complete::generate(shell, &mut Cli::command(), "opencaster", &mut io::stdout());
            Ok(())
        }
        Ok(Action::Man) => manual(),
        Err(e) => e.exit(),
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

fn manual() -> Result<(), String> {
    let mut page = Vec::new();
    clap_mangen::Man::new(Cli::command()).render(&mut page).map_err(|e| e.to_string())?;
    io::stdout().lock().write_all(&page).map_err(|e| e.to_string())
}

fn demo_backend(model: DemoModel) -> Result<AnyBackend, String> {
    let console: Box<dyn Transport> = Box::new(match model {
        DemoModel::ProII => SimulatedConsole::realistic(),
        DemoModel::Duo => SimulatedConsole::duo(),
    });
    Backend::connect(console, Some("1.7.7".into()), TIMEOUT).map_err(|e| e.to_string())
}

fn device_backend(report: &mut String) -> Result<AnyBackend, String> {
    use opencaster_device::discovery::{self, Choice, Memory};
    use opencaster_device::remedy;
    use opencaster_device::safety::{self, BootEnv, Protection};
    use opencaster_device::transport::OpenError;

    let bus = discovery::system_bus();
    if !bus.supported() {
        return Err("OpenCaster cannot reach the console on this system yet".into());
    }
    let found = bus.scan();
    let console = match discovery::choose(&found, Memory::new(&paths::state_dir()).load()) {
        Choice::Nobody => return Err(remedy::gone().to_text()),
        Choice::Ask(list) => {
            let names: Vec<String> = list.iter().map(|c| c.label()).collect();
            return Err(format!(
                "several consoles are connected:\n  {}\nUnplug the others, or start OpenCaster and choose one.",
                names.join("\n  ")
            ));
        }
        Choice::Use(console) => console.clone(),
    };
    let protection = bus.protection(&console);
    report.push_str(&format!(
        "Console:     {}\nProtection:  {}\n",
        console.label(),
        match protection {
            Protection::KernelQuirk => "active (kernel parameter)",
            Protection::Guarded => "active (the guard is listening to the console)",
            Protection::GuardStopped =>
                "missing (the guard is installed but is not listening to the console)",
            Protection::Incomplete => "incomplete (kernel parameter missing for other USB modes)",
            Protection::SharedReader => "missing (another program keeps the console open for now)",
            Protection::SystemDrains => "provided by the system",
            Protection::Unprotected => "missing",
        }
    ));
    if !protection.is_safe() {
        return Err(format!(
            "freeze protection is not active, so OpenCaster will not open the console.\n{}",
            safety::refusal_remedy(&BootEnv::probe(), protection, &console.node, &console.protection_ids())
                .to_text()
        ));
    }
    if let Some(advice) = safety::advice(&BootEnv::probe(), protection, console.product_id) {
        report.push_str(&format!("Warning:     {}\n", advice.to_text()));
    }
    let transport = bus.open(&console).map_err(|e| match e {
        OpenError::NoAccess => remedy::no_access().to_text(),
        OpenError::Busy => remedy::busy(&bus.holders(&console)).to_text(),
        OpenError::Gone => remedy::gone().to_text(),
        other => other.to_string(),
    })?;
    Backend::connect(transport, console.firmware.clone(), TIMEOUT).map_err(|e| e.to_string())
}

/// The running application, or a console opened by this process.
enum Caller {
    Remote(Client),
    Direct { local: Box<Local<Box<dyn Transport>>>, report: String },
}

impl Caller {
    fn open(demo: Option<DemoModel>) -> Result<Caller, String> {
        match Client::connect(&socket_path_for(demo)) {
            Ok(client) => Ok(Caller::Remote(client)),
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                Caller::direct(demo)
            }
            Err(e) => Err(format!("cannot reach the running OpenCaster: {e}")),
        }
    }

    fn direct(demo: Option<DemoModel>) -> Result<Caller, String> {
        let mut report = String::new();
        let (backend, link) = if let Some(model) = demo {
            (demo_backend(model)?, Link::Demo)
        } else {
            match device_backend(&mut report) {
                Ok(b) => (b, Link::Connected),
                Err(e) => {
                    say(&report)?;
                    return Err(e);
                }
            }
        };
        Ok(Caller::Direct { local: Box::new(Local::new(backend, paths::shows_dir(), link)), report })
    }

    /// A console this process holds alone; refused while the application holds it.
    fn exclusive(demo: Option<DemoModel>, why: &str) -> Result<Local<Box<dyn Transport>>, String> {
        match Caller::open(demo)? {
            Caller::Direct { local, report } => {
                say(&report)?;
                Ok(*local)
            }
            Caller::Remote(_) => Err(format!("{why}; close OpenCaster first")),
        }
    }

    fn call(&mut self, command: &Command) -> Result<Json, ApiError> {
        match self {
            Caller::Remote(client) => client.call(command),
            Caller::Direct { local, .. } => local.call(command),
        }
    }

    fn report(&self) -> &str {
        match self {
            Caller::Remote(_) => "",
            Caller::Direct { report, .. } => report,
        }
    }
}

fn typed<T: serde::de::DeserializeOwned>(value: &Json) -> Result<T, String> {
    serde_json::from_value(value.clone()).map_err(|e| format!("unexpected answer: {e}"))
}

fn flags(parts: &[(bool, &str)]) -> String {
    parts.iter().filter(|(on, _)| *on).map(|(_, t)| *t).collect::<Vec<_>>().join(" ")
}

fn recorder_line(r: &RecorderInfo) -> String {
    use opencaster_app::pages::recordings::{clock_text, remaining_text};
    let mut out = format!("{}  elapsed {}", r.state, clock_text(r.elapsed_ms));
    match (&r.destination, r.remaining_s) {
        (Some(dest), Some(left)) => out.push_str(&format!("  destination {dest}, {}", remaining_text(left))),
        (Some(dest), None) => out.push_str(&format!("  destination {dest}")),
        _ => out.push_str("  no storage to record to"),
    }
    out
}

fn channel_line(c: &ChannelInfo) -> String {
    format!(
        "  {:>2}  {:<4} {:<12} level {:.3}  {}\n",
        c.channel,
        c.label,
        c.name,
        c.level,
        flags(&[(c.muted, "muted"), (c.listening, "listening")])
    )
}

fn format_state(state: &StateInfo) -> String {
    let mut out = format!(
        "Console:     {}\nFirmware:    {}\nShow:        {}\nConnection:  {}\nRecorder:    {}\nFaders:      {}\n",
        state.console.device,
        state.console.firmware.as_deref().unwrap_or("unknown"),
        state.console.show,
        state.connection.state,
        recorder_line(&state.recorder),
        state.channels.len()
    );
    state.channels.iter().for_each(|c| out.push_str(&channel_line(c)));
    out
}

fn format_recordings(info: &RecordingsInfo) -> String {
    use opencaster_app::pages::recordings::{clock_text, date_text};
    use opencaster_app::pages::settings::size_text;
    let mut out = String::from("Storage\n");
    for v in &info.volumes {
        let detail = if v.present {
            format!("{} free of {}", size_text(v.free), size_text(v.capacity))
        } else {
            "absent".into()
        };
        out.push_str(&format!(
            "  {:<10} {detail}{}\n",
            v.kind,
            if v.destination { ", recording destination" } else { "" }
        ));
    }
    out.push_str(&format!("Recorder\n  {}\n", recorder_line(&info.recorder)));
    out.push_str(&format!("Recordings: {}\n", info.recordings.len()));
    let tz = jiff::tz::TimeZone::system();
    for rec in &info.recordings {
        out.push_str(&format!(
            "  {:>3}  {:<20} {:<20} {:>8}  {}\n",
            rec.uid.map_or("-".into(), |u| u.to_string()),
            rec.name,
            date_text(rec.created_ms, &tz),
            rec.duration_s.map(|d| clock_text((d * 1000.0) as i64)).unwrap_or_default(),
            rec.folder.as_deref().unwrap_or("")
        ));
    }
    out
}

fn confirmation(command: &Command) -> String {
    match command {
        Command::ChannelMute { channel, muted } => {
            format!("Channel {channel} {}.", if *muted { "muted" } else { "unmuted" })
        }
        Command::ChannelListen { channel, on } => {
            format!("Listen {} for channel {channel}.", if *on { "on" } else { "off" })
        }
        Command::ChannelLevel { channel, level } => format!("Channel {channel} level set to {level:.2}."),
        Command::PadPress { bank, pad } => format!("Pad {pad} of bank {bank} pressed."),
        Command::BankSelect { bank } => format!("Bank {bank} selected."),
        Command::BankStep { .. } => "Bank changed.".into(),
        Command::RecorderStart => "Recording started.".into(),
        Command::RecorderPause => "Recording paused.".into(),
        Command::RecorderResume => "Recording resumed.".into(),
        Command::RecorderStop => "Recording stopped.".into(),
        Command::RecorderMarker => "Marker dropped.".into(),
        Command::ParamSet { name, .. } => format!("{name} set."),
        Command::RawSet { .. } => "Written.".into(),
        Command::MidiNote { .. } => "Note played.".into(),
        Command::AppShow => "The window is shown.".into(),
        _ => "Done.".into(),
    }
}

fn plain(value: &Json) -> String {
    match value {
        Json::String(s) => s.clone(),
        Json::Null => "-".into(),
        other => other.to_string(),
    }
}

fn format_result(command: &Command, value: &Json) -> Result<String, String> {
    Ok(match command {
        Command::State => format_state(&typed(value)?),
        Command::Channels => typed::<Vec<ChannelInfo>>(value)?.iter().map(channel_line).collect(),
        Command::Recordings => format_recordings(&typed(value)?),
        Command::Recorder => format!("{}\n", recorder_line(&typed(value)?)),
        Command::Pads => {
            let mut out = String::new();
            for pad in typed::<Vec<opencaster_app::api::types::PadInfo>>(value)? {
                out.push_str(&format!(
                    "  bank {} pad {}  {:<8} {:<20} active {} file {}\n",
                    pad.bank, pad.pad, pad.kind, pad.name, pad.active, pad.file
                ));
            }
            out
        }
        Command::Shows => {
            let mut out = String::new();
            for show in typed::<Vec<ShowEntry>>(value)? {
                out.push_str(&format!(
                    "  {:<26} {:<30} {}{}\n",
                    show.exported_at.as_deref().unwrap_or("-"),
                    show.name,
                    show.path.as_deref().unwrap_or(&show.file),
                    if show.credentials_removed { "" } else { "  (with credentials)" }
                ));
            }
            out
        }
        Command::ParamList => {
            let mut out = String::new();
            for p in typed::<Vec<ParamDoc>>(value)? {
                out.push_str(&format!(
                    "  {:<26} {:<8} {:<10} {}\n",
                    p.name,
                    p.kind,
                    if p.writable { "read/write" } else { "read-only" },
                    p.description
                ));
            }
            out
        }
        Command::ParamGet { .. } => format!("{}\n", plain(value)),
        Command::RawGet { .. } => format!("{}\n", plain(value.get("value").unwrap_or(&Json::Null))),
        Command::Version => format!(
            "API version {}, OpenCaster {}\n",
            plain(&value["api_version"]),
            plain(&value["app_version"])
        ),
        Command::ShowSave { .. } => {
            format!("{}\n", plain(value.get("path").filter(|p| !p.is_null()).unwrap_or(&value["file"])))
        }
        other => format!("{}\n", confirmation(other)),
    })
}

fn print_value(run: &Run, command: &Command, value: &Json) -> Result<(), String> {
    if run.json {
        say(&format!("{}\n", serde_json::to_string_pretty(value).map_err(|e| e.to_string())?))
    } else {
        say(&format_result(command, value)?)
    }
}

fn hint(error: ApiError) -> String {
    error.message
}

fn find_channel<'a>(channels: &'a [ChannelInfo], channel: &ChannelRef) -> Option<&'a ChannelInfo> {
    match channel {
        ChannelRef::Number(n) => channels.iter().find(|c| u32::from(c.channel) == *n),
        ChannelRef::Name(name) => {
            let wanted = name.to_lowercase();
            channels.iter().find(|c| c.label.to_lowercase() == wanted || c.name.to_lowercase() == wanted)
        }
    }
}

fn execute(run: Run) -> Result<(), String> {
    match &run.task {
        Task::Call(command) => {
            let mut caller = Caller::open(run.demo)?;
            let value = caller.call(command).map_err(hint);
            if !run.json && matches!(command, Command::State) {
                say(caller.report())?;
            }
            print_value(&run, command, &value?)
        }
        Task::Toggle { channel, what } => {
            let mut caller = Caller::open(run.demo)?;
            let channels: Vec<ChannelInfo> = typed(&caller.call(&Command::Channels).map_err(hint)?)?;
            let current =
                find_channel(&channels, channel).ok_or_else(|| format!("no channel matches {channel}"))?;
            let command = match what {
                Toggled::Mute => Command::ChannelMute { channel: channel.clone(), muted: !current.muted },
                Toggled::Listen => {
                    Command::ChannelListen { channel: channel.clone(), on: !current.listening }
                }
            };
            let value = caller.call(&command).map_err(hint)?;
            print_value(&run, &command, &value)
        }
        Task::Watch(params) => watch(&run, params),
        Task::Realign => realign(run.demo),
        Task::RawWatch => raw_watch(run.demo),
        Task::RawResync { repeat } => raw_resync(run.demo, *repeat),
        Task::MidiDevices => match midi::find_device() {
            Some(path) => say(&format!("RØDECaster Pro II MIDI port: {}\n", path.display())),
            None => Err("the console's MIDI port was not found; check that it is connected over USB".into()),
        },
        Task::MidiMonitor => midi_monitor(),
    }
}

fn format_event(event: &Event) -> String {
    match event {
        Event::Connection(c) => format!("connection {} {}\n", c.state, c.detail),
        Event::Channel(c) => format!(
            "channel {} ({}) level {:.3} {}\n",
            c.channel,
            c.label,
            c.level,
            flags(&[(c.muted, "muted"), (c.listening, "listening")])
        ),
        Event::Pad { bank, pad, name, active } => {
            format!("pad bank {bank} pad {pad} {name:?} {}\n", if *active { "active" } else { "idle" })
        }
        Event::Bank { bank } => format!("bank {bank}\n"),
        Event::Recorder(r) => format!("recorder {}\n", recorder_line(r)),
        Event::Meters(m) => format!(
            "meters main {:.1} dB, channels {}\n",
            m.main.peak_db,
            m.channels.iter().map(|c| format!("{:.0}", c.peak_db)).collect::<Vec<_>>().join(" ")
        ),
    }
}

fn print_event(run: &Run, event: &Event) -> Result<(), String> {
    if run.json {
        say(&format!("{}\n", serde_json::to_string(event).map_err(|e| e.to_string())?))
    } else {
        say(&format_event(event))
    }
}

fn watch(run: &Run, params: &opencaster_app::api::types::SubscribeParams) -> Result<(), String> {
    let subscribe = Command::Subscribe(params.clone());
    match Caller::open(run.demo)? {
        Caller::Remote(mut client) => {
            client.call(&subscribe).map_err(hint)?;
            client.set_timeout(None).map_err(|e| e.to_string())?;
            say("Watching OpenCaster, press Ctrl+C to stop.\n")?;
            while let Some(message) = client.read_message().map_err(hint)? {
                if let Some(event) =
                    message.get("params").and_then(|p| serde_json::from_value::<Event>(p.clone()).ok())
                {
                    print_event(run, &event)?;
                }
            }
            Err("OpenCaster closed the connection".into())
        }
        Caller::Direct { mut local, report } => {
            say(&report)?;
            let snap = local.snapshot();
            let dir = paths::shows_dir();
            let ctx = Context { access: Access::Local, shows_dir: &dir };
            let Ok(Outcome::Subscribe(filter)) = exec::run(&subscribe, &snap, &ctx) else {
                return Err("these filters do not match this console".into());
            };
            say("Watching the console, press Ctrl+C to stop. Audio levels need the running application.\n")?;
            let mut before = summarize(&local.snapshot().state);
            loop {
                local.backend.pump(Duration::from_millis(200)).map_err(|e| e.to_string())?;
                let after = summarize(&local.snapshot().state);
                for event in diff(&before, &after).iter().filter(|e| filter.wants(e)) {
                    print_event(run, event)?;
                }
                before = after;
            }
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

/// Asks for the whole state again, `repeat` times on the same connection. When that is more than
/// once, then listens for a while: a console that answered each request with one more subscription
/// would send every change several times.
fn raw_resync(demo: Option<DemoModel>, repeat: u32) -> Result<(), String> {
    use opencaster_device::Event as DeviceEvent;
    use opencaster_device::restore::execute::resync;
    const LISTEN: Duration = Duration::from_secs(10);
    let mut local = Caller::exclusive(demo, "a new synchronisation needs the console to itself")?;
    for _ in 0..repeat.max(1) {
        let before = local.backend.tree().cloned();
        let started = std::time::Instant::now();
        resync(local.backend.session_mut(), Duration::from_secs(10)).map_err(|e| e.to_string())?;
        let same = before.as_ref() == local.backend.tree();
        say(&format!(
            "Full state received again in {} ms, {}.\n",
            started.elapsed().as_millis(),
            if same { "identical" } else { "with changes" }
        ))?;
    }
    if repeat < 2 {
        return Ok(());
    }
    say("Listening for 10 seconds: move a fader and press a pad.\n")?;
    let started = std::time::Instant::now();
    let (mut received, mut twice, mut last) = (0u32, 0u32, None);
    while started.elapsed() < LISTEN {
        for event in local.backend.events(Duration::from_millis(200)).map_err(|e| e.to_string())? {
            if let DeviceEvent::Changed(change) = event {
                received += 1;
                twice += u32::from(last.as_ref() == Some(&change));
                last = Some(change);
            }
        }
    }
    say(&format!("{received} changes received, {twice} of them twice.\n"))
}

fn raw_watch(demo: Option<DemoModel>) -> Result<(), String> {
    use opencaster_device::Event as DeviceEvent;
    use opencaster_protocol::Change;
    let mut local = Caller::exclusive(demo, "watching raw changes needs the console to itself")?;
    say("Watching the console, press Ctrl+C to stop.\n")?;
    loop {
        for event in local.backend.events(Duration::from_millis(200)).map_err(|e| e.to_string())? {
            let line = match event {
                DeviceEvent::Changed(Change::PropertyChanged { path, name, value }) => {
                    format!("{} {name} = {value:?}\n", describe(local.backend.tree(), &path))
                }
                DeviceEvent::Changed(other) => format!("{other:?}\n"),
                DeviceEvent::FullSync => "full sync\n".into(),
                DeviceEvent::Name(n) => format!("name {n}\n"),
            };
            say(&line)?;
        }
    }
}

fn realign(demo: Option<DemoModel>) -> Result<(), String> {
    use opencaster_device::controls;
    use opencaster_protocol::Change;
    let mut local = Caller::exclusive(demo, "realigning needs the console to itself")?;
    let tree = local.backend.tree().cloned().ok_or("the console state is not available")?;
    let mut count = 0;
    for strip in controls::strips(&tree).iter().filter(|s| !s.is_virtual) {
        for change in controls::realign_writes(&tree, strip) {
            if let Change::PropertyChanged { path, name, value } = change {
                say(&format!("{} {name} = {value:?}\n", describe(Some(&tree), &path)))?;
                local.backend.set(path, &name, value).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
    }
    say(&format!("{count} outputs realigned\n"))
}

fn midi_monitor() -> Result<(), String> {
    let path =
        midi::find_device().ok_or("the console's MIDI port was not found; check the USB connection")?;
    say(&format!("Listening on {}, press Ctrl+C to stop.\n", path.display()))?;
    let stop = AtomicBool::new(false);
    midi::read_messages(&path, &stop, |m| {
        let _ = say(&format!(
            "{:?} channel {} number {} value {}\n",
            m.kind, m.channel, m.number, m.value
        ));
    })
    .map_err(|e| format!("cannot read the MIDI port: {e} (another program may be using it, such as OpenCaster with MIDI bindings)"))
}
