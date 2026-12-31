use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use clap::CommandFactory;
use openstentor_app::api::ApiError;
use openstentor_app::api::exec::{self, Access, Context, Outcome};
use openstentor_app::api::hub::{diff, summarize};
use openstentor_app::api::local::Local;
use openstentor_app::api::midi;
use openstentor_app::api::roster::named;
use openstentor_app::api::socket::{Client, socket_path};
use openstentor_app::api::types::{
    ChannelInfo, ChannelRef, Command, ConsoleEntry, Event, MixInfo, MixesInfo, ParamDoc, RecorderInfo,
    RecordingsInfo, ShowEntry, StateInfo,
};
use openstentor_app::backend::Backend;
use openstentor_app::channel_names::Names;
use openstentor_app::cli::{self, Action, Cli, DemoModel, Run, Task, Toggled};
use openstentor_app::consoles::{self, Bases, Registry};
use openstentor_app::worker::Link;
use openstentor_app::{guests, gui, paths, platform, portable, update};
use openstentor_device::discovery::{self, Bus, Console};
use openstentor_device::place::{Census, Owner};
use openstentor_device::remedy;
use openstentor_device::safety::{self, BootEnv, Protection};
use openstentor_device::transport::OpenError;
use openstentor_device::{SimulatedConsole, Transport};
use serde_json::Value as Json;

type AnyBackend = Backend<Box<dyn Transport>>;
type Connected = (std::sync::Arc<dyn Bus>, Registry, Vec<Console>, Vec<String>);

const TIMEOUT: Duration = Duration::from_secs(5);

pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    paths::set_demo(args.iter().any(|a| a == "--demo"));
    if let Some(note) = portable::refusal() {
        eprintln!("openstentor: {note}");
    }
    for problem in paths::adopt_former_folders().into_iter().chain(paths::adopt_unpackaged_data()) {
        eprintln!("openstentor: the former folder could not be copied: {problem}");
    }
    let result = match cli::parse(&args) {
        Ok(Action::Gui(options)) => gui::run(options).map_err(|e| {
            platform::report_failure(&e.to_string());
            e.to_string()
        }),
        Ok(Action::Play { file, from }) => platform::play(&file, from).map_err(|e| e.to_string()),
        Ok(Action::Run(run)) => execute(run),
        Ok(Action::CheckUpdate { simulation, json }) => check_update(simulation, json),
        Ok(Action::GuestInvite { open, json }) => guest_invite(open, json),
        Ok(Action::Completions(shell)) => {
            clap_complete::generate(shell, &mut Cli::command(), "openstentor", &mut io::stdout());
            Ok(())
        }
        Ok(Action::Man) => manual(),
        Err(e) => e.exit(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("openstentor: {e}");
            ExitCode::FAILURE
        }
    }
}

fn say(text: &str) -> Result<(), String> {
    io::stdout().lock().write_all(text.as_bytes()).map_err(|e| e.to_string())
}

/// Looks once for a newer version and prints the result. Fails only when it could not look.
fn check_update(simulation: Option<update::Simulation>, json: bool) -> Result<(), String> {
    let (found, install) = update::check(simulation);
    let verdict = found.map_err(update::failure_sentence)?;
    if json {
        let how = if install.managed() { "package-manager" } else { "download" };
        let line = serde_json::json!({
            "current": verdict.current,
            "latest": verdict.latest,
            "newer": verdict.newer,
            "install": how,
        });
        return say(&format!("{line}\n"));
    }
    say(&format!("{}\n", update::sentence(&verdict, install)))?;
    if verdict.newer && !install.managed() {
        say(&format!(
            "{}\n",
            openstentor_i18n::tr!("Download page: {address}", address = update::DOWNLOADS)
        ))?;
    }
    Ok(())
}

/// Makes a room, prints the two links and opens the host's.
fn guest_invite(open: bool, json: bool) -> Result<(), String> {
    let invite = guests::new_invite()?;
    if json {
        let line = serde_json::json!({
            "room": invite.room,
            "guest": invite.guest_link,
            "host": invite.host_link,
        });
        say(&format!("{line}\n"))?;
    } else {
        say(&guests::describe(&invite))?;
    }
    if open {
        guests::open_host(&invite)?;
    }
    Ok(())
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

/// What the command line asks for and how much it can cost on the wrong console.
struct Wanted<'a> {
    demo: &'a [DemoModel],
    console: Option<&'a str>,
    cannot_be_undone: bool,
}

impl<'a> Wanted<'a> {
    fn of(run: &'a Run) -> Wanted<'a> {
        let cannot_be_undone = match &run.task {
            Task::Call(command) => command.cannot_be_undone(),
            Task::Realign | Task::RecordToggle => true,
            _ => false,
        };
        Wanted { demo: &run.demo, console: run.console.as_deref(), cannot_be_undone }
    }

    /// The position of the one console to use among those called `names`, whose keys are `keys`.
    /// `last` is the one used last.
    fn choose(&self, names: &[String], keys: &[String], last: Option<usize>) -> Result<usize, String> {
        let list = || {
            let lines = names.iter().enumerate().map(|(i, n)| format!("\n  {}  {n}", i + 1));
            lines.collect::<String>()
        };
        if let Some(wanted) = self.console {
            let names: Vec<Vec<String>> = names.iter().map(|n| vec![n.clone()]).collect();
            let keys: Vec<Option<String>> = keys.iter().cloned().map(Some).collect();
            let found = named(wanted.trim(), &names, &keys);
            return match found.as_slice() {
                [one] => Ok(*one),
                _ => Err(format!("\"{wanted}\" does not name one console. Those connected are:{}", list())),
            };
        }
        match (names.len(), last) {
            (1, _) => Ok(0),
            (_, Some(last)) if !self.cannot_be_undone => Ok(last),
            _ => Err(format!(
                "several consoles are connected:{}\nSay which one this command is for with --console.",
                list()
            )),
        }
    }
}

/// The consoles connected now, with the names the user gave them.
fn connected() -> Result<Connected, String> {
    let bus = discovery::system_bus();
    if !bus.supported() {
        return Err("OpenStentor cannot reach the console on this system yet".into());
    }
    let registry = Registry::open(Bases::system());
    let found = bus.scan();
    let named: Vec<(String, String)> = found
        .iter()
        .map(|c| (registry.given_name(c.key()).unwrap_or_else(|| c.name()), format!("usb {}", c.port)))
        .collect();
    let names = consoles::labels(&named);
    Ok((bus, registry, found, names))
}

fn device_backend(wanted: &Wanted, report: &mut String) -> Result<(AnyBackend, Owner), String> {
    let (bus, registry, found, names) = connected()?;
    if found.is_empty() {
        return Err(remedy::gone().to_text());
    }
    let keys: Vec<String> = found.iter().map(|c| c.key().to_hex()).collect();
    let last = registry.last().and_then(|key| found.iter().position(|c| c.key() == key));
    let console = found[wanted.choose(&names, &keys, last)?].clone();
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
            Protection::HeldOpen => "OpenStentor keeps reading the console until it quits",
            Protection::Unprotected => "missing",
        }
    ));
    let census = Census::default();
    census.note(&found);
    let consoles = census.product_ids();
    if !protection.is_safe() {
        return Err(format!(
            "freeze protection is not active, so OpenStentor will not open the console.\n{}",
            safety::refusal_remedy(&BootEnv::probe(), protection, &console.node, &consoles).to_text()
        ));
    }
    if let Some(advice) = safety::advice(&BootEnv::probe(), protection, console.product_id, &consoles) {
        report.push_str(&format!("Warning:     {}\n", advice.to_text()));
    }
    let transport = bus.open(&console).map_err(|e| match e {
        OpenError::NoAccess => remedy::no_access().to_text(),
        OpenError::Busy => remedy::busy(&bus.holders(&console)).to_text(),
        OpenError::Gone => remedy::gone().to_text(),
        other => other.to_string(),
    })?;
    let mut backend =
        Backend::connect(transport, console.firmware.clone(), TIMEOUT).map_err(|e| e.to_string())?;
    let home = registry.meet(&console);
    backend.set_names(Names::in_folder(&home.config));
    Ok((backend, Owner::new(bus, census, console)))
}

/// The running application, or a console opened by this process.
enum Caller {
    Remote { client: Client, console: Option<String> },
    Direct { local: Box<Local<Box<dyn Transport>>>, report: String },
}

/// Connects to the running application, and says which copy it is when it keeps its files elsewhere than
/// this program.
fn reach(demo: &[DemoModel]) -> io::Result<Client> {
    let mut client = Client::connect(&socket_path(demo))?;
    if let Some(program) = client.other_copy() {
        eprintln!(
            "openstentor: another copy of OpenStentor answers, {program}; this one keeps its files in {}",
            paths::data_dir().display()
        );
    }
    Ok(client)
}

impl Caller {
    fn open(wanted: &Wanted) -> Result<Caller, String> {
        match reach(wanted.demo) {
            Ok(client) => Ok(Caller::Remote { client, console: wanted.console.map(str::to_string) }),
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                Caller::direct(wanted)
            }
            Err(e) => Err(format!("cannot reach the running OpenStentor: {e}")),
        }
    }

    fn direct(wanted: &Wanted) -> Result<Caller, String> {
        let mut report = String::new();
        let (backend, link, owner) = if wanted.demo.is_empty() {
            match device_backend(wanted, &mut report) {
                Ok((backend, owner)) => (backend, Link::Connected, Some(owner)),
                Err(e) => {
                    say(&report)?;
                    return Err(e);
                }
            }
        } else {
            let names: Vec<String> = wanted.demo.iter().map(|m| m.name().to_string()).collect();
            let model = wanted.demo[wanted.choose(&names, &[], Some(0))?];
            (demo_backend(model)?, Link::Demo, None)
        };
        let local = Box::new(Local::new(backend, paths::shows_dir(), link, owner));
        Ok(Caller::Direct { local, report })
    }

    /// A console this process holds alone; refused while the application holds it.
    fn exclusive(wanted: &Wanted, why: &str) -> Result<Local<Box<dyn Transport>>, String> {
        match Caller::open(wanted)? {
            Caller::Direct { local, report } => {
                say(&report)?;
                Ok(*local)
            }
            Caller::Remote { .. } => Err(format!("{why}; close OpenStentor first")),
        }
    }

    fn call(&mut self, command: &Command) -> Result<Json, ApiError> {
        match self {
            Caller::Remote { client, console } => {
                if matches!(command, Command::PadSave { .. }) {
                    let wait = openstentor_app::api::dispatch::PAD_SAVE_TIMEOUT + Duration::from_secs(30);
                    let _ = client.set_timeout(Some(wait));
                }
                client.call_on(console.as_deref(), command)
            }
            Caller::Direct { local, .. } => local.call(command),
        }
    }

    /// Names the console shown now in every later request of a command that reads a console before it
    /// writes: the write never reaches another console shown meanwhile.
    fn pin(&mut self) -> Result<(), String> {
        if let Caller::Remote { client, console: console @ None } = self {
            *console = Some(client.shown_console().map_err(hint)?.ok_or("no console is known yet")?);
        }
        Ok(())
    }

    fn report(&self) -> &str {
        match self {
            Caller::Remote { .. } => "",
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

fn mix_line(mix: &MixInfo) -> String {
    let heard: Vec<&str> =
        mix.channels.iter().filter(|c| c.in_mix && !c.muted).map(|c| c.source.as_str()).collect();
    let effects: Vec<&str> = mix.effects.iter().filter(|e| e.on).map(|e| e.effect.as_str()).collect();
    let listed = |words: &[&str]| if words.is_empty() { "none".to_string() } else { words.join(", ") };
    let offered = match (&mix.microphone, mix.offer) {
        (Some(name), true) => format!("  microphone \"{name}\""),
        (None, true) => "  offered".to_string(),
        _ => String::new(),
    };
    format!("{}  {}  channels {}  effects {}{offered}\n", mix.id, mix.name, listed(&heard), listed(&effects))
}

fn recorder_line(r: &RecorderInfo) -> String {
    use openstentor_app::pages::recordings::{clock_text, remaining_text};
    let mut out = format!("{}  elapsed {}", r.state, clock_text(r.elapsed_ms));
    match (&r.destination, r.remaining_s) {
        (Some(dest), Some(left)) => out.push_str(&format!("  destination {dest}, {}", remaining_text(left))),
        (Some(dest), None) => out.push_str(&format!("  destination {dest}")),
        _ => out.push_str("  no storage to record to"),
    }
    out
}

fn channel_line(c: &ChannelInfo) -> String {
    let shown = if c.title.is_empty() { c.name.clone() } else { format!("{} ({})", c.title, c.name) };
    format!(
        "  {:>2}  {:<4} {:<12} level {:.3}  {}\n",
        c.channel,
        c.label,
        shown,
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
    use openstentor_app::pages::recordings::{clock_text, date_text};
    use openstentor_app::pages::settings::size_text;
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
        Command::PadSave { bank, pad, .. } => format!("The sound of pad {pad} of bank {bank} is saved."),
        Command::BankSelect { bank } => format!("Bank {bank} selected."),
        Command::BankStep { .. } => "Bank changed.".into(),
        Command::RecorderStart => "Recording started.".into(),
        Command::RecorderPause => "Recording paused.".into(),
        Command::RecorderResume => "Recording resumed.".into(),
        Command::RecorderStop => "Recording stopped.".into(),
        Command::RecorderMarker => "Marker dropped.".into(),
        Command::RecordingPlay { uid } => format!("Recording {uid} plays."),
        Command::RecordingPause { .. } => "Playback paused.".into(),
        Command::RecordingResume { .. } => "Playback resumed.".into(),
        Command::RecordingStop { .. } => "Playback stopped.".into(),
        Command::RecordingSeek { seconds, .. } => format!("Moved to {seconds:.1} s."),
        Command::RecordingDelete { uids, .. } if uids.len() == 1 => "1 recording deleted.".into(),
        Command::RecordingDelete { uids, .. } => format!("{} recordings deleted.", uids.len()),
        Command::ParamSet { name, .. } => format!("{name} set."),
        Command::RawSet { .. } => "Written.".into(),
        Command::MidiNote { .. } => "Note played.".into(),
        Command::AppShow => "The window is shown.".into(),
        Command::SoundPlay { name } => format!("{name} pressed."),
        Command::SoundStop { name: Some(name) } => format!("{name} stopped."),
        Command::SoundStop { name: None } => "Every sound is stopped.".into(),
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

fn format_sounds(value: &Json) -> String {
    let mut out = String::new();
    for page in value["pages"].as_array().into_iter().flatten() {
        let name = page["name"]
            .as_str()
            .filter(|n| !n.is_empty())
            .map_or_else(|| format!("Page {}", plain(&page["page"])), str::to_string);
        out.push_str(&format!("{name}\n"));
        for tile in page["tiles"].as_array().into_iter().flatten() {
            let state = flags(&[
                (tile["playing"].as_bool() == Some(true), "playing"),
                (tile["gone"].as_bool() == Some(true), "sound gone"),
            ]);
            out.push_str(&format!(
                "  {:<28} {:<8} {:>3}%  {state}\n",
                plain(&tile["name"]),
                plain(&tile["mode"]),
                plain(&tile["volume"])
            ));
        }
    }
    if out.is_empty() { "The soundboard is empty.\n".into() } else { out }
}

fn format_result(command: &Command, value: &Json) -> Result<String, String> {
    Ok(match command {
        Command::State => format_state(&typed(value)?),
        Command::Consoles => {
            let mut out = String::new();
            for c in typed::<Vec<ConsoleEntry>>(value)? {
                out.push_str(&format!(
                    "  {}  {:<32} {:<20} {:<12} {}{}\n",
                    c.number,
                    c.name,
                    c.model,
                    c.state,
                    c.key.unwrap_or_default(),
                    if c.shown { "  (shown)" } else { "" }
                ));
            }
            if out.is_empty() { "No console is connected.\n".into() } else { out }
        }
        Command::Channels => typed::<Vec<ChannelInfo>>(value)?.iter().map(channel_line).collect(),
        Command::Recordings => format_recordings(&typed(value)?),
        Command::Recorder => format!("{}\n", recorder_line(&typed(value)?)),
        Command::Pads => {
            let mut out = String::new();
            for pad in typed::<Vec<openstentor_app::api::types::PadInfo>>(value)? {
                out.push_str(&format!(
                    "  bank {} pad {}  {:<8} {:<20} active {} file {}\n",
                    pad.bank, pad.pad, pad.kind, pad.name, pad.active, pad.file
                ));
            }
            out
        }
        Command::Sounds => format_sounds(value),
        Command::Mixes => typed::<MixesInfo>(value)?.mixes.iter().map(mix_line).collect(),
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
            "API version {}, OpenStentor {}\n",
            plain(&value["api_version"]),
            plain(&value["app_version"])
        ),
        Command::ShowSave { .. } => {
            format!("{}\n", plain(value.get("path").filter(|p| !p.is_null()).unwrap_or(&value["file"])))
        }
        Command::PadSave { .. } => {
            let mut out = String::new();
            for file in value["files"].as_array().into_iter().flatten() {
                out.push_str(&format!("{}\n", plain(file)));
            }
            for left in value["skipped"].as_array().into_iter().flatten() {
                out.push_str(&format!("not saved: {}: {}\n", plain(&left["name"]), plain(&left["reason"])));
            }
            out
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
            let wanted = name.trim().to_lowercase();
            let by = |keep: &dyn Fn(&ChannelInfo) -> bool| channels.iter().find(|c| keep(c));
            by(&|c| c.label.to_lowercase() == wanted)
                .or_else(|| by(&|c| !c.title.is_empty() && c.title.to_lowercase() == wanted))
                .or_else(|| by(&|c| c.name.to_lowercase() == wanted))
        }
    }
}

/// The consoles connected now, when no application is there to say.
fn list_consoles(run: &Run) -> Result<Json, String> {
    let entry = |(i, (name, model, key)): (usize, (String, String, Option<String>))| ConsoleEntry {
        number: i as u32 + 1,
        name,
        model,
        key,
        state: "not_open".into(),
        shown: false,
    };
    let consoles: Vec<(String, String, Option<String>)> = if run.demo.is_empty() {
        let (_, _, found, names) = connected()?;
        names.into_iter().zip(found).map(|(n, c)| (n, c.name(), Some(c.key().to_hex()))).collect()
    } else {
        run.demo.iter().map(|m| (m.name().to_string(), m.name().to_string(), None)).collect()
    };
    let list: Vec<ConsoleEntry> = consoles.into_iter().enumerate().map(entry).collect();
    serde_json::to_value(list).map_err(|e| e.to_string())
}

fn execute(run: Run) -> Result<(), String> {
    let run = &run;
    match &run.task {
        Task::Call(Command::Consoles) => {
            let value = match reach(&run.demo) {
                Ok(mut client) => client.call(&Command::Consoles).map_err(hint)?,
                Err(_) => list_consoles(run)?,
            };
            print_value(run, &Command::Consoles, &value)
        }
        Task::Call(command) if openstentor_app::api::tiles::is_tile_command(command) => {
            let value = match reach(&run.demo) {
                Ok(mut client) => client.call(command).map_err(hint)?,
                Err(_) if *command == Command::Sounds => {
                    openstentor_app::api::tiles::answer(command, Access::Local)
                        .unwrap_or(Ok(Json::Null))
                        .map_err(hint)?
                }
                Err(_) => {
                    return Err("the sounds of the soundboard play from the application, and it is not running: open OpenStentor first".into());
                }
            };
            print_value(run, command, &value)
        }
        Task::Call(command) => {
            let mut caller = Caller::open(&Wanted::of(run))?;
            let value = caller.call(command).map_err(hint);
            if !run.json && matches!(command, Command::State) {
                say(caller.report())?;
            }
            print_value(run, command, &value?)
        }
        Task::Toggle { channel, what } => {
            let mut caller = Caller::open(&Wanted::of(run))?;
            caller.pin()?;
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
            print_value(run, &command, &value)
        }
        Task::RecordToggle => {
            let mut caller = Caller::open(&Wanted::of(run))?;
            let recorder: RecorderInfo = typed(&caller.call(&Command::Recorder).map_err(hint)?)?;
            let command = match recorder.state.as_str() {
                "idle" => Command::RecorderStart,
                "recording" | "paused" => Command::RecorderStop,
                other => return Err(format!("the recorder cannot be toggled while it is {other}")),
            };
            let value = caller.call(&command).map_err(hint)?;
            print_value(run, &command, &value)
        }
        Task::MuteAll(state) => {
            let mut caller = Caller::open(&Wanted::of(run))?;
            caller.pin()?;
            let channels: Vec<ChannelInfo> = typed(&caller.call(&Command::Channels).map_err(hint)?)?;
            let muted = match state {
                cli::Switch::On => true,
                cli::Switch::Off => false,
                cli::Switch::Toggle => !channels.iter().all(|c| c.muted),
            };
            let mut last = None;
            for channel in channels.iter().filter(|c| c.muted != muted) {
                let command =
                    Command::ChannelMute { channel: ChannelRef::Number(u32::from(channel.channel)), muted };
                last = Some((caller.call(&command).map_err(hint)?, command));
            }
            match last {
                Some((value, command)) => print_value(run, &command, &value),
                None => {
                    say(if muted { "Every channel is muted already.\n" } else { "No channel is muted.\n" })
                }
            }
        }
        Task::PressShown { pad } => {
            let mut caller = Caller::open(&Wanted::of(run))?;
            caller.pin()?;
            let state: StateInfo = typed(&caller.call(&Command::State).map_err(hint)?)?;
            let command = Command::PadPress { bank: state.pads.bank, pad: *pad };
            let value = caller.call(&command).map_err(hint)?;
            print_value(run, &command, &value)
        }
        Task::Watch(params) => watch(run, params),
        Task::Realign => realign(&Wanted::of(run)),
        Task::RawWatch => raw_watch(&Wanted::of(run)),
        Task::RawResync { repeat } => raw_resync(&Wanted::of(run), *repeat),
        Task::MidiDevices => {
            say(&format!("RØDECaster MIDI port: {}\n", midi_port(&Wanted::of(run))?.display()))
        }
        Task::MidiMonitor => midi_monitor(&Wanted::of(run)),
    }
}

/// The MIDI port of the console the command is for.
fn midi_port(wanted: &Wanted) -> Result<PathBuf, String> {
    let (bus, registry, found, names) = connected()?;
    let owner = if found.is_empty() {
        None
    } else {
        let keys: Vec<String> = found.iter().map(|c| c.key().to_hex()).collect();
        let last = registry.last().and_then(|key| found.iter().position(|c| c.key() == key));
        let console = found[wanted.choose(&names, &keys, last)?].clone();
        Some(Owner::new(bus, Census::default(), console))
    };
    midi::find_device(owner.as_ref())
        .ok_or_else(|| "the console's MIDI port was not found; check that it is connected over USB".into())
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
        Event::Obs(o) => format!(
            "obs {} program {} preview {}{}\n",
            o.state,
            o.program.as_deref().unwrap_or("-"),
            o.preview.as_deref().unwrap_or("-"),
            if o.studio { " studio" } else { "" }
        ),
        Event::Streaming(s) => format!(
            "streaming {}: {}\n",
            s.code,
            s.destinations.iter().map(|d| format!("{} {}", d.name, d.code)).collect::<Vec<_>>().join(", ")
        ),
        Event::Lan(l) => format!(
            "lan {}\n",
            l.outputs
                .iter()
                .filter(|o| o.on)
                .map(|o| format!("{} {}", o.name, if o.running { "running" } else { "not running" }))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Event::Mixes(m) => {
            format!("mixes {}\n", m.mixes.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", "))
        }
        Event::Composition(c) => {
            format!("composition {} {} {}/{} {}\n", c.name, c.state, c.step, c.steps, c.text)
        }
    }
}

fn print_event(run: &Run, event: &Event) -> Result<(), String> {
    if run.json {
        say(&format!("{}\n", serde_json::to_string(event).map_err(|e| e.to_string())?))
    } else {
        say(&format_event(event))
    }
}

fn watch(run: &Run, params: &openstentor_app::api::types::SubscribeParams) -> Result<(), String> {
    let subscribe = Command::Subscribe(params.clone());
    match Caller::open(&Wanted::of(run))? {
        Caller::Remote { mut client, console } => {
            client.call_on(console.as_deref(), &subscribe).map_err(hint)?;
            client.set_timeout(None).map_err(|e| e.to_string())?;
            say("Watching OpenStentor, press Ctrl+C to stop.\n")?;
            while let Some(message) = client.read_message().map_err(hint)? {
                if let Some(event) =
                    message.get("params").and_then(|p| serde_json::from_value::<Event>(p.clone()).ok())
                {
                    print_event(run, &event)?;
                }
            }
            Err("OpenStentor closed the connection".into())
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

fn describe(tree: Option<&openstentor_protocol::Node>, path: &[usize]) -> String {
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
fn raw_resync(wanted: &Wanted, repeat: u32) -> Result<(), String> {
    use openstentor_device::Event as DeviceEvent;
    use openstentor_device::restore::execute::resync;
    const LISTEN: Duration = Duration::from_secs(10);
    let mut local = Caller::exclusive(wanted, "a new synchronisation needs the console to itself")?;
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

fn raw_watch(wanted: &Wanted) -> Result<(), String> {
    use openstentor_device::Event as DeviceEvent;
    use openstentor_protocol::Change;
    let mut local = Caller::exclusive(wanted, "watching raw changes needs the console to itself")?;
    say("Watching the console, press Ctrl+C to stop.\n")?;
    let (started, mut lost) = (std::time::Instant::now(), 0);
    loop {
        let missed = local.backend.session_mut().out_of_step();
        if missed != lost {
            lost = missed;
            let minutes = started.elapsed().as_secs_f32() / 60.0;
            say(&format!("LOST: {lost} messages could not be followed in {minutes:.1} minutes\n"))?;
        }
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

/// Tells which outputs of the physical channels hold a level that is not the one of the fader. It
/// changes nothing: the console does not say whether such a level is a mistake or someone's mix.
fn realign(wanted: &Wanted) -> Result<(), String> {
    use openstentor_device::controls;
    use openstentor_device::level::{format_db, position_to_db};
    use openstentor_device::mixes::{CellState, OutputKind, OutputMode, output_mode};
    let local = Caller::exclusive(wanted, "reading the levels needs the console to itself")?;
    let tree = local.backend.tree().ok_or("the console state is not available")?;
    let mut count = 0;
    for strip in controls::strips(tree) {
        for (output, state, level) in controls::cells_apart(tree, &strip) {
            let heard = output_mode(tree, output) == Some(OutputMode::Custom);
            let what = match (state, heard) {
                (CellState::Unlinked, true) => "own level of its custom mix",
                (CellState::Unlinked, false) => "own level, kept for when the output plays its custom mix",
                _ => "follows the fader with an offset",
            };
            let level = format_db(position_to_db(f64::from(level.max(0.0))));
            let output = OutputKind::from_index(output).plain_name();
            say(&format!("Channel {} on {output}: {level}, {what}\n", strip.index + 1))?;
            count += 1;
        }
    }
    say(&format!(
        "{count} levels are not the one of the fader. Nothing was changed: on the Mixes page each output can \
         follow the faders again, and that can be undone.\n"
    ))
}

fn midi_monitor(wanted: &Wanted) -> Result<(), String> {
    let path = midi_port(wanted)?;
    say(&format!("Listening on {}, press Ctrl+C to stop.\n", path.display()))?;
    let stop = AtomicBool::new(false);
    midi::read_messages(&path, &stop, |m| {
        let _ = say(&format!(
            "{:?} channel {} number {} value {}\n",
            m.kind, m.channel, m.number, m.value
        ));
    })
    .map_err(|e| format!("cannot read the MIDI port: {e} (another program may be using it, such as OpenStentor with MIDI bindings)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(console: Option<&str>, cannot_be_undone: bool, last: Option<usize>) -> Result<usize, String> {
        let names = ["Studio".to_string(), "RØDECaster Duo".to_string()];
        let keys = ["0a1b2c3d4e5f6071".to_string(), "ffee000011112222".to_string()];
        Wanted { demo: &[], console, cannot_be_undone }.choose(&names, &keys, last)
    }

    #[test]
    fn the_list_of_virtual_channels_says_what_each_one_is_made_of() {
        let strip = |source: &str, on: bool| {
            serde_json::json!({ "channel": 1, "source": source, "name": "", "in": on, "muted": false,
                "level_db": 0.0, "pan": 0.0 })
        };
        let effect = |name: &str, on: bool| serde_json::json!({ "effect": name, "on": on, "settings": {} });
        let value = serde_json::json!({ "mixes": [
            { "id": 1, "name": "Voices", "stereo": true, "limiter": true, "offer": true,
              "microphone": "RØDECaster: Voices",
              "effects": [effect("low-cut", true), effect("gate", false)],
              "channels": [strip("main", false), strip("fader-1", true), strip("fader-2", true)] },
            { "id": 2, "name": "Empty", "stereo": true, "limiter": true, "offer": false, "channels": [] },
        ] });
        let text = format_result(&Command::Mixes, &value).expect("a list");
        assert_eq!(
            text,
            "1  Voices  channels fader-1, fader-2  effects low-cut  microphone \"RØDECaster: Voices\"\n\
             2  Empty  channels none  effects none\n"
        );
    }

    #[test]
    fn a_console_is_chosen_by_name_number_or_key() {
        assert_eq!(pick(Some("studio"), true, None), Ok(0));
        assert_eq!(pick(Some("2"), true, None), Ok(1));
        assert_eq!(pick(Some("ffee"), true, None), Ok(1));
        assert!(pick(Some("ff"), false, Some(0)).is_err(), "too short for a key");
        assert!(pick(Some("3"), false, Some(0)).is_err());
    }

    #[test]
    fn without_a_name_only_what_can_be_taken_back_goes_to_the_last_one() {
        assert_eq!(pick(None, false, Some(1)), Ok(1));
        assert!(pick(None, false, None).is_err());
        let refused = pick(None, true, Some(1)).expect_err("refused");
        assert!(refused.contains("--console") && refused.contains("1  Studio"), "{refused}");
    }
}
