//! Command line. Without a subcommand the application opens; with one, the command runs
//! through the running application when there is one, or on a console opened by the command
//! itself.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;

use crate::api::types::{ChannelRef, Command, Pick, SubscribeParams, Topic};
use crate::gui;
use crate::worker::Source;

const EXAMPLES: &str = "\
Examples:
  openstentor                          Open the application
  openstentor info                     Show the console and its channels
  openstentor channel 3 mute           Mute channel 3 (a number, a label such as V1, or the name you gave it)
  openstentor channel Alice mute       Mute the channel named Alice
  openstentor channel V2 level 80%     Move a virtual fader
  openstentor pad press 1 4            Press pad 4 of bank 1
  openstentor pad save 1 4 --cut       Save the sound of pad 4 of bank 1, cut at its limits
  openstentor sound play Airhorn       Play the tile Airhorn of the soundboard of this computer
  openstentor sound stop               Stop every sound of this computer
  openstentor composition run Pause    Run the composition Pause
  openstentor virtual create microphones --name Voices --offer
                                       Make a virtual channel of your microphones, cleaned, for other programs
  openstentor virtual effect Voices noise-reduction on strength=80
                                       Set an effect of a virtual channel
  openstentor record start             Start recording
  openstentor record toggle            Start recording, or stop it when one runs
  openstentor recording play 2         Play recording 2 of the console (numbers: openstentor recordings)
  openstentor mute-all                 Mute every channel at once
  openstentor watch --topic pad        Print pad events as they happen
  openstentor consoles                 List the consoles that are connected
  openstentor --console studio info    Choose one of them by name, number or key
  openstentor --json state             Machine-readable state (also: --json on any command)
  openstentor guest invite             Make a room for a remote guest: prints their link, opens yours
  openstentor check-update             Say whether a newer version is out (also: --check-update)
  openstentor completions bash         Shell completions

When the application is running, commands go through it; otherwise they open the console
themselves. See docs/automation.md for the full interface.";

/// The simulated console `--demo` shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum DemoModel {
    /// RØDECaster Pro II (the default).
    #[default]
    #[value(name = "pro-ii")]
    ProII,
    /// RØDECaster Duo.
    Duo,
}

impl DemoModel {
    /// As written on the command line.
    pub fn name(self) -> &'static str {
        match self {
            DemoModel::ProII => "pro-ii",
            DemoModel::Duo => "duo",
        }
    }

    pub fn source(self) -> Source {
        match self {
            DemoModel::ProII => Source::Demo,
            DemoModel::Duo => Source::DemoDuo,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "openstentor",
    version,
    propagate_version = true,
    subcommand_precedence_over_arg = true,
    about = "Unofficial companion for RØDECaster Pro II consoles",
    after_help = EXAMPLES
)]
pub struct Cli {
    /// Use a simulated console instead of a real one: `--demo` or `--demo pro-ii`, `--demo duo`.
    /// Repeat it to have several at once
    #[arg(
        long,
        global = true,
        value_enum,
        value_name = "MODEL",
        num_args = 0..=1,
        default_missing_value = "pro-ii",
        action = clap::ArgAction::Append
    )]
    pub demo: Vec<DemoModel>,
    /// Console the command is for, when several are connected: its name, its number in
    /// `openstentor consoles`, or the beginning of its key. Without a command, the console to show
    #[arg(long, global = true, value_name = "NAME|KEY")]
    pub console: Option<String>,
    /// Print results as JSON
    #[arg(long, global = true)]
    pub json: bool,
    /// Page to open (without a command)
    #[arg(long, value_enum, value_name = "PAGE")]
    pub page: Option<Page>,
    /// Save a PNG of the window shortly after start-up, then quit (without a command)
    #[arg(long, value_name = "FILE")]
    pub screenshot: Option<PathBuf>,
    /// Theme of this session, whatever the saved one; `--demo` and `--screenshot` are light without it
    #[arg(long, value_enum, value_name = "THEME")]
    pub theme: Option<crate::theme::Choice>,
    /// Language of this session, whatever the saved one: en, fr, de, nl, it, es, zh, ru or da; `qps` is
    /// English with longer words and accents, to see what does not fit. `--demo` and `--screenshot` are in
    /// English without it
    #[arg(long, value_name = "CODE", value_parser = crate::language::parse)]
    pub language: Option<String>,
    /// Window size as WIDTHxHEIGHT, for screenshots
    #[arg(long, hide = true, value_parser = window_size)]
    pub size: Option<(u32, u32)>,
    /// Open in advanced mode, whatever the saved preference
    #[arg(long, hide = true)]
    pub advanced: bool,
    /// What draws the window: the graphics card, or the processor when it cannot
    #[arg(long, value_enum, value_name = "RENDERER", default_value = "auto", overrides_with = "renderer")]
    pub renderer: gui::Renderer,
    /// Light the lamps of the demo console, for screenshots
    #[arg(long, hide = true, requires = "demo")]
    pub busy: bool,
    /// Settings page state for screenshots: section=N, search=TEXT, editor, report; guide=N opens the setup
    /// guide at step N, guide-absent shows its second step for a console that is refused
    #[arg(long, hide = true, value_name = "NAME")]
    pub state: Vec<String>,
    /// What the demo computer shows on the Computer page: normal, basic, profile, absent or tools, with mics,
    /// checks or virtual for a tab, virtual-new and virtual-effect for a virtual channel; on
    /// Channels, `arrange` opens the arrangement of the faders with changes pending, `arrange-layouts` adds its saved
    /// list, `arrange-question` the question asked before a source is heard at once
    #[arg(long, hide = true, requires = "demo", value_name = "NAME")]
    pub computer_state: Option<String>,
    /// Bring the Shows page of the demo console to a state, for screenshots
    #[arg(long, hide = true, requires = "demo")]
    pub shows_state: Option<String>,
    /// Drive a simulated GoXLR (`full`), GoXLR Mini (`mini`) or both, without GoXLR Utility
    #[arg(long, value_enum, value_name = "MODEL")]
    pub demo_goxlr: Option<DemoGoxlr>,
    #[command(subcommand)]
    pub command: Option<Cmd>,
}

/// The simulated mixers `--demo-goxlr` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum DemoGoxlr {
    Full,
    Mini,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Page {
    Console,
    Shows,
    About,
    Channels,
    Pads,
    Mixes,
    Settings,
    Recordings,
    Computer,
    Broadcast,
    Obs,
    Goxlr,
    /// Every component in every state, for screenshots; only in a build with the `dev-pages` feature
    #[value(hide = true)]
    Gallery,
    /// The setup guide, as on a first start
    Guide,
}

impl Page {
    pub fn index(self) -> i32 {
        match self {
            Page::Console => 0,
            Page::Shows => 1,
            Page::About => 2,
            Page::Channels => 3,
            Page::Pads => 4,
            Page::Mixes => 5,
            Page::Settings => 6,
            Page::Recordings => 7,
            Page::Computer => 8,
            Page::Broadcast => 9,
            Page::Obs => 10,
            Page::Goxlr => 11,
            Page::Gallery => 100,
            Page::Guide => 101,
        }
    }

    /// The page the window numbers this way.
    pub fn of(index: i32) -> Option<Page> {
        Page::value_variants().iter().copied().find(|page| page.index() == index)
    }
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Save the current show to a file
    SaveShow(SaveArgs),
    /// Show the console, its channels and the freeze protection status
    #[command(alias = "state")]
    Info,
    /// List the consoles, with the names `--console` takes
    Consoles,
    /// List the channels with their state
    Channels,
    /// List the storage, the recorder state and the recordings
    Recordings,
    /// List the pads of every bank
    Pads,
    /// Tell which outputs of the physical channels do not have the level of their fader
    Realign,
    /// Print events as they happen
    Watch(WatchArgs),
    /// Mute, listen to or set the level of a channel
    Channel(ChannelArgs),
    /// Mute every channel (an emergency), unmute them with `off`, or flip them all with `toggle`
    MuteAll {
        #[arg(value_enum, default_value_t = Switch::On)]
        state: Switch,
    },
    /// Press a pad
    Pad(PadArgs),
    /// The soundboard of this computer: play, stop or list its tiles
    Sound(SoundArgs),
    /// The compositions of this computer: list them, run one or stop the one that runs
    Composition(CompositionArgs),
    /// The virtual channels of this computer: list them, make one, choose its channels and its effects
    Virtual(VirtualArgs),
    /// Choose the pad bank shown on the console
    Bank(BankArgs),
    /// Control the recorder
    #[command(alias = "recorder")]
    Record(RecordArgs),
    /// Play, pause, move around in or delete a recording of the console (numbers are in `recordings`)
    Recording(RecordingArgs),
    /// Saved shows
    Show(ShowArgs),
    /// Documented named parameters
    Param(ParamArgs),
    /// Developer access to the console's state tree
    Raw(RawArgs),
    /// The console's MIDI port
    Midi(MidiArgs),
    /// Bring the application window to the front
    Raise,
    /// Remote guests: invite someone to the show from a link
    Guest(GuestArgs),
    /// Play a WAV file on this computer and quit when it ends
    #[command(name = crate::platform::PLAY_COMMAND, hide = true)]
    PlayFile {
        file: PathBuf,
        /// Seconds to leave out at the start
        #[arg(long, default_value_t = 0.0)]
        from: f64,
    },
    /// Look once for a newer version and say so; nothing is downloaded or installed
    #[command(name = "check-update", long_flag = "check-update")]
    CheckUpdate,
    /// Print shell completions
    Completions {
        /// Shell to generate completions for
        shell: Shell,
    },
    /// Print the manual page
    Man,
}

#[derive(Args, Debug)]
pub struct SaveArgs {
    /// Keep Wi-Fi, network and account credentials in the saved show
    #[arg(long)]
    pub include_credentials: bool,
    /// Folder for saved shows (default: the application data folder)
    #[arg(long, short, value_name = "DIR")]
    pub output: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct GuestArgs {
    #[command(subcommand)]
    pub action: GuestAction,
}

#[derive(Subcommand, Debug)]
pub enum GuestAction {
    /// Make a VDO.Ninja room, print the link for the guest and open the host's link in the browser
    Invite {
        /// Only print the links, do not open the browser
        #[arg(long)]
        no_open: bool,
    },
}

#[derive(Args, Debug)]
pub struct WatchArgs {
    /// Only these topics: connection, channel, pad, bank, recorder, meters, obs, streaming, lan, mixes (repeatable; the last four only when asked for)
    #[arg(long = "topic", short, value_name = "TOPIC", value_parser = parse_topic)]
    pub topics: Vec<Topic>,
    /// Only events about these channels (repeatable)
    #[arg(long = "channel", short, value_name = "CHANNEL")]
    pub channels: Vec<String>,
    /// Also print audio levels, at most HZ times a second (default 10)
    #[arg(long, value_name = "HZ", num_args = 0..=1, default_missing_value = "10")]
    pub meters: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Switch {
    On,
    Off,
    Toggle,
}

#[derive(Args, Debug)]
pub struct ChannelArgs {
    /// Channel number (1 to 9), label (V1), the name given to the channel (Alice) or its source (Combo 1)
    pub channel: String,
    #[command(subcommand)]
    pub action: ChannelAction,
}

#[derive(Subcommand, Debug)]
pub enum ChannelAction {
    /// Mute the channel, or unmute it with `off`
    Mute {
        #[arg(value_enum, default_value_t = Switch::On)]
        state: Switch,
    },
    /// Unmute the channel
    Unmute,
    /// Listen to a physical channel
    Listen {
        #[arg(value_enum, default_value_t = Switch::On)]
        state: Switch,
    },
    /// Set the level of a virtual fader: 0 to 1, or a percentage such as 80%
    Level { value: String },
}

#[derive(Args, Debug)]
pub struct PadArgs {
    #[command(subcommand)]
    pub action: PadAction,
}

#[derive(Subcommand, Debug)]
pub enum PadAction {
    /// Press a pad; bank and pad count from 1
    Press { bank: u8, pad: u8 },
    /// Press a pad of the bank shown on the console now; the pad counts from 1
    Shown { pad: u8 },
    /// Save the sound of a pad to this computer, reading it from the console when needed
    Save {
        bank: u8,
        pad: u8,
        /// Only what lies between the start and the stop of the pad, without fades, gain or speed
        #[arg(long)]
        cut: bool,
        /// Folder to save into; by default Music/OpenStentor/Pad sounds
        #[arg(long, value_name = "DIR")]
        output: Option<PathBuf>,
    },
}

#[derive(Args, Debug)]
pub struct SoundArgs {
    #[command(subcommand)]
    pub action: SoundAction,
}

#[derive(Subcommand, Debug)]
pub enum SoundAction {
    /// Press a tile of the soundboard by its name, whatever the case; a tile that plays while held plays
    /// to its end
    Play {
        /// The name of the tile; several words are one name
        #[arg(required = true, num_args = 1..)]
        name: Vec<String>,
    },
    /// Stop a tile, or every sound of this computer without a name
    Stop {
        /// The name of the tile
        name: Vec<String>,
    },
    /// List the tiles page by page
    List,
}

#[derive(Args, Debug)]
pub struct CompositionArgs {
    #[command(subcommand)]
    pub action: CompositionAction,
}

#[derive(Subcommand, Debug)]
pub enum CompositionAction {
    /// List the compositions, and say which one runs
    List,
    /// Run a composition by its name, whatever the case
    Run {
        /// The name of the composition; several words are one name
        #[arg(required = true, num_args = 1..)]
        name: Vec<String>,
    },
    /// Stop the composition that runs, after its current step
    Stop,
}

#[derive(Args, Debug)]
pub struct VirtualArgs {
    #[command(subcommand)]
    pub action: VirtualAction,
}

#[derive(Subcommand, Debug)]
pub enum VirtualAction {
    /// List the virtual channels with what goes in, their effects and where they come out
    List,
    /// Make a virtual channel
    Create {
        /// What it starts from: microphones, microphones-and-pads, everything or empty
        #[arg(default_value = "microphones")]
        start: String,
        /// Its name (default: the name of what it starts from)
        #[arg(long)]
        name: Option<String>,
        /// Make it a microphone for other programs at once
        #[arg(long)]
        offer: bool,
    },
    /// Choose the channels that go in; the others are taken out
    Channels {
        /// The virtual channel, by its number or its name
        channel: String,
        /// Positions, sources (fader-1, virtual-2) or names; none empties it
        inputs: Vec<String>,
    },
    /// Switch an effect on or off, change its settings or its place
    Effect {
        /// The virtual channel, by its number or its name
        channel: String,
        /// low-cut, noise-reduction, gate, de-esser, equaliser, compressor, gain or limiter
        effect: String,
        /// `on` or `off`, and settings such as strength=80
        changes: Vec<String>,
        /// Its place in the chain, from 1
        #[arg(long)]
        place: Option<u32>,
    },
    /// Make it a microphone for other programs, or stop
    Offer {
        /// The virtual channel, by its number or its name
        channel: String,
        #[arg(value_enum, default_value_t = Switch::On)]
        state: Switch,
    },
}

#[derive(Args, Debug)]
pub struct RecordingArgs {
    #[command(subcommand)]
    pub action: RecordingAction,
}

#[derive(Subcommand, Debug)]
pub enum RecordingAction {
    /// Play a recording of the console, or resume it when it is paused
    Play {
        /// Its number, as `openstentor recordings` lists it
        uid: i64,
    },
    /// Pause what the console plays
    Pause {
        /// Only when the console plays this recording
        uid: Option<i64>,
    },
    /// Resume what the console paused
    Resume {
        /// Only when the console has this recording
        uid: Option<i64>,
    },
    /// Stop the player
    Stop {
        /// Only when the console has this recording
        uid: Option<i64>,
    },
    /// Move to a moment of the recording that is loaded
    Seek {
        /// The recording the console has loaded
        uid: i64,
        /// Seconds from the start; the start itself without it
        seconds: Option<f64>,
    },
    /// Delete recordings from the console, which cannot be undone
    Delete {
        /// Their numbers
        #[arg(required = true)]
        uids: Vec<i64>,
        /// Confirm that you have a copy and want them gone
        #[arg(long, short)]
        yes: bool,
    },
}

#[derive(Args, Debug)]
pub struct BankArgs {
    #[command(subcommand)]
    pub action: BankAction,
}

#[derive(Subcommand, Debug)]
pub enum BankAction {
    /// Show bank 1 to 8
    Select {
        bank: u8,
    },
    Next,
    Previous,
}

#[derive(Args, Debug)]
pub struct RecordArgs {
    #[command(subcommand)]
    pub action: RecordAction,
}

#[derive(Subcommand, Debug)]
pub enum RecordAction {
    /// Start recording, or stop it when one runs
    Toggle,
    Start,
    Pause,
    Resume,
    Stop,
    /// Drop a marker in the running recording
    Marker,
    /// Show the recorder state
    Status,
}

#[derive(Args, Debug)]
pub struct ShowArgs {
    #[command(subcommand)]
    pub action: ShowAction,
}

#[derive(Subcommand, Debug)]
pub enum ShowAction {
    /// List the saved shows
    List,
    /// Save the current show
    Save(SaveArgs),
}

#[derive(Args, Debug)]
pub struct ParamArgs {
    #[command(subcommand)]
    pub action: ParamAction,
}

#[derive(Subcommand, Debug)]
pub enum ParamAction {
    /// List the parameters
    List,
    Get {
        name: String,
    },
    Set {
        name: String,
        value: String,
    },
}

#[derive(Args, Debug)]
pub struct RawArgs {
    #[command(subcommand)]
    pub action: RawAction,
}

#[derive(Subcommand, Debug)]
pub enum RawAction {
    /// Read one property; PATH like 0,10
    Get {
        path: String,
        name: String,
        /// Confirm that you know what raw access can do
        #[arg(long = "unsafe")]
        allow_unsafe: bool,
    },
    /// Write one property; PATH like 0,10. Can damage the console's configuration
    Set {
        path: String,
        name: String,
        value: String,
        /// Confirm that you know what raw access can do
        #[arg(long = "unsafe")]
        allow_unsafe: bool,
    },
    /// Print every property change sent by the console (needs the console to itself)
    Watch,
    /// Ask the console for its whole state again on the open connection, and compare it with the
    /// state already known. Nothing is changed
    Resync {
        /// Ask this many times, then listen for 10 seconds and count the changes received twice
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=100))]
        repeat: u32,
    },
}

#[derive(Args, Debug)]
pub struct MidiArgs {
    #[command(subcommand)]
    pub action: MidiAction,
}

#[derive(Subcommand, Debug)]
pub enum MidiAction {
    /// Show the console's MIDI port
    Devices,
    /// Print what the console sends on its MIDI port (to write bindings)
    Monitor,
    /// Play a note on the console's MIDI port
    Note {
        /// MIDI channel, 1 to 16
        channel: u8,
        /// Note number, 0 to 127
        note: u8,
        #[arg(long, default_value_t = 100)]
        velocity: u8,
        /// How long the note is held, in milliseconds
        #[arg(long, value_name = "MS", default_value_t = 100)]
        duration: u32,
    },
}

fn parse_topic(text: &str) -> Result<Topic, String> {
    Topic::from_name(text).ok_or_else(|| {
        let all: Vec<&str> = Topic::ALL.iter().map(|t| t.name()).collect();
        format!("unknown topic \"{text}\"; choose from {}", all.join(", "))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggled {
    Mute,
    Listen,
}

/// What a command line asks for once parsed.
#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    Call(Command),
    /// Flips a switch whose current state has to be read first.
    Toggle {
        channel: ChannelRef,
        what: Toggled,
    },
    Realign,
    /// Starts a recording, or stops the one that runs: the state has to be read first.
    RecordToggle,
    MuteAll(Switch),
    /// Presses a pad of the bank shown, which has to be read first.
    PressShown {
        pad: u8,
    },
    Watch(SubscribeParams),
    RawWatch,
    RawResync {
        repeat: u32,
    },
    MidiDevices,
    MidiMonitor,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// The simulated consoles to use; none for the real ones.
    pub demo: Vec<DemoModel>,
    /// The console asked for, by name, number or key.
    pub console: Option<String>,
    pub json: bool,
    pub task: Task,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Gui(gui::Options),
    Run(Run),
    /// Plays a sound file on this computer.
    Play {
        file: PathBuf,
        from: f64,
    },
    /// Looks for a newer version; with `--demo` the look is simulated.
    CheckUpdate {
        simulation: Option<crate::update::Simulation>,
        json: bool,
    },
    /// Makes a room for a remote guest.
    GuestInvite {
        open: bool,
        json: bool,
    },
    Completions(Shell),
    Man,
}

fn usage_error(message: impl std::fmt::Display) -> clap::Error {
    Cli::command().error(ErrorKind::ValueValidation, message)
}

fn window_size(text: &str) -> Result<(u32, u32), String> {
    gui::parse_size(text).ok_or_else(|| "expected WIDTHxHEIGHT".into())
}

/// `on`, `off` and `setting=value` as the changes of an effect.
fn parse_effect(changes: &[String]) -> Result<(Option<bool>, BTreeMap<String, f32>), clap::Error> {
    let (mut on, mut settings) = (None, BTreeMap::new());
    for change in changes {
        match (change.as_str(), change.split_once('=')) {
            ("on", _) => on = Some(true),
            ("off", _) => on = Some(false),
            (_, Some((key, value))) => {
                let number: f32 = value.trim().parse().map_err(|_| {
                    Cli::command()
                        .error(ErrorKind::InvalidValue, format!("{change}: the value must be a number"))
                })?;
                settings.insert(key.trim().to_owned(), number);
            }
            _ => {
                return Err(Cli::command().error(
                    ErrorKind::InvalidValue,
                    format!("{change}: expected on, off or a setting such as strength=80"),
                ));
            }
        }
    }
    Ok((on, settings))
}

fn virtual_command(action: VirtualAction) -> Result<Command, clap::Error> {
    Ok(match action {
        VirtualAction::List => Command::Mixes,
        VirtualAction::Create { start, name, offer } => {
            Command::MixCreate { start: Some(start), name, offer: offer.then_some(true) }
        }
        VirtualAction::Channels { channel, inputs } => Command::MixChannels {
            mix: Pick::from(channel.as_str()),
            channels: inputs.iter().map(|i| ChannelRef::from(i.as_str())).collect(),
        },
        VirtualAction::Effect { channel, effect, changes, place } => {
            let (on, settings) = parse_effect(&changes)?;
            Command::MixEffect { mix: Pick::from(channel.as_str()), effect, on, settings, place }
        }
        VirtualAction::Offer { channel, state } => {
            let on = match state {
                Switch::On => true,
                Switch::Off => false,
                Switch::Toggle => {
                    return Err(Cli::command().error(ErrorKind::InvalidValue, "offer takes on or off"));
                }
            };
            Command::MixOffer { mix: Pick::from(channel.as_str()), on }
        }
    })
}

fn parse_level(text: &str) -> Result<f32, clap::Error> {
    let text = text.trim();
    let (number, divisor) = text.strip_suffix('%').map_or((text, 1.0), |n| (n, 100.0));
    number.trim().parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n / divisor).ok_or_else(|| {
        usage_error(format!("\"{text}\" is not a level; use 0 to 1 or a percentage such as 80%"))
    })
}

fn parse_path(text: &str) -> Result<Vec<usize>, clap::Error> {
    text.split(',')
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.trim().parse::<usize>().map_err(|_| usage_error(format!("bad path element: {p}"))))
        .collect()
}

/// A command line value as the JSON a raw write needs.
pub fn parse_value(text: &str) -> serde_json::Value {
    use serde_json::Value;
    match text {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(i) = text.parse::<i32>() {
                Value::from(i)
            } else if let Some(n) = text.parse::<f64>().ok().and_then(serde_json::Number::from_f64) {
                Value::Number(n)
            } else {
                Value::String(text.to_string())
            }
        }
    }
}

fn switch_command(
    channel: &str,
    state: Switch,
    what: Toggled,
    make: impl Fn(ChannelRef, bool) -> Command,
) -> Task {
    let channel = ChannelRef::from(channel);
    match state {
        Switch::On => Task::Call(make(channel, true)),
        Switch::Off => Task::Call(make(channel, false)),
        Switch::Toggle => Task::Toggle { channel, what },
    }
}

fn task(command: Cmd) -> Result<Option<Task>, clap::Error> {
    let call = |c: Command| Ok(Some(Task::Call(c)));
    match command {
        Cmd::SaveShow(a) | Cmd::Show(ShowArgs { action: ShowAction::Save(a) }) => {
            call(Command::ShowSave { include_credentials: a.include_credentials, output: a.output })
        }
        Cmd::Info => call(Command::State),
        Cmd::Consoles => call(Command::Consoles),
        Cmd::Channels => call(Command::Channels),
        Cmd::Recordings => call(Command::Recordings),
        Cmd::Pads => call(Command::Pads),
        Cmd::Realign => Ok(Some(Task::Realign)),
        Cmd::Watch(w) => {
            let mut topics = w.topics;
            if w.meters.is_some() && !topics.contains(&Topic::Meters) {
                topics.push(Topic::Meters);
            }
            Ok(Some(Task::Watch(SubscribeParams {
                topics,
                channels: w.channels.iter().map(|c| ChannelRef::from(c.as_str())).collect(),
                meters_hz: w.meters,
            })))
        }
        Cmd::Channel(ChannelArgs { channel, action }) => Ok(Some(match action {
            ChannelAction::Mute { state } => {
                switch_command(&channel, state, Toggled::Mute, |channel, muted| Command::ChannelMute {
                    channel,
                    muted,
                })
            }
            ChannelAction::Unmute => {
                Task::Call(Command::ChannelMute { channel: ChannelRef::from(channel.as_str()), muted: false })
            }
            ChannelAction::Listen { state } => {
                switch_command(&channel, state, Toggled::Listen, |channel, on| Command::ChannelListen {
                    channel,
                    on,
                })
            }
            ChannelAction::Level { value } => Task::Call(Command::ChannelLevel {
                channel: ChannelRef::from(channel.as_str()),
                level: parse_level(&value)?,
            }),
        })),
        Cmd::MuteAll { state } => Ok(Some(Task::MuteAll(state))),
        Cmd::Pad(PadArgs { action: PadAction::Shown { pad } }) => Ok(Some(Task::PressShown { pad })),
        Cmd::Record(RecordArgs { action: RecordAction::Toggle }) => Ok(Some(Task::RecordToggle)),
        Cmd::Pad(PadArgs { action: PadAction::Press { bank, pad } }) => call(Command::PadPress { bank, pad }),
        Cmd::Pad(PadArgs { action: PadAction::Save { bank, pad, cut, output } }) => {
            call(Command::PadSave { bank, pad, cut, output })
        }
        Cmd::Sound(SoundArgs { action }) => call(match action {
            SoundAction::Play { name } => Command::SoundPlay { name: name.join(" ") },
            SoundAction::Stop { name } => {
                Command::SoundStop { name: (!name.is_empty()).then(|| name.join(" ")) }
            }
            SoundAction::List => Command::Sounds,
        }),
        Cmd::Composition(CompositionArgs { action }) => call(match action {
            CompositionAction::List => Command::Compositions,
            CompositionAction::Run { name } => {
                Command::CompositionRun { id: None, name: Some(name.join(" ")) }
            }
            CompositionAction::Stop => Command::CompositionStop,
        }),
        Cmd::Virtual(VirtualArgs { action }) => call(virtual_command(action)?),
        Cmd::Bank(BankArgs { action }) => call(match action {
            BankAction::Select { bank } => Command::BankSelect { bank },
            BankAction::Next => Command::BankStep { step: 1 },
            BankAction::Previous => Command::BankStep { step: -1 },
        }),
        Cmd::Record(RecordArgs { action }) => call(match action {
            RecordAction::Toggle | RecordAction::Status => Command::Recorder,
            RecordAction::Start => Command::RecorderStart,
            RecordAction::Pause => Command::RecorderPause,
            RecordAction::Resume => Command::RecorderResume,
            RecordAction::Stop => Command::RecorderStop,
            RecordAction::Marker => Command::RecorderMarker,
        }),
        Cmd::Recording(RecordingArgs { action }) => call(match action {
            RecordingAction::Play { uid } => Command::RecordingPlay { uid },
            RecordingAction::Pause { uid } => Command::RecordingPause { uid },
            RecordingAction::Resume { uid } => Command::RecordingResume { uid },
            RecordingAction::Stop { uid } => Command::RecordingStop { uid },
            RecordingAction::Seek { uid, seconds } => {
                Command::RecordingSeek { uid: Some(uid), seconds: seconds.unwrap_or(0.0) }
            }
            RecordingAction::Delete { uids, yes } => Command::RecordingDelete { uids, confirm: yes },
        }),
        Cmd::Show(ShowArgs { action: ShowAction::List }) => call(Command::Shows),
        Cmd::Param(ParamArgs { action }) => call(match action {
            ParamAction::List => Command::ParamList,
            ParamAction::Get { name } => Command::ParamGet { name },
            ParamAction::Set { name, value } => Command::ParamSet { name, value: parse_value(&value) },
        }),
        Cmd::Raw(RawArgs { action }) => match action {
            RawAction::Get { path, name, allow_unsafe } => {
                call(Command::RawGet { path: parse_path(&path)?, name, allow_unsafe })
            }
            RawAction::Set { path, name, value, allow_unsafe } => call(Command::RawSet {
                path: parse_path(&path)?,
                name,
                value: parse_value(&value),
                allow_unsafe,
            }),
            RawAction::Watch => Ok(Some(Task::RawWatch)),
            RawAction::Resync { repeat } => Ok(Some(Task::RawResync { repeat })),
        },
        Cmd::Midi(MidiArgs { action }) => match action {
            MidiAction::Devices => Ok(Some(Task::MidiDevices)),
            MidiAction::Monitor => Ok(Some(Task::MidiMonitor)),
            MidiAction::Note { channel, note, velocity, duration } => {
                call(Command::MidiNote { channel, note, velocity, duration_ms: duration })
            }
        },
        Cmd::Raise => call(Command::AppShow),
        Cmd::Completions { .. } | Cmd::Man | Cmd::PlayFile { .. } | Cmd::CheckUpdate | Cmd::Guest(_) => {
            Ok(None)
        }
    }
}

/// Joins `--page NAME` into `--page=NAME`, and the same for `--console`: a name that is also a command
/// (`channels`, `pads`, `recordings`) would otherwise be read as that command.
fn join_values<'a>(args: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut joined = Vec::new();
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let named = matches!(arg, "--page" | "--console");
        match args.next_if(|next| named && !next.starts_with('-')) {
            Some(value) => joined.push(format!("{arg}={value}")),
            None => joined.push(arg.to_string()),
        }
    }
    joined
}

pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Action, clap::Error> {
    let cli = Cli::try_parse_from(join_values(
        std::iter::once("openstentor").chain(args.iter().map(AsRef::as_ref)),
    ))?;
    let Cli {
        demo,
        console,
        json,
        page,
        screenshot,
        theme,
        language,
        size,
        advanced,
        renderer,
        busy,
        state,
        computer_state,
        shows_state,
        demo_goxlr,
        command,
    } = cli;
    if page == Some(Page::Gallery) && !cfg!(feature = "dev-pages") {
        return Err(Cli::command().error(
            ErrorKind::InvalidValue,
            "the gallery is not in this build: build with `--features dev-pages` (cargo build -p openstentor)",
        ));
    }
    let Some(command) = command else {
        return Ok(Action::Gui(gui::Options {
            demo,
            console,
            page: page.map_or(0, Page::index),
            screenshot,
            size,
            advanced,
            theme,
            language,
            renderer,
            busy,
            state,
            computer_state,
            shows_state,
            demo_goxlr,
        }));
    };
    if page.is_some() || screenshot.is_some() {
        return Err(Cli::command().error(
            ErrorKind::ArgumentConflict,
            "--page and --screenshot only apply when opening the application, without a command",
        ));
    }
    match command {
        Cmd::Completions { shell } => Ok(Action::Completions(shell)),
        Cmd::Man => Ok(Action::Man),
        Cmd::CheckUpdate => Ok(Action::CheckUpdate {
            simulation: (!demo.is_empty()).then(|| crate::update::Simulation::from_states(&state)),
            json,
        }),
        Cmd::PlayFile { file, from } => Ok(Action::Play { file, from }),
        Cmd::Guest(GuestArgs { action: GuestAction::Invite { no_open } }) => {
            Ok(Action::GuestInvite { open: !no_open, json })
        }
        other => match task(other)? {
            Some(task) => Ok(Action::Run(Run { demo, console, json, task })),
            None => Err(usage_error("this command needs a subcommand; try --help")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Run {
        match parse(args) {
            Ok(Action::Run(r)) => r,
            other => panic!("expected a command, got {other:?}"),
        }
    }

    fn demonstration(models: &[DemoModel], command: Command) -> Run {
        Run { demo: models.to_vec(), console: None, json: false, task: Task::Call(command) }
    }

    #[test]
    fn several_consoles_can_be_simulated_and_one_of_them_chosen() {
        let both = [DemoModel::ProII, DemoModel::Duo];
        let Ok(Action::Gui(options)) = parse(&["--demo", "pro-ii", "--demo", "duo", "--console", "duo"])
        else {
            panic!("expected the application");
        };
        assert_eq!((options.demo.as_slice(), options.console.as_deref()), (&both[..], Some("duo")));
        let asked = run(&["--demo", "--demo", "duo", "channel", "1", "mute", "--console", "2"]);
        assert_eq!((asked.demo.as_slice(), asked.console.as_deref()), (&both[..], Some("2")));
        assert_eq!(run(&["consoles"]).task, Task::Call(Command::Consoles));
        assert_eq!(run(&["info"]).console, None);
    }

    #[test]
    fn the_look_for_a_new_version_is_a_command_and_a_flag_and_is_simulated_in_a_demo() {
        use crate::update::Simulation;
        let plain = Action::CheckUpdate { simulation: None, json: false };
        assert_eq!(parse(&["check-update"]).expect("parse"), plain);
        assert_eq!(parse(&["--check-update"]).expect("parse"), plain);
        assert_eq!(
            parse(&["--json", "check-update"]).expect("parse"),
            Action::CheckUpdate { simulation: None, json: true }
        );
        assert_eq!(
            parse(&["--demo", "--state", "update=new", "check-update"]).expect("parse"),
            Action::CheckUpdate { simulation: Some(Simulation::Newer), json: false }
        );
        assert_eq!(
            parse(&["--demo", "check-update"]).expect("parse"),
            Action::CheckUpdate { simulation: Some(Simulation::Latest), json: false }
        );
    }

    #[test]
    fn inviting_a_guest_is_a_command_that_opens_the_browser_unless_told_not_to() {
        assert_eq!(
            parse(&["guest", "invite"]).expect("parse"),
            Action::GuestInvite { open: true, json: false }
        );
        assert_eq!(
            parse(&["--json", "guest", "invite", "--no-open"]).expect("parse"),
            Action::GuestInvite { open: false, json: true }
        );
    }

    #[test]
    fn the_application_opens_without_a_command() {
        assert_eq!(parse::<&str>(&[]).expect("parse"), Action::Gui(gui::Options::default()));
        assert_eq!(
            parse(&["--demo", "--page", "shows"]).expect("parse"),
            Action::Gui(gui::Options { demo: vec![DemoModel::ProII], page: 1, ..Default::default() })
        );
        assert_eq!(
            parse(&["--demo", "duo", "--page", "shows"]).expect("parse"),
            Action::Gui(gui::Options { demo: vec![DemoModel::Duo], page: 1, ..Default::default() })
        );
        assert_eq!(
            parse(&["--page", "channels", "--size", "1280x800"]).expect("parse"),
            Action::Gui(gui::Options { page: 3, size: Some((1280, 800)), ..Default::default() })
        );
        assert_eq!(
            parse(&["--page", "recordings", "--screenshot", "/tmp/x.png"]).expect("parse"),
            Action::Gui(gui::Options {
                page: 7,
                screenshot: Some("/tmp/x.png".into()),
                ..Default::default()
            })
        );
    }

    #[test]
    fn the_theme_of_a_session_is_named_on_the_command_line() {
        use crate::theme::Choice;
        for (word, choice) in [("light", Choice::Light), ("dark", Choice::Dark), ("system", Choice::System)] {
            assert_eq!(
                parse(&["--demo", "--theme", word]).expect("parse"),
                Action::Gui(gui::Options {
                    demo: vec![DemoModel::ProII],
                    theme: Some(choice),
                    ..Default::default()
                })
            );
        }
        assert!(parse(&["--theme", "sepia"]).is_err());
    }

    #[test]
    fn the_language_of_a_session_is_named_on_the_command_line() {
        for word in ["en", "fr", "de", "nl", "it", "es", "zh", "ru", "da", "qps"] {
            assert_eq!(
                parse(&["--demo", "--language", word]).expect("parse"),
                Action::Gui(gui::Options {
                    demo: vec![DemoModel::ProII],
                    language: Some(word.to_string()),
                    ..Default::default()
                })
            );
        }
        assert!(parse(&["--language", "klingon"]).is_err());
        assert!(parse(&["--language", "fr-FR"]).is_err());
    }

    #[test]
    fn the_existing_commands_still_work() {
        assert_eq!(
            run(&["save-show", "--include-credentials", "--output", "/tmp/x"]).task,
            Task::Call(Command::ShowSave { include_credentials: true, output: Some("/tmp/x".into()) })
        );
        assert_eq!(run(&["info", "--demo"]), demonstration(&[DemoModel::ProII], Command::State));
        assert_eq!(run(&["info", "--demo", "duo"]), demonstration(&[DemoModel::Duo], Command::State));
        assert_eq!(run(&["--demo", "duo", "info"]).demo, [DemoModel::Duo]);
        assert_eq!(run(&["--demo", "info"]).demo, [DemoModel::ProII], "a command is never a model");
        assert_eq!(run(&["--demo", "pro-ii", "pads"]).demo, [DemoModel::ProII]);
        assert!(run(&["pads"]).demo.is_empty());
        assert!(parse(&["--demo", "nope", "info"]).is_err());
        assert_eq!(run(&["recordings"]).task, Task::Call(Command::Recordings));
        assert_eq!(run(&["pads"]).task, Task::Call(Command::Pads));
        assert_eq!(run(&["realign", "--demo"]).task, Task::Realign);
        assert!(run(&["--json", "watch"]).json);
        assert!(matches!(parse(&["--help"]), Err(e) if e.kind() == ErrorKind::DisplayHelp));
        assert!(matches!(parse(&["save-show", "-V"]), Err(e) if e.kind() == ErrorKind::DisplayVersion));
    }

    #[test]
    fn channels_can_be_named_or_numbered() {
        assert_eq!(
            run(&["channel", "3", "mute"]).task,
            Task::Call(Command::ChannelMute { channel: ChannelRef::Number(3), muted: true })
        );
        assert_eq!(
            run(&["channel", "V1", "mute", "off"]).task,
            Task::Call(Command::ChannelMute { channel: ChannelRef::Name("V1".into()), muted: false })
        );
        assert_eq!(
            run(&["channel", "2", "listen", "toggle"]).task,
            Task::Toggle { channel: ChannelRef::Number(2), what: Toggled::Listen }
        );
        assert_eq!(run(&["record", "toggle"]).task, Task::RecordToggle);
        assert_eq!(run(&["mute-all"]).task, Task::MuteAll(Switch::On));
        assert_eq!(run(&["mute-all", "toggle"]).task, Task::MuteAll(Switch::Toggle));
        assert_eq!(run(&["pad", "shown", "4"]).task, Task::PressShown { pad: 4 });
        assert_eq!(
            run(&["channel", "8", "level", "80%"]).task,
            Task::Call(Command::ChannelLevel { channel: ChannelRef::Number(8), level: 0.8 })
        );
        assert!(parse(&["channel", "8", "level", "loud"]).is_err());
    }

    #[test]
    fn pads_banks_recorder_and_shows() {
        assert_eq!(run(&["pad", "press", "2", "5"]).task, Task::Call(Command::PadPress { bank: 2, pad: 5 }));
        assert_eq!(
            run(&["pad", "save", "2", "5"]).task,
            Task::Call(Command::PadSave { bank: 2, pad: 5, cut: false, output: None })
        );
        assert_eq!(
            run(&["pad", "save", "1", "4", "--cut", "--output", "/tmp/x"]).task,
            Task::Call(Command::PadSave { bank: 1, pad: 4, cut: true, output: Some("/tmp/x".into()) })
        );
        assert!(parse(&["pad", "save", "1"]).is_err());
        assert_eq!(run(&["bank", "previous"]).task, Task::Call(Command::BankStep { step: -1 }));
        assert_eq!(run(&["record", "marker"]).task, Task::Call(Command::RecorderMarker));
        assert_eq!(run(&["recording", "play", "2"]).task, Task::Call(Command::RecordingPlay { uid: 2 }));
        assert_eq!(run(&["recording", "pause"]).task, Task::Call(Command::RecordingPause { uid: None }));
        assert_eq!(
            run(&["recording", "resume", "2"]).task,
            Task::Call(Command::RecordingResume { uid: Some(2) })
        );
        assert_eq!(run(&["recording", "stop"]).task, Task::Call(Command::RecordingStop { uid: None }));
        assert_eq!(
            run(&["recording", "seek", "2", "75.5"]).task,
            Task::Call(Command::RecordingSeek { uid: Some(2), seconds: 75.5 })
        );
        assert_eq!(
            run(&["recording", "seek", "2"]).task,
            Task::Call(Command::RecordingSeek { uid: Some(2), seconds: 0.0 })
        );
        assert!(parse(&["recording", "play"]).is_err());
        assert!(parse(&["recording", "seek"]).is_err());
        assert_eq!(
            run(&["recording", "delete", "3", "1"]).task,
            Task::Call(Command::RecordingDelete { uids: vec![3, 1], confirm: false })
        );
        assert_eq!(
            run(&["recording", "delete", "--yes", "3"]).task,
            Task::Call(Command::RecordingDelete { uids: vec![3], confirm: true })
        );
        assert!(parse(&["recording", "delete"]).is_err());
        assert_eq!(run(&["recordings"]).task, Task::Call(Command::Recordings), "the list keeps its name");
        assert_eq!(run(&["show", "list"]).task, Task::Call(Command::Shows));
        assert_eq!(
            run(&["show", "save", "--include-credentials"]).task,
            Task::Call(Command::ShowSave { include_credentials: true, output: None })
        );
        assert_eq!(run(&["raise"]).task, Task::Call(Command::AppShow));
    }

    #[test]
    fn the_virtual_channels_are_made_and_set_from_the_command_line() {
        let call = |args: &[&str]| run(args).task;
        assert_eq!(call(&["virtual", "list"]), Task::Call(Command::Mixes));
        assert_eq!(
            call(&["virtual", "create", "microphones", "--name", "Voices", "--offer"]),
            Task::Call(Command::MixCreate {
                start: Some("microphones".into()),
                name: Some("Voices".into()),
                offer: Some(true),
            })
        );
        assert_eq!(
            call(&["virtual", "channels", "Voices", "fader-1", "2"]),
            Task::Call(Command::MixChannels {
                mix: Pick::Name("Voices".into()),
                channels: vec![ChannelRef::Name("fader-1".into()), ChannelRef::Number(2)],
            })
        );
        assert_eq!(
            call(&["virtual", "effect", "1", "gate", "on", "threshold=-45", "--place", "2"]),
            Task::Call(Command::MixEffect {
                mix: Pick::Number(1),
                effect: "gate".into(),
                on: Some(true),
                settings: BTreeMap::from([("threshold".to_string(), -45.0)]),
                place: Some(2),
            })
        );
        assert_eq!(
            call(&["virtual", "offer", "Voices", "off"]),
            Task::Call(Command::MixOffer { mix: Pick::Name("Voices".into()), on: false })
        );
        for wrong in [
            ["virtual", "effect", "1", "gate", "threshold=low"],
            ["virtual", "effect", "1", "gate", "maybe"],
            ["virtual", "offer", "1", "toggle", ""],
        ] {
            let args: Vec<&str> = wrong.into_iter().filter(|a| !a.is_empty()).collect();
            assert!(parse(&args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn the_soundboard_plays_stops_and_lists() {
        assert_eq!(
            run(&["sound", "play", "Airhorn"]).task,
            Task::Call(Command::SoundPlay { name: "Airhorn".into() })
        );
        assert_eq!(
            run(&["sound", "play", "Sad", "trombone"]).task,
            Task::Call(Command::SoundPlay { name: "Sad trombone".into() })
        );
        assert_eq!(run(&["sound", "stop"]).task, Task::Call(Command::SoundStop { name: None }));
        assert_eq!(
            run(&["sound", "stop", "Airhorn"]).task,
            Task::Call(Command::SoundStop { name: Some("Airhorn".into()) })
        );
        assert_eq!(run(&["sound", "list"]).task, Task::Call(Command::Sounds));
        assert_eq!(
            run(&["composition", "run", "Be", "right", "back"]).task,
            Task::Call(Command::CompositionRun { id: None, name: Some("Be right back".into()) })
        );
        assert_eq!(run(&["composition", "list"]).task, Task::Call(Command::Compositions));
        assert_eq!(run(&["composition", "stop"]).task, Task::Call(Command::CompositionStop));
        assert!(parse(&["composition", "run"]).is_err());
        assert!(parse(&["sound", "play"]).is_err());
    }

    #[test]
    fn raw_access_keeps_its_explicit_flag() {
        assert_eq!(
            run(&["raw", "set", "0,10", "faderLevel", "64", "--unsafe"]).task,
            Task::Call(Command::RawSet {
                path: vec![0, 10],
                name: "faderLevel".into(),
                value: serde_json::json!(64),
                allow_unsafe: true
            })
        );
        assert_eq!(
            run(&["raw", "get", "0", "x"]).task,
            Task::Call(Command::RawGet { path: vec![0], name: "x".into(), allow_unsafe: false })
        );
        assert!(parse(&["raw", "set", "a,b", "x", "1"]).is_err());
        assert!(parse(&["set", "0,10", "faderLevel", "64"]).is_err());
    }

    #[test]
    fn watch_filters() {
        let Task::Watch(w) =
            run(&["watch", "--topic", "pad", "-t", "bank", "--channel", "2", "--meters", "5"]).task
        else {
            panic!("expected a watch");
        };
        assert_eq!(w.topics, vec![Topic::Pad, Topic::Bank, Topic::Meters]);
        assert_eq!(w.channels, vec![ChannelRef::Number(2)]);
        assert_eq!(w.meters_hz, Some(5));
        assert!(parse(&["watch", "--topic", "sound"]).is_err());
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(parse(&["export"]).is_err());
        assert!(parse(&["--include-credentials"]).is_err());
        assert!(parse(&["save-show", "--output"]).is_err());
        assert!(parse(&["--page", "nowhere"]).is_err());
        assert!(parse(&["--size", "wide"]).is_err());
        assert!(parse(&["--busy"]).is_err());
        assert!(parse(&["recordings", "--output", "x"]).is_err());
        assert!(parse(&["info", "--page", "shows"]).is_err());
        assert!(parse(&["channel", "3"]).is_err());
        assert!(parse(&["pad", "press", "1"]).is_err());
    }

    #[test]
    fn completions_and_manual() {
        assert_eq!(parse(&["completions", "bash"]).expect("parse"), Action::Completions(Shell::Bash));
        assert_eq!(parse(&["man"]).expect("parse"), Action::Man);
        assert!(parse(&["completions", "klingon"]).is_err());
    }

    #[test]
    fn values_keep_their_type() {
        assert_eq!(parse_value("true"), serde_json::json!(true));
        assert_eq!(parse_value("12"), serde_json::json!(12));
        assert_eq!(parse_value("0.5"), serde_json::json!(0.5));
        assert_eq!(parse_value("hello"), serde_json::json!("hello"));
    }
}
