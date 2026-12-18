//! Turns a [`Command`] into an answer or into console writes. Pure: it only looks at a
//! [`Snapshot`], so the application and the command line (when it holds the console itself) run
//! exactly the same rules.

use std::path::{Path, PathBuf};
use std::time::Duration;

use openstentor_device::Capability;
use openstentor_device::arrange::{self, Cause, Fault, Places};
use openstentor_device::inputs::Source;
use openstentor_device::layout::Layout;
use openstentor_device::recordings::{self, RecorderState};
use openstentor_device::{controls, pads};
use openstentor_protocol::{Change, Node, Value};
use serde::Serialize;
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::hub::{Filter, Whose};
use super::read;
use super::types::{ChannelRef, Command, ParamDoc, ShowEntry, SubscribeParams, Topic, VERSION};
use crate::pages::EditFn;
use crate::paths;
use crate::shows;
use crate::view::ConsoleState;
use crate::worker::Link;

/// Number of channels on the console: six faders and three virtual ones.
pub const CHANNELS: usize = 9;

/// Where a request comes from. The network never reaches developer commands or arbitrary paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Local,
    Network,
}

/// The latest known state of the console.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub link: Link,
    pub detail: String,
    pub state: ConsoleState,
}

impl Snapshot {
    pub fn empty() -> Snapshot {
        Snapshot { link: Link::Searching, detail: String::new(), state: ConsoleState::default() }
    }

    fn tree(&self) -> Result<&Node, ApiError> {
        self.state.tree.as_deref().ok_or_else(|| {
            ApiError::new(
                ErrorCode::NotConnected,
                "the console is not connected yet; check that it is plugged in and that OpenStentor shows it",
            )
        })
    }
}

pub struct Context<'a> {
    pub access: Access,
    pub shows_dir: &'a Path,
}

/// What the caller has to do to finish the request.
pub enum Outcome {
    Done(Json),
    /// Writes to compute from the live tree and send, then answer with `result`.
    Edit {
        edit: EditFn,
        result: Json,
    },
    SaveShow {
        include_credentials: bool,
        output: Option<PathBuf>,
    },
    /// The list of consoles, which only the application knows.
    Consoles,
    AppShow,
    MidiNote {
        channel: u8,
        note: u8,
        velocity: u8,
        duration_ms: u32,
    },
    /// Saves the sound of the pad `index` to this computer, into `output` or the default folder.
    PadSave {
        index: i32,
        cut: bool,
        output: Option<PathBuf>,
    },
    /// Deletes these recordings from the console one at a time and answers when they are gone.
    Delete {
        uids: Vec<i64>,
    },
    Subscribe(Filter),
    Unsubscribe,
}

fn to_json<T: Serialize>(value: &T) -> Json {
    serde_json::to_value(value).unwrap_or(Json::Null)
}

fn invalid(message: impl Into<String>) -> ApiError {
    ApiError::new(ErrorCode::InvalidParams, message)
}

/// Strip index of a channel reference.
pub fn resolve_channel(snap: &Snapshot, channel: &ChannelRef) -> Result<usize, ApiError> {
    let count = if snap.state.strips.is_empty() { CHANNELS } else { snap.state.strips.len() };
    let by_number = |n: u32| match usize::try_from(n) {
        Ok(n) if (1..=count).contains(&n) => Ok(n - 1),
        _ => Err(ApiError::new(
            ErrorCode::UnknownChannel,
            format!("channel {n} does not exist; channels are numbered 1 to {count}"),
        )),
    };
    let name = match channel {
        ChannelRef::Number(n) => return by_number(*n),
        ChannelRef::Name(name) => name.trim(),
    };
    if let Ok(n) = name.parse::<u32>() {
        return by_number(n);
    }
    let names = snap.state.tree.as_deref().map(read::source_names).unwrap_or_default();
    let wanted = name.to_lowercase();
    let by = |keep: &dyn Fn(usize, &crate::view::StripState) -> bool| -> Vec<usize> {
        let rows = snap.state.strips.iter().enumerate();
        rows.filter(|(i, s)| keep(*i, s)).map(|(i, _)| i).collect()
    };
    let mut matches = by(&|_, s| s.label.to_lowercase() == wanted);
    if matches.is_empty() {
        matches = by(&|i, s| {
            (s.given && s.name.to_lowercase() == wanted)
                || names.get(i).is_some_and(|n| n.to_lowercase() == wanted)
        });
    }
    match matches.as_slice() {
        [one] => Ok(*one),
        [] if snap.state.strips.is_empty() => Err(ApiError::new(
            ErrorCode::NotConnected,
            "channel names are known once the console is connected; use the number meanwhile",
        )),
        [] => Err(ApiError::new(
            ErrorCode::UnknownChannel,
            format!(
                "no channel is called \"{name}\"; use a number from 1 to {count}, a label such as V1, the name given to the channel, or a source name"
            ),
        )),
        _ => Err(ApiError::new(
            ErrorCode::AmbiguousChannel,
            format!("\"{name}\" matches several channels; use the channel number"),
        )),
    }
}

#[derive(Clone, Copy, Debug)]
enum Record {
    Start,
    Pause,
    Resume,
    Stop,
    Marker,
}

#[derive(Clone, Debug)]
enum Plan {
    Mute { strip: usize, muted: bool },
    Listen { strip: usize, on: bool },
    Level { strip: usize, level: f32 },
    Pad { bank: usize, slot: usize },
    PadEdge { bank: usize, slot: usize, down: bool },
    Bank(usize),
    BankStep(i32),
    Record(Record),
    PlayRecording { file: String },
    Pause,
    Resume,
    StopPlayer,
    Seek { seconds: f64 },
    Raw { path: Vec<usize>, name: String, value: Value },
}

fn writes(plan: &Plan, tree: &Node) -> Vec<Change> {
    match plan {
        Plan::Mute { strip, muted } => controls::strips(tree)
            .get(*strip)
            .and_then(|s| controls::mute_write(s, *muted))
            .into_iter()
            .collect(),
        Plan::Listen { strip, on } => {
            let strips = controls::strips(tree);
            let Some(target) = strips.get(*strip).filter(|s| !s.is_virtual) else { return Vec::new() };
            let current = target
                .channel
                .as_ref()
                .and_then(|c| tree.at(c))
                .and_then(|c| c.prop("channelCueEnable"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if current == *on {
                Vec::new()
            } else {
                controls::press_writes(tree, controls::Button::Listen(*strip))
            }
        }
        Plan::Level { strip, level } => {
            let strips = controls::strips(tree);
            match strips.get(*strip).filter(|s| s.is_virtual) {
                Some(target) => controls::level_writes(tree, target, *level),
                None => Vec::new(),
            }
        }
        Plan::Pad { bank, slot } => {
            controls::press_writes(tree, controls::Button::Pad(bank * pads::Grid::of(tree).per_bank() + slot))
        }
        Plan::PadEdge { bank, slot, down } => controls::hold_writes(
            tree,
            controls::Button::Pad(bank * pads::Grid::of(tree).per_bank() + slot),
            *down,
        ),
        Plan::Bank(bank) => pads::selected_bank_write(tree, *bank).into_iter().collect(),
        Plan::BankStep(step) => {
            let current = pads::selected_bank(tree).unwrap_or(0) as i32;
            let next = (current + step).rem_euclid(pads::BANKS as i32) as usize;
            pads::selected_bank_write(tree, next).into_iter().collect()
        }
        Plan::Record(action) => {
            let state = recordings::recorder(tree).state;
            let write = match (action, state) {
                (Record::Start, RecorderState::Idle)
                | (Record::Pause, RecorderState::Recording)
                | (Record::Resume, RecorderState::Paused) => recordings::record_toggle_write(tree),
                (Record::Stop, _) => recordings::stop_write(tree),
                (Record::Marker, _) => recordings::marker_write(tree),
                _ => None,
            };
            write.into_iter().collect()
        }
        Plan::PlayRecording { file } => recordings::play_writes(tree, file),
        Plan::Pause => recordings::pause_writes(tree),
        Plan::Resume => recordings::resume_writes(tree),
        Plan::StopPlayer => recordings::player_stop_writes(tree),
        Plan::Seek { seconds } => recordings::seek_write(tree, *seconds).into_iter().collect(),
        Plan::Raw { path, name, value } => {
            vec![Change::PropertyChanged { path: path.clone(), name: name.clone(), value: value.clone() }]
        }
    }
}

fn bank_index(bank: u8) -> Result<usize, ApiError> {
    match usize::from(bank) {
        b @ 1..=pads::BANKS => Ok(b - 1),
        _ => Err(invalid(format!("bank must be between 1 and {}", pads::BANKS))),
    }
}

fn record_check(tree: &Node, action: Record) -> Result<(), ApiError> {
    let state = recordings::recorder(tree).state;
    let wrong = |why: &str| Err(ApiError::new(ErrorCode::WrongState, why));
    match (action, state) {
        (Record::Start, RecorderState::Idle)
        | (Record::Pause, RecorderState::Recording)
        | (Record::Resume, RecorderState::Paused) => Ok(()),
        (Record::Stop | Record::Marker, s) if s.is_running() => Ok(()),
        (_, RecorderState::Unavailable) => wrong("there is no storage to record to"),
        (_, RecorderState::Unknown(_)) => wrong("the recorder state is not known yet"),
        (Record::Start, _) => wrong("a recording is already running"),
        (Record::Pause, _) => wrong("only a running recording can be paused"),
        (Record::Resume, _) => wrong("only a paused recording can be resumed"),
        (Record::Stop, _) => wrong("no recording is running"),
        (Record::Marker, _) => wrong("a marker needs a running recording"),
    }
}

fn plan_for(cmd: &Command, snap: &Snapshot, ctx: &Context) -> Result<Option<Plan>, ApiError> {
    let plan = match cmd {
        Command::ChannelMute { channel, muted } => {
            snap.tree()?;
            Plan::Mute { strip: resolve_channel(snap, channel)?, muted: *muted }
        }
        Command::ChannelListen { channel, on } => {
            snap.tree()?;
            let strip = resolve_channel(snap, channel)?;
            if snap.state.strips.get(strip).is_some_and(|s| s.is_virtual) {
                return Err(ApiError::new(ErrorCode::NotAllowed, "virtual channels have no listen button"));
            }
            Plan::Listen { strip, on: *on }
        }
        Command::ChannelLevel { channel, level } => {
            snap.tree()?;
            let strip = resolve_channel(snap, channel)?;
            if !snap.state.strips.get(strip).is_some_and(|s| s.is_virtual) {
                let strips = &snap.state.strips;
                let first = strips.iter().position(|s| s.is_virtual).map_or(7, |i| i + 1);
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    format!(
                        "only virtual faders (channels {first} to {}) can be moved by a program; the level of a physical channel follows its hardware fader",
                        strips.len().max(first)
                    ),
                ));
            }
            if !level.is_finite() || !(0.0..=1.0).contains(level) {
                return Err(invalid("level must be between 0 and 1"));
            }
            Plan::Level { strip, level: *level }
        }
        Command::PadPress { bank, pad } => {
            let tree = snap.tree()?;
            let bank = bank_index(*bank)?;
            let grid = pads::Grid::of(tree);
            let slot = usize::from(*pad)
                .checked_sub(1)
                .filter(|s| *s < grid.per_bank())
                .ok_or_else(|| invalid(format!("pad must be between 1 and {}", grid.per_bank())))?;
            let assigned = grid.pad_index(bank, slot).and_then(|i| pads::find_pad(tree, i)).is_some();
            if !assigned {
                return Err(ApiError::new(
                    ErrorCode::UnknownPad,
                    format!("pad {} of bank {} is empty", slot + 1, bank + 1),
                ));
            }
            Plan::Pad { bank, slot }
        }
        Command::PadHold { bank, pad, down } => {
            let tree = snap.tree()?;
            let bank = bank_index(*bank)?;
            let grid = pads::Grid::of(tree);
            let slot = usize::from(*pad)
                .checked_sub(1)
                .filter(|s| *s < grid.per_bank())
                .ok_or_else(|| invalid(format!("pad must be between 1 and {}", grid.per_bank())))?;
            let found = grid.pad_index(bank, slot).and_then(|i| pads::find_pad(tree, i));
            let Some(found) = found else {
                return Err(ApiError::new(
                    ErrorCode::UnknownPad,
                    format!("pad {} of bank {} is empty", slot + 1, bank + 1),
                ));
            };
            if !crate::view::is_hold(&found) {
                return Err(invalid(format!(
                    "pad {} of bank {} does not play while held; use pad.press",
                    slot + 1,
                    bank + 1
                )));
            }
            Plan::PadEdge { bank, slot, down: *down }
        }
        Command::BankSelect { bank } => {
            snap.tree()?;
            Plan::Bank(bank_index(*bank)?)
        }
        Command::BankStep { step } => {
            snap.tree()?;
            Plan::BankStep(i32::from(*step))
        }
        Command::RecorderStart => record_plan(snap, Record::Start)?,
        Command::RecorderPause => record_plan(snap, Record::Pause)?,
        Command::RecorderResume => record_plan(snap, Record::Resume)?,
        Command::RecorderStop => record_plan(snap, Record::Stop)?,
        Command::RecorderMarker => record_plan(snap, Record::Marker)?,
        Command::RecordingPlay { uid } => {
            let tree = snap.tree()?;
            let file = known_recording(tree, *uid)?
                .path
                .ok_or_else(|| invalid("the console gives no file for this recording"))?;
            let player = recordings::player(tree);
            if player.path.as_deref() == Some(file.as_str())
                && player.state == recordings::PlayerState::Playing
            {
                return Err(wrong_state("this recording is already playing"));
            }
            Plan::PlayRecording { file }
        }
        Command::RecordingPause { uid } => {
            let player = loaded_player(snap.tree()?, *uid)?;
            if player.state != recordings::PlayerState::Playing {
                return Err(wrong_state("only a recording that plays can be paused"));
            }
            Plan::Pause
        }
        Command::RecordingResume { uid } => {
            let player = loaded_player(snap.tree()?, *uid)?;
            if player.state != recordings::PlayerState::Paused {
                return Err(wrong_state("only a paused recording can be resumed"));
            }
            Plan::Resume
        }
        Command::RecordingStop { uid } => {
            loaded_player(snap.tree()?, *uid)?;
            Plan::StopPlayer
        }
        Command::RecordingSeek { uid, seconds } => {
            let tree = snap.tree()?;
            snap.state
                .capabilities
                .require(Capability::PlayerSeek)
                .map_err(|_| off(Capability::PlayerSeek, "moving around in a recording"))?;
            if !seconds.is_finite() || *seconds < 0.0 {
                return Err(invalid("seconds must be a number from 0"));
            }
            loaded_player(tree, *uid)?;
            Plan::Seek { seconds: *seconds }
        }
        Command::RawSet { path, name, value, allow_unsafe } => {
            let reason = snap.tree().ok().and_then(|tree| source_reason(tree, path, name, value));
            raw_guard(ctx, *allow_unsafe, reason)?;
            let tree = snap.tree()?;
            if tree.at(path).is_none() {
                return Err(invalid("no node at this path"));
            }
            if name == "mixLevelWithAnchor" {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    "writing mixLevelWithAnchor cut the sound on a real console, so it is refused",
                ));
            }
            if NEVER_RAW.contains(&name.as_str()) {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    format!("{name} restarts the console, updates it or takes its storage, so it is refused"),
                ));
            }
            let value = json_to_value(value)?;
            let change =
                Change::PropertyChanged { path: path.clone(), name: name.clone(), value: value.clone() };
            openstentor_device::guard::check(Some(tree), &change)
                .map_err(|refusal| ApiError::new(ErrorCode::NotAllowed, refusal.to_string()))?;
            Plan::Raw { path: path.clone(), name: name.clone(), value }
        }
        _ => return Ok(None),
    };
    Ok(Some(plan))
}

fn pad_save(
    snap: &Snapshot,
    ctx: &Context,
    (bank, pad, cut): (u8, u8, bool),
    output: Option<&PathBuf>,
) -> Result<Outcome, ApiError> {
    if output.is_some() && ctx.access != Access::Local {
        return Err(ApiError::new(ErrorCode::NotAllowed, "choosing the folder is only possible locally"));
    }
    let tree = snap.tree()?;
    let bank = bank_index(bank)?;
    let grid = pads::Grid::of(tree);
    let slot = usize::from(pad)
        .checked_sub(1)
        .filter(|s| *s < grid.per_bank())
        .ok_or_else(|| invalid(format!("pad must be between 1 and {}", grid.per_bank())))?;
    let index = grid.pad_index(bank, slot).ok_or_else(|| invalid("no such pad"))?;
    let found = pads::find_pad(tree, index).ok_or_else(|| {
        ApiError::new(ErrorCode::UnknownPad, format!("pad {} of bank {} is empty", slot + 1, bank + 1))
    })?;
    if found.kind != pads::PadType::Sound || found.file_path.is_empty() {
        return Err(ApiError::new(
            ErrorCode::UnknownPad,
            format!("pad {} of bank {} has no sound to save", slot + 1, bank + 1),
        ));
    }
    Ok(Outcome::PadSave { index, cut, output: output.cloned() })
}

fn wrong_state(why: &str) -> ApiError {
    ApiError::new(ErrorCode::WrongState, why)
}

fn off(capability: Capability, what: &str) -> ApiError {
    ApiError::new(
        ErrorCode::NotAllowed,
        format!(
            "{what} is still being checked on a real console: turn it on in Settings, Under test, or name \"{}\" in OPENSTENTOR_CAPABILITIES",
            capability.name()
        ),
    )
}

/// The player has a recording, and it is `uid` when one is given.
fn loaded_player(tree: &Node, uid: Option<i64>) -> Result<recordings::Player, ApiError> {
    let player = recordings::player(tree);
    if player.path.is_none() {
        return Err(wrong_state("the player has no recording; start one with recording.play"));
    }
    if let Some(uid) = uid
        && recordings::loaded_recording(tree).and_then(|r| r.uid) != Some(uid)
    {
        return Err(wrong_state("the player has another recording"));
    }
    Ok(player)
}

fn known_recording(tree: &Node, uid: i64) -> Result<recordings::Recording, ApiError> {
    recordings::recordings(tree)
        .into_iter()
        .find(|r| r.uid == Some(uid))
        .ok_or_else(|| invalid(format!("no recording has the number {uid}; recordings.list gives them")))
}

fn record_plan(snap: &Snapshot, action: Record) -> Result<Plan, ApiError> {
    record_check(snap.tree()?, action)?;
    Ok(Plan::Record(action))
}

/// Properties the guard of the session lets through for the application itself, and that a raw write
/// must not reach.
const NEVER_RAW: &[&str] = &[
    "powerOffRequest",
    "updateInitiateRequested",
    "updateRebootRequested",
    "transferModeType",
    "remountPadStorage",
];

fn raw_guard(ctx: &Context, allow_unsafe: bool, reason: Option<String>) -> Result<(), ApiError> {
    if ctx.access != Access::Local {
        return Err(ApiError::new(ErrorCode::NotAllowed, "raw access is only available on the local socket"));
    }
    if !allow_unsafe {
        let confirm =
            "raw access can damage the console's configuration: pass \"unsafe\": true (--unsafe) to confirm";
        return Err(ApiError::new(
            ErrorCode::NotAllowed,
            match reason {
                Some(reason) => format!("{reason}; {confirm}"),
                None => confirm.into(),
            },
        ));
    }
    Ok(())
}

/// What the Channels page would ask about before a raw write of `channelInputSource`: a source that
/// would be on two channels, or one that would be heard as soon as it arrives. `None` for any other
/// write.
fn source_reason(tree: &Node, path: &[usize], name: &str, value: &Json) -> Option<String> {
    if name != "channelInputSource" {
        return None;
    }
    let [index] = path else { return None };
    tree.children_named("CHANNEL").find(|(at, _)| at == index)?;
    let source = i32::try_from(value.as_i64()?).ok()?;
    let change =
        Change::PropertyChanged { path: path.to_vec(), name: name.into(), value: Value::Int(source) };
    let choice = arrange::following(tree, &[change]);
    let layout = Layout::of(tree);
    let named = |id: i64| Source::from_id(id).shown_on(&layout);
    if choice.from.check().is_ok()
        && let Err(fault) = choice.to.check()
    {
        return Some(match fault {
            Fault::Twice(source) => format!("{source} would be on two channels"),
            Fault::Overlaps { fader } => {
                format!("that source uses an input that channel {fader} already plays")
            }
            other => other.to_string(),
        });
    }
    let heard = arrange::heard(tree, &Places::at_connection(tree), &choice.from, &choice.to);
    let first = heard.first()?;
    let cause = match &first.cause {
        Cause::Up => "its fader is up and the channel is not muted",
        Cause::Unknown => "the console does not tell whether its fader is up",
        Cause::Listened => "the channel is in listen mode",
        Cause::OwnLevel(_) => "some mixes play it at a level of its own",
    };
    let feedback = if first.microphone {
        ", and a microphone can feed back into the speakers or the headphones"
    } else {
        ""
    };
    Some(format!(
        "{} would be heard at once on channel {}: {cause}{feedback}",
        named(first.source),
        choice.to.label(first.fader)
    ))
}

fn json_to_value(value: &Json) -> Result<Value, ApiError> {
    match value {
        Json::Bool(b) => Ok(Value::Bool(*b)),
        Json::String(s) => Ok(Value::String(s.clone())),
        Json::Number(n) => match n.as_i64().map(i32::try_from) {
            Some(Ok(i)) => Ok(Value::Int(i)),
            _ => n.as_f64().map(Value::Double).ok_or_else(|| invalid("number out of range")),
        },
        _ => Err(invalid("value must be a boolean, a number or a string")),
    }
}

pub fn run(cmd: &Command, snap: &Snapshot, ctx: &Context) -> Result<Outcome, ApiError> {
    if let Some(plan) = plan_for(cmd, snap, ctx)? {
        let result = json!({ "ok": true });
        return Ok(Outcome::Edit { edit: Box::new(move |tree| writes(&plan, tree)), result });
    }
    let done = |value: Json| Ok(Outcome::Done(value));
    match cmd {
        Command::Version => {
            let mut version = json!({
                "api_version": VERSION,
                "app": "openstentor",
                "app_version": env!("CARGO_PKG_VERSION"),
            });
            if ctx.access == Access::Local {
                let shown = |path: PathBuf| path.to_string_lossy().into_owned();
                version["program"] = json!(std::env::current_exe().ok().map(shown));
                version["folder"] = json!(shown(paths::data_dir()));
            }
            done(version)
        }
        Command::Consoles => Ok(Outcome::Consoles),
        Command::State => done(to_json(&read::state(snap.link, &snap.detail, &snap.state))),
        Command::Channels => done(to_json(&read::channels(&snap.state))),
        Command::Pads => done(to_json(&read::pad_list(snap.tree()?))),
        Command::Recordings => done(to_json(&read::recordings(snap.tree()?))),
        Command::Recorder => done(to_json(&read::recorder(snap.state.tree.as_deref()))),
        Command::Shows => done(to_json(&show_entries(ctx))),
        Command::ParamList => done(to_json(&param_docs())),
        Command::ParamGet { name } => done(param_get(snap, name)?),
        Command::ParamSet { name, value } => run(&param_set(name, value)?, snap, ctx),
        Command::ShowSave { include_credentials, output } => {
            if output.is_some() && ctx.access != Access::Local {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    "choosing the folder is only possible locally",
                ));
            }
            if *include_credentials && ctx.access != Access::Local {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    "a show with its passwords can only be saved locally",
                ));
            }
            snap.tree()?;
            Ok(Outcome::SaveShow { include_credentials: *include_credentials, output: output.clone() })
        }
        Command::RawGet { path, name, allow_unsafe } => {
            raw_guard(ctx, *allow_unsafe, None)?;
            let tree = snap.tree()?;
            let node = tree.at(path).ok_or_else(|| invalid("no node at this path"))?;
            let value =
                node.prop(name).ok_or_else(|| invalid(format!("this node has no property {name}")))?;
            done(json!({ "node": node.name, "name": name, "value": read::value_json(value) }))
        }
        Command::MidiNote { channel, note, velocity, duration_ms } => {
            if !(1..=16).contains(channel) {
                return Err(invalid("MIDI channel must be between 1 and 16"));
            }
            if *note > 127 || *velocity > 127 {
                return Err(invalid("note and velocity must be between 0 and 127"));
            }
            if *duration_ms > 5000 {
                return Err(invalid("duration_ms must not exceed 5000"));
            }
            Ok(Outcome::MidiNote {
                channel: *channel,
                note: *note,
                velocity: *velocity,
                duration_ms: *duration_ms,
            })
        }
        Command::AppShow => Ok(Outcome::AppShow),
        Command::PadSave { bank, pad, cut, output } => {
            pad_save(snap, ctx, (*bank, *pad, *cut), output.as_ref())
        }
        Command::Subscribe(params) => Ok(Outcome::Subscribe(filter_for(params, snap)?)),
        Command::Unsubscribe => Ok(Outcome::Unsubscribe),
        Command::RecordingDelete { uids, confirm } => {
            if ctx.access != Access::Local {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    "deleting recordings is only possible on the local socket",
                ));
            }
            let tree = snap.tree()?;
            snap.state
                .capabilities
                .require(Capability::DeleteRecordings)
                .map_err(|_| off(Capability::DeleteRecordings, "deleting recordings from the console"))?;
            if uids.is_empty() {
                return Err(invalid("uids must name at least one recording"));
            }
            let mut seen = std::collections::BTreeSet::new();
            for uid in uids {
                known_recording(tree, *uid)?;
                if !seen.insert(*uid) {
                    return Err(invalid(format!("the recording {uid} is named twice")));
                }
            }
            if !confirm {
                return Err(ApiError::new(
                    ErrorCode::NotAllowed,
                    "deleting a recording cannot be undone: pass \"confirm\": true (--yes) once you know you have a copy",
                ));
            }
            Ok(Outcome::Delete { uids: uids.clone() })
        }
        _ => Err(ApiError::new(ErrorCode::Internal, "command without an implementation")),
    }
}

fn show_entries(ctx: &Context) -> Vec<ShowEntry> {
    shows::list(ctx.shows_dir)
        .into_iter()
        .map(|s| ShowEntry {
            file: s.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path: (ctx.access == Access::Local).then(|| s.path.display().to_string()),
            name: s.name,
            exported_at: s.exported_at.map(|t| t.to_string()),
            firmware: s.firmware,
            credentials_removed: s.redacted,
        })
        .collect()
}

/// Meter events per second when the subscriber does not say.
pub const DEFAULT_METERS_HZ: u8 = 10;

fn filter_for(params: &SubscribeParams, snap: &Snapshot) -> Result<Filter, ApiError> {
    let topics = if params.topics.is_empty() {
        Topic::ALL.iter().filter(|t| **t != Topic::Meters).fold(0, |m, t| m | t.bit())
    } else {
        params.topics.iter().fold(0, |m, t| m | t.bit())
    };
    let channels = params
        .channels
        .iter()
        .map(|c| resolve_channel(snap, c).map(|i| u8::try_from(i + 1).unwrap_or(u8::MAX)))
        .collect::<Result<Vec<_>, _>>()?;
    let hz = params.meters_hz.unwrap_or(DEFAULT_METERS_HZ).clamp(1, 30);
    Ok(Filter {
        topics,
        channels: (!channels.is_empty()).then_some(channels),
        meters_interval: Duration::from_millis(1000 / u64::from(hz)),
        whose: Whose::default(),
    })
}

enum Param<'a> {
    Device,
    Firmware,
    ShowName,
    Connection,
    RecorderState,
    RecorderElapsed,
    PadsBank,
    ChannelLabel(&'a str),
    ChannelMute(&'a str),
    ChannelListen(&'a str),
    ChannelLevel(&'a str),
    PadName(u8, u8),
    PadActive(u8, u8),
}

fn parse_param(name: &str) -> Result<Param<'_>, ApiError> {
    let parts: Vec<&str> = name.split('.').collect();
    let number = |t: &str| t.parse::<u8>().map_err(|_| invalid(format!("\"{t}\" is not a number")));
    let found = match parts.as_slice() {
        ["console", "device"] => Param::Device,
        ["console", "firmware"] => Param::Firmware,
        ["console", "show"] => Param::ShowName,
        ["connection", "state"] => Param::Connection,
        ["recorder", "state"] => Param::RecorderState,
        ["recorder", "elapsed_ms"] => Param::RecorderElapsed,
        ["pads", "bank"] => Param::PadsBank,
        ["channel", c, "label"] => Param::ChannelLabel(c),
        ["channel", c, "mute"] => Param::ChannelMute(c),
        ["channel", c, "listen"] => Param::ChannelListen(c),
        ["channel", c, "level"] => Param::ChannelLevel(c),
        ["pad", b, p, "name"] => Param::PadName(number(b)?, number(p)?),
        ["pad", b, p, "active"] => Param::PadActive(number(b)?, number(p)?),
        _ => {
            return Err(ApiError::new(
                ErrorCode::UnknownParameter,
                format!("unknown parameter \"{name}\"; `param.list` lists them"),
            ));
        }
    };
    Ok(found)
}

fn param_get(snap: &Snapshot, name: &str) -> Result<Json, ApiError> {
    let state = &snap.state;
    let channel = |c: &str| -> Result<crate::view::StripState, ApiError> {
        let i = resolve_channel(snap, &ChannelRef::from(c))?;
        state
            .strips
            .get(i)
            .cloned()
            .ok_or_else(|| ApiError::new(ErrorCode::NotConnected, "the console is not connected yet"))
    };
    let pad = |b: u8, p: u8| -> Result<crate::view::PadState, ApiError> {
        let tree = snap.tree()?;
        let per_bank = pads::Grid::of(tree).per_bank();
        let (bank, slot) = (bank_index(b)?, usize::from(p).checked_sub(1).filter(|s| *s < per_bank));
        let slot = slot.ok_or_else(|| invalid(format!("pad must be between 1 and {per_bank}")))?;
        let banks = pads::banks(tree);
        let found =
            banks.into_iter().find(|x| x.index == bank).and_then(|x| x.slots.get(slot).cloned().flatten());
        Ok(match found {
            Some(p) => crate::view::PadState {
                label: p.name,
                colour: None,
                assigned: true,
                active: p.active,
                progress: p.progress as f32,
                hold: false,
                latched: false,
            },
            None => crate::view::PadState {
                label: String::new(),
                colour: None,
                assigned: false,
                active: false,
                progress: 0.0,
                hold: false,
                latched: false,
            },
        })
    };
    Ok(match parse_param(name)? {
        Param::Device => json!(state.device),
        Param::Firmware => json!(state.firmware),
        Param::ShowName => json!(state.show),
        Param::Connection => json!(read::link_name(snap.link)),
        Param::RecorderState => json!(read::recorder(state.tree.as_deref()).state),
        Param::RecorderElapsed => json!(read::recorder(state.tree.as_deref()).elapsed_ms),
        Param::PadsBank => {
            snap.tree()?;
            json!(state.bank + 1)
        }
        Param::ChannelLabel(c) => json!(channel(c)?.label),
        Param::ChannelMute(c) => json!(channel(c)?.muted),
        Param::ChannelListen(c) => json!(channel(c)?.listening),
        Param::ChannelLevel(c) => {
            json!(read::channels(state).get(resolve_channel(snap, &ChannelRef::from(c))?).map(|c| c.level))
        }
        Param::PadName(b, p) => json!(pad(b, p)?.label),
        Param::PadActive(b, p) => json!(pad(b, p)?.active),
    })
}

fn as_bool(value: &Json) -> Result<bool, ApiError> {
    match value {
        Json::Bool(b) => Ok(*b),
        Json::Number(n) if n.as_i64() == Some(1) => Ok(true),
        Json::Number(n) if n.as_i64() == Some(0) => Ok(false),
        Json::String(s) => match s.trim().to_lowercase().as_str() {
            "true" | "on" | "yes" | "1" => Ok(true),
            "false" | "off" | "no" | "0" => Ok(false),
            _ => Err(invalid("expected true or false")),
        },
        _ => Err(invalid("expected true or false")),
    }
}

fn as_f64(value: &Json) -> Result<f64, ApiError> {
    match value {
        Json::Number(n) => n.as_f64().ok_or_else(|| invalid("number out of range")),
        Json::String(s) => s.trim().parse().map_err(|_| invalid("expected a number")),
        _ => Err(invalid("expected a number")),
    }
}

fn param_set(name: &str, value: &Json) -> Result<Command, ApiError> {
    let read_only = || ApiError::new(ErrorCode::ReadOnly, format!("\"{name}\" cannot be changed"));
    Ok(match parse_param(name)? {
        Param::ChannelMute(c) => {
            Command::ChannelMute { channel: ChannelRef::from(c), muted: as_bool(value)? }
        }
        Param::ChannelListen(c) => {
            Command::ChannelListen { channel: ChannelRef::from(c), on: as_bool(value)? }
        }
        Param::ChannelLevel(c) => {
            Command::ChannelLevel { channel: ChannelRef::from(c), level: as_f64(value)? as f32 }
        }
        Param::PadsBank => {
            let bank = as_f64(value)?;
            if bank.fract() != 0.0 || !(1.0..=255.0).contains(&bank) {
                return Err(invalid("bank must be a whole number between 1 and 8"));
            }
            Command::BankSelect { bank: bank as u8 }
        }
        _ => return Err(read_only()),
    })
}

fn doc(name: &str, kind: &str, writable: bool, description: &str) -> ParamDoc {
    ParamDoc { name: name.into(), kind: kind.into(), writable, description: description.into() }
}

pub fn param_docs() -> Vec<ParamDoc> {
    vec![
        doc("console.device", "text", false, "Name of the console"),
        doc("console.firmware", "text", false, "Firmware version, when known"),
        doc("console.show", "text", false, "Name of the show loaded on the console"),
        doc("connection.state", "text", false, "searching, connecting, connected, demo, failed..."),
        doc("recorder.state", "text", false, "idle, recording, paused, unavailable or unknown"),
        doc("recorder.elapsed_ms", "integer", false, "Duration of the current recording"),
        doc("pads.bank", "integer", true, "Pad bank shown on the console, 1 to 8"),
        doc(
            "channel.<n>.label",
            "text",
            false,
            "Label of channel <n>: 1 to 6, V1 to V3 (a Duo: 1 to 4, V1 to V5)",
        ),
        doc("channel.<n>.mute", "boolean", true, "Channel output muted"),
        doc("channel.<n>.listen", "boolean", true, "Listen (cue) on a physical channel"),
        doc("channel.<n>.level", "number", true, "Level from 0 to 1; writable on virtual faders only"),
        doc("pad.<bank>.<pad>.name", "text", false, "Name of a pad, bank and pad from 1"),
        doc("pad.<bank>.<pad>.active", "boolean", false, "Pad is playing or lit"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::StripState;
    use openstentor_device::Capabilities;

    fn strip(label: &str, is_virtual: bool) -> StripState {
        StripState {
            name: String::new(),
            given: false,
            mic: false,
            detached: false,
            can_hand_back: false,
            label: label.into(),
            colour: None,
            level: 0.5,
            anchor: None,
            muted: false,
            listening: false,
            is_virtual,
        }
    }

    fn snap_with_strips() -> Snapshot {
        let mut snap = Snapshot::empty();
        snap.state.strips = vec![strip("1", false), strip("2", false), strip("V1", true)];
        snap
    }

    #[test]
    fn channels_resolve_by_number_and_label() {
        let snap = snap_with_strips();
        assert_eq!(resolve_channel(&snap, &ChannelRef::Number(2)), Ok(1));
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("v1")), Ok(2));
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("3")), Ok(2));
        let err = resolve_channel(&snap, &ChannelRef::Number(10)).expect_err("out of range");
        assert_eq!(err.code, ErrorCode::UnknownChannel);
        let err = resolve_channel(&snap, &ChannelRef::from("guitar")).expect_err("unknown name");
        assert_eq!(err.code, ErrorCode::UnknownChannel);
    }

    #[test]
    fn channels_resolve_by_the_name_given_to_them_and_a_number_always_wins() {
        let mut snap = snap_with_strips();
        snap.state.strips[1].name = "Alice".into();
        snap.state.strips[1].given = true;
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("alice")), Ok(1));
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("  ALICE ")), Ok(1));
        snap.state.strips[0].name = "3".into();
        snap.state.strips[0].given = true;
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("3")), Ok(2), "a number is a position");
        snap.state.strips[0].name = "Alice".into();
        let err = resolve_channel(&snap, &ChannelRef::from("Alice")).expect_err("two channels");
        assert_eq!(err.code, ErrorCode::AmbiguousChannel);
        snap.state.strips[0].given = false;
        snap.state.strips[2].name = "V1".into();
        snap.state.strips[2].given = true;
        assert_eq!(resolve_channel(&snap, &ChannelRef::from("v1")), Ok(2), "the label comes first");
    }

    #[test]
    fn a_given_name_does_not_hide_the_same_name_played_by_another_channel() {
        let tree = openstentor_device::SimulatedConsole::sample().tree.expect("sample tree");
        let played = read::source_names(&tree);
        let alone = |n: &String| {
            !n.is_empty() && n.parse::<u32>().is_err() && played.iter().filter(|p| *p == n).count() == 1
        };
        let at = played.iter().position(alone).expect("a source name that only one channel plays");
        let name = played[at].clone();
        let other = (at + 1) % played.len();
        let mut snap = Snapshot::empty();
        snap.state.strips = (0..played.len()).map(|i| strip(&(i + 1).to_string(), false)).collect();
        snap.state.tree = Some(std::sync::Arc::new(tree));
        assert_eq!(resolve_channel(&snap, &ChannelRef::from(name.as_str())), Ok(at));
        snap.state.strips[other].name = name.clone();
        snap.state.strips[other].given = true;
        let err = resolve_channel(&snap, &ChannelRef::from(name.as_str())).expect_err("two channels");
        assert_eq!(err.code, ErrorCode::AmbiguousChannel);
        snap.state.strips[at].name = name.clone();
        snap.state.strips[at].given = true;
        snap.state.strips[other].given = false;
        assert_eq!(
            resolve_channel(&snap, &ChannelRef::from(name.as_str())),
            Ok(at),
            "one channel, both ways"
        );
    }

    #[test]
    fn writing_needs_a_connected_console() {
        let snap = snap_with_strips();
        let ctx = Context { access: Access::Local, shows_dir: Path::new("/nonexistent") };
        let cmd = Command::ChannelMute { channel: ChannelRef::Number(1), muted: true };
        let Err(err) = run(&cmd, &snap, &ctx) else { panic!("expected an error") };
        assert_eq!(err.code, ErrorCode::NotConnected);
    }

    #[test]
    fn raw_access_is_local_and_explicit() {
        let snap = Snapshot::empty();
        let get = |access, allow_unsafe| {
            let ctx = Context { access, shows_dir: Path::new("/nonexistent") };
            let cmd = Command::RawGet { path: vec![0], name: "x".into(), allow_unsafe };
            run(&cmd, &snap, &ctx).err().map(|e| e.code)
        };
        assert_eq!(get(Access::Network, true), Some(ErrorCode::NotAllowed));
        assert_eq!(get(Access::Local, false), Some(ErrorCode::NotAllowed));
        assert_eq!(get(Access::Local, true), Some(ErrorCode::NotConnected));
    }

    #[test]
    fn parameters_are_named_and_checked() {
        assert!(matches!(parse_param("channel.3.mute"), Ok(Param::ChannelMute("3"))));
        assert!(matches!(parse_param("pad.2.5.active"), Ok(Param::PadActive(2, 5))));
        assert_eq!(parse_param("channel.3").err().map(|e| e.code), Some(ErrorCode::UnknownParameter));
        assert_eq!(param_set("console.device", &json!("x")).err().map(|e| e.code), Some(ErrorCode::ReadOnly));
        assert_eq!(
            param_set("channel.2.mute", &json!("on")),
            Ok(Command::ChannelMute { channel: ChannelRef::Number(2), muted: true })
        );
        assert_eq!(param_set("pads.bank", &json!(2)), Ok(Command::BankSelect { bank: 2 }));
    }

    fn raw_source(tree: &Node, channel: usize, value: i64, allow_unsafe: bool) -> Result<Outcome, ApiError> {
        let mut snap = snap_with_strips();
        snap.state.tree = Some(std::sync::Arc::new(tree.clone()));
        let ctx = Context { access: Access::Local, shows_dir: Path::new("/nonexistent") };
        let (at, _) = tree.children_named("CHANNEL").nth(channel).expect("channel");
        let cmd = Command::RawSet {
            path: vec![at],
            name: "channelInputSource".into(),
            value: json!(value),
            allow_unsafe,
        };
        run(&cmd, &snap, &ctx)
    }

    #[test]
    fn a_raw_source_that_would_be_on_two_channels_or_heard_at_once_names_its_reason() {
        let tree = openstentor_device::SimulatedConsole::realistic().tree.expect("tree");
        let other = controls::strips(&tree).get(1).and_then(|s| s.source).expect("source");
        let Err(err) = raw_source(&tree, 0, other, false) else { panic!("expected a refusal") };
        assert_eq!(err.code, ErrorCode::NotAllowed);
        assert!(err.message.contains("would be on two channels"), "{}", err.message);
        assert!(err.message.contains("--unsafe"), "{}", err.message);
        assert!(
            matches!(raw_source(&tree, 0, other, true), Ok(Outcome::Edit { .. })),
            "the consent is given"
        );
        let Err(err) = raw_source(&tree, 0, -1, false) else { panic!("raw access needs its consent") };
        assert!(!err.message.contains("would be"), "{}", err.message);
        assert!(source_reason(&tree, &[0], "inputGain", &json!(1)).is_none());
        let (at, _) = tree.children_named("CHANNEL").next().expect("channel");
        assert!(source_reason(&tree, &[at], "channelInputSource", &json!(-1)).is_none(), "freeing is silent");
    }

    #[test]
    fn dangerous_raw_writes_are_refused_instead_of_answered_ok() {
        let mut snap = snap_with_strips();
        snap.state.tree = Some(std::sync::Arc::new(Node::new("Rodecaster")));
        let ctx = Context { access: Access::Local, shows_dir: Path::new("/nonexistent") };
        for name in ["powerOffRequest", "transferModeType", "outputMonFixed", "storageVolumeErase", "mixLink"]
        {
            let cmd = Command::RawSet {
                path: Vec::new(),
                name: name.into(),
                value: json!(true),
                allow_unsafe: true,
            };
            assert_eq!(run(&cmd, &snap, &ctx).err().map(|e| e.code), Some(ErrorCode::NotAllowed), "{name}");
        }
    }

    #[test]
    fn the_network_cannot_save_the_passwords_of_a_show() {
        let mut snap = snap_with_strips();
        snap.state.tree = Some(std::sync::Arc::new(Node::new("Rodecaster")));
        let save = |access, include_credentials| {
            let ctx = Context { access, shows_dir: Path::new("/nonexistent") };
            run(&Command::ShowSave { include_credentials, output: None }, &snap, &ctx).err().map(|e| e.code)
        };
        assert_eq!(save(Access::Network, true), Some(ErrorCode::NotAllowed));
        assert_eq!((save(Access::Network, false), save(Access::Local, true)), (None, None));
    }

    #[test]
    fn levels_are_refused_on_physical_faders() {
        let mut snap = snap_with_strips();
        snap.state.tree = Some(std::sync::Arc::new(Node::new("Rodecaster")));
        let ctx = Context { access: Access::Local, shows_dir: Path::new("/nonexistent") };
        let cmd = Command::ChannelLevel { channel: ChannelRef::Number(1), level: 0.5 };
        assert_eq!(run(&cmd, &snap, &ctx).err().map(|e| e.code), Some(ErrorCode::NotAllowed));
        let cmd = Command::ChannelLevel { channel: ChannelRef::Number(3), level: 1.5 };
        assert_eq!(run(&cmd, &snap, &ctx).err().map(|e| e.code), Some(ErrorCode::InvalidParams));
        let cmd = Command::ChannelLevel { channel: ChannelRef::Number(3), level: 0.5 };
        assert!(matches!(run(&cmd, &snap, &ctx), Ok(Outcome::Edit { .. })));
    }

    #[test]
    fn a_hold_edge_needs_a_pad_that_exists() {
        let mut snap = snap_with_strips();
        snap.state.tree = Some(std::sync::Arc::new(Node::new("Rodecaster")));
        let ctx = Context { access: Access::Network, shows_dir: Path::new("/nonexistent") };
        let cmd = Command::PadHold { bank: 1, pad: 1, down: true };
        assert_eq!(run(&cmd, &snap, &ctx).err().map(|e| e.code), Some(ErrorCode::UnknownPad));
        let cmd = Command::PadHold { bank: 9, pad: 1, down: true };
        assert_eq!(run(&cmd, &snap, &ctx).err().map(|e| e.code), Some(ErrorCode::InvalidParams));
    }

    fn console_snap(state: i32, loaded: Option<usize>, capabilities: Capabilities) -> Snapshot {
        let mut tree = openstentor_device::SimulatedConsole::realistic().tree.expect("tree");
        let file = loaded.and_then(|i| recordings::recordings(&tree)[i].path.clone()).unwrap_or_default();
        let (path, _) = tree.find("PLAYER").expect("player");
        let node = tree.at_mut(&path).expect("player node");
        node.set("playerState", Value::Int(state));
        node.set("playerFilePath", Value::String(file));
        let mut snap = Snapshot::empty();
        snap.state.tree = Some(std::sync::Arc::new(tree));
        snap.state.capabilities = capabilities;
        snap
    }

    fn local() -> Context<'static> {
        Context { access: Access::Local, shows_dir: Path::new("/nonexistent") }
    }

    fn code(result: Result<Outcome, ApiError>) -> Option<ErrorCode> {
        result.err().map(|e| e.code)
    }

    fn written(outcome: Result<Outcome, ApiError>, tree: &Node) -> Vec<(String, Value)> {
        let Ok(Outcome::Edit { edit, .. }) = outcome else { panic!("an edit was expected") };
        edit(tree)
            .into_iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, value, .. } => Some((name, value)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_player_commands_follow_the_state_of_the_player() {
        let off = Capabilities::none();
        let idle = console_snap(0, None, off);
        let tree = idle.state.tree.clone().expect("tree");
        let uid = recordings::recordings(&tree)[1].uid.expect("uid");
        let play = Command::RecordingPlay { uid };
        let names: Vec<String> =
            written(run(&play, &idle, &local()), &tree).into_iter().map(|w| w.0).collect();
        assert_eq!(names, ["playerFilePath", "playerState"]);
        assert_eq!(
            code(run(&Command::RecordingPlay { uid: 99 }, &idle, &local())),
            Some(ErrorCode::InvalidParams)
        );
        for command in [
            Command::RecordingPause { uid: None },
            Command::RecordingResume { uid: None },
            Command::RecordingStop { uid: None },
        ] {
            assert_eq!(code(run(&command, &idle, &local())), Some(ErrorCode::WrongState), "{command:?}");
        }

        let playing = console_snap(2, Some(1), off);
        let tree = playing.state.tree.clone().expect("tree");
        assert_eq!(code(run(&play, &playing, &local())), Some(ErrorCode::WrongState));
        let pause = written(run(&Command::RecordingPause { uid: Some(uid) }, &playing, &local()), &tree);
        assert_eq!(pause, vec![("playerState".to_string(), Value::Int(1))]);
        assert_eq!(
            code(run(&Command::RecordingResume { uid: None }, &playing, &local())),
            Some(ErrorCode::WrongState)
        );
        let other = recordings::recordings(&tree)[0].uid;
        assert_eq!(
            code(run(&Command::RecordingPause { uid: other }, &playing, &local())),
            Some(ErrorCode::WrongState),
            "another recording is loaded"
        );
        let stop = written(run(&Command::RecordingStop { uid: None }, &playing, &local()), &tree);
        assert_eq!(stop.len(), 2);

        let paused = console_snap(1, Some(1), off);
        let tree = paused.state.tree.clone().expect("tree");
        let resume = written(run(&Command::RecordingResume { uid: None }, &paused, &local()), &tree);
        assert_eq!(resume, vec![("playerState".to_string(), Value::Int(2))]);
        assert_eq!(
            code(run(&Command::RecordingPause { uid: None }, &paused, &local())),
            Some(ErrorCode::WrongState)
        );
        let again = written(run(&play, &paused, &local()), &tree);
        assert_eq!(
            again,
            vec![("playerState".to_string(), Value::Int(2))],
            "play on a paused recording resumes it"
        );
    }

    #[test]
    fn a_seek_needs_the_behaviour_under_test_and_a_loaded_recording() {
        let seek = |seconds: f64| Command::RecordingSeek { uid: None, seconds };
        let off = console_snap(2, Some(1), Capabilities::none());
        assert_eq!(code(run(&seek(5.0), &off, &local())), Some(ErrorCode::NotAllowed));
        let on = Capabilities::none().with(Capability::PlayerSeek);
        let playing = console_snap(2, Some(1), on);
        let tree = playing.state.tree.clone().expect("tree");
        let writes = written(run(&seek(5.0), &playing, &local()), &tree);
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].0, "playerJumpToSample");
        assert_eq!(openstentor_device::controls::trigger_request(&writes[0].1), Some(Value::Int(240_000)));
        assert_eq!(code(run(&seek(-1.0), &playing, &local())), Some(ErrorCode::InvalidParams));
        assert_eq!(code(run(&seek(f64::NAN), &playing, &local())), Some(ErrorCode::InvalidParams));
        let nothing = console_snap(0, None, on);
        assert_eq!(code(run(&seek(5.0), &nothing, &local())), Some(ErrorCode::WrongState));
    }

    #[test]
    fn deleting_needs_the_behaviour_under_test_the_local_socket_and_a_confirmation() {
        let off = console_snap(0, None, Capabilities::none());
        let tree = off.state.tree.clone().expect("tree");
        let uid = recordings::recordings(&tree)[0].uid.expect("uid");
        let delete = |uids: Vec<i64>, confirm: bool| Command::RecordingDelete { uids, confirm };
        assert_eq!(code(run(&delete(vec![uid], true), &off, &local())), Some(ErrorCode::NotAllowed));

        let on = console_snap(0, None, Capabilities::none().with(Capability::DeleteRecordings));
        assert!(
            matches!(run(&delete(vec![uid], true), &on, &local()), Ok(Outcome::Delete { uids }) if uids == [uid])
        );
        assert_eq!(code(run(&delete(vec![uid], false), &on, &local())), Some(ErrorCode::NotAllowed));
        let network = Context { access: Access::Network, shows_dir: Path::new("/nonexistent") };
        assert_eq!(code(run(&delete(vec![uid], true), &on, &network)), Some(ErrorCode::NotAllowed));
        assert_eq!(code(run(&delete(Vec::new(), true), &on, &local())), Some(ErrorCode::InvalidParams));
        assert_eq!(code(run(&delete(vec![99], true), &on, &local())), Some(ErrorCode::InvalidParams));
        assert_eq!(code(run(&delete(vec![uid, uid], true), &on, &local())), Some(ErrorCode::InvalidParams));
        assert!(delete(vec![uid], true).cannot_be_undone());
    }
}
