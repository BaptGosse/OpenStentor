//! What the model refuses to write, what needs the user's consent and what stays off until it
//! has been checked on a console.
//!
//! - [`check`] is the central guard: every write goes through it (see `Session::send_change` and
//!   `Session::set_property`). It refuses the properties of `docs/protocol/values.md` that format,
//!   wipe, restart or open the speakers unless a [`Permit`] for that kind of danger is held, and
//!   the ones only the console may write.
//! - [`Capability`] switches on behaviour that is off by default until a hardware check passed.
//! - [`Risk`] and [`Plan`] let a write that is allowed but audible or dangerous (phantom power,
//!   a big gain increase) be announced so that the interface can ask first.

use openstentor_i18n::tr;
use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;

use openstentor_protocol::{Change, Node, Value};

use crate::level::Anchored;
use crate::session::SessionError;

/// Behaviour that is off until it has been checked on a real console.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Capability {
    /// Setting the level of a physical channel from the software (unlink, write, relink).
    /// Writing `mixLevelWithAnchor` on physical channels cut the sound on a real console, so this
    /// stays off until the check `E01-HW-01` of the test book passed.
    PhysicalLevel,
    /// Writing a saved show back to the console. Its preview writes nothing and is always there.
    Restore,
    /// Replacing pads with those of a board file. Its preview is always there too.
    BoardImport,
    /// Deleting the sounds of the console that no pad of the current show plays.
    UnusedFiles,
    /// Asking for the whole state again on an open connection, after a lost message. The question
    /// itself passed the check `E09-30` of the test book on a RØDECaster Pro II; repairing a lost
    /// message with it stays off until `E09-80` and `E09-41` passed too.
    StateRequest,
    /// Choosing the reverb size and the robot voice of an effect pad. Their values were seen in
    /// captures of other software but never written by OpenStentor to a console.
    VoiceEffects,
    /// Choosing the 24 hour clock and showing the clock on the home screen. Both properties were
    /// seen written by other software, never by OpenStentor.
    ClockDisplay,
    /// Moving to another moment of the recording the console plays (`playerJumpToSample`). Play,
    /// pause, resume and stop passed their check on a RØDECaster Pro II; the jump did not yet.
    PlayerSeek,
    /// Deleting recordings from the card of the console (`requestDeleteUID`), after a question that
    /// names them. The request was never checked on a console.
    DeleteRecordings,
}

impl Capability {
    pub const ALL: [Capability; 9] = [
        Capability::PhysicalLevel,
        Capability::Restore,
        Capability::BoardImport,
        Capability::UnusedFiles,
        Capability::StateRequest,
        Capability::VoiceEffects,
        Capability::ClockDisplay,
        Capability::PlayerSeek,
        Capability::DeleteRecordings,
    ];

    /// Stable name, as typed in `OPENSTENTOR_CAPABILITIES`.
    pub fn name(self) -> &'static str {
        match self {
            Capability::PhysicalLevel => "physical-level",
            Capability::Restore => "restore",
            Capability::BoardImport => "board-import",
            Capability::UnusedFiles => "unused-files",
            Capability::StateRequest => "state-request",
            Capability::VoiceEffects => "voice-effects",
            Capability::ClockDisplay => "clock-display",
            Capability::PlayerSeek => "player-seek",
            Capability::DeleteRecordings => "delete-recordings",
        }
    }

    pub fn describe(self) -> String {
        match self {
            Capability::PhysicalLevel => tr!("Set the level of physical channels from the computer"),
            Capability::Restore => tr!("Restore a saved show on the console"),
            Capability::BoardImport => tr!("Import a board of pads from a file"),
            Capability::UnusedFiles => tr!("Delete the sounds no pad plays from the console"),
            Capability::StateRequest => tr!("Ask the console for its whole state again after a lost message"),
            Capability::VoiceEffects => tr!("Choose the reverb size and the robot voice of an effect pad"),
            Capability::ClockDisplay => {
                tr!("Choose the 24 hour clock and show the clock on the console's home screen")
            }
            Capability::PlayerSeek => tr!("Move to another moment of the recording the console plays"),
            Capability::DeleteRecordings => tr!("Delete recordings from the card of the console"),
        }
    }
}

/// The capabilities that are on. Everything is off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    physical_level: bool,
    restore: bool,
    board_import: bool,
    unused_files: bool,
    state_request: bool,
    voice_effects: bool,
    clock_display: bool,
    player_seek: bool,
    delete_recordings: bool,
}

impl Capabilities {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn with(mut self, capability: Capability) -> Self {
        self.set(capability, true);
        self
    }

    pub fn set(&mut self, capability: Capability, on: bool) {
        match capability {
            Capability::PhysicalLevel => self.physical_level = on,
            Capability::Restore => self.restore = on,
            Capability::BoardImport => self.board_import = on,
            Capability::UnusedFiles => self.unused_files = on,
            Capability::StateRequest => self.state_request = on,
            Capability::VoiceEffects => self.voice_effects = on,
            Capability::ClockDisplay => self.clock_display = on,
            Capability::PlayerSeek => self.player_seek = on,
            Capability::DeleteRecordings => self.delete_recordings = on,
        }
    }

    pub fn has(&self, capability: Capability) -> bool {
        match capability {
            Capability::PhysicalLevel => self.physical_level,
            Capability::Restore => self.restore,
            Capability::BoardImport => self.board_import,
            Capability::UnusedFiles => self.unused_files,
            Capability::StateRequest => self.state_request,
            Capability::VoiceEffects => self.voice_effects,
            Capability::ClockDisplay => self.clock_display,
            Capability::PlayerSeek => self.player_seek,
            Capability::DeleteRecordings => self.delete_recordings,
        }
    }

    /// Reads a comma separated list of capability names. Unknown names are ignored.
    pub fn parse(list: &str) -> Self {
        let mut caps = Self::none();
        for name in list.split(',').map(str::trim) {
            if let Some(c) = Capability::ALL.iter().find(|c| c.name() == name) {
                caps.set(*c, true);
            }
        }
        caps
    }

    /// The capabilities named in `OPENSTENTOR_CAPABILITIES`, a comma separated list.
    pub fn from_env() -> Self {
        std::env::var("OPENSTENTOR_CAPABILITIES").map(|list| Self::parse(&list)).unwrap_or_default()
    }

    /// Fails unless `capability` is on.
    pub fn require(&self, capability: Capability) -> Result<(), Refusal> {
        if self.has(capability) { Ok(()) } else { Err(Refusal::CapabilityOff(capability)) }
    }
}

/// Kinds of write that need a [`Permit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Danger {
    /// Wipes the console.
    FactoryReset,
    /// Replaces the current show with the factory show.
    FactoryShow,
    /// Formats a storage volume.
    Format,
    /// Made a console stop answering in a noticeable share of trials.
    ShowTransfer,
    /// Deletes a recording.
    DeleteRecording,
    /// Restarted a console three times out of three.
    Restart,
    /// Can open the speakers.
    LoudOutput,
    /// The internal storage holds the pad sounds.
    PadStorage,
    /// Sets one cell of the mix matrix to a level while it may still follow its fader.
    CellLevel,
    /// The console leaves the USB bus and comes back with another product id: the session ends.
    UsbReenumerate,
}

impl Danger {
    const COUNT: usize = 10;

    fn slot(self) -> usize {
        match self {
            Danger::FactoryReset => 0,
            Danger::FactoryShow => 1,
            Danger::Format => 2,
            Danger::ShowTransfer => 3,
            Danger::DeleteRecording => 4,
            Danger::Restart => 5,
            Danger::LoudOutput => 6,
            Danger::PadStorage => 7,
            Danger::CellLevel => 8,
            Danger::UsbReenumerate => 9,
        }
    }

    pub fn describe(self) -> String {
        match self {
            Danger::FactoryReset => tr!("wipes the console"),
            Danger::FactoryShow => tr!("replaces the current show with the factory show"),
            Danger::Format => tr!("formats a storage volume"),
            Danger::ShowTransfer => tr!("can make the console stop answering"),
            Danger::DeleteRecording => tr!("deletes a recording"),
            Danger::Restart => tr!("restarts the console"),
            Danger::LoudOutput => tr!("can open the speakers"),
            Danger::PadStorage => tr!("the internal storage holds the pad sounds"),
            Danger::CellLevel => tr!("sets a mix level that may still follow its fader"),
            Danger::UsbReenumerate => {
                tr!("makes the console leave the USB bus and come back, which ends the session")
            }
        }
    }
}

thread_local! {
    static PERMITS: [Cell<usize>; Danger::COUNT] = const { [const { Cell::new(0) }; Danger::COUNT] };
}

/// Consent for one kind of write, held while the write is made and dropped afterwards. Create it
/// only after the user confirmed. A permit counts on the thread that made it, which is the one
/// that must write, so it cannot be moved to another thread.
#[must_use = "the permit is released when it is dropped"]
#[derive(Debug)]
pub struct Permit(Danger, PhantomData<*const ()>);

impl Permit {
    pub fn grant(danger: Danger) -> Permit {
        PERMITS.with(|p| p[danger.slot()].set(p[danger.slot()].get() + 1));
        Permit(danger, PhantomData)
    }

    pub fn danger(&self) -> Danger {
        self.0
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        let slot = self.0.slot();
        PERMITS.with(|p| p[slot].set(p[slot].get().saturating_sub(1)));
    }
}

fn permitted(danger: Danger) -> bool {
    PERMITS.with(|p| p[danger.slot()].get() > 0)
}

/// Why a write was not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The property needs a [`Permit`].
    NeedsPermit { property: String, danger: Danger },
    /// Only the console writes this property.
    ConsoleOwned { property: String },
    /// The effect of this property is not known.
    UnknownEffect { property: String },
    /// A level was written to a cell that follows its fader.
    LinkedCell { property: String },
    /// The capability is off.
    CapabilityOff(Capability),
    /// The operation is for a physical channel and this strip is a virtual fader.
    NotPhysical,
    /// A message of the console was lost, so the place of the node is not sure.
    OutOfStep,
    /// The console was asked to take a cell off its fader and did not.
    StillLinked,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NeedsPermit { property, danger } => f.write_str(&tr!(
                "writing {property} {danger}: it needs the user's explicit consent",
                property = property,
                danger = danger.describe()
            )),
            Refusal::ConsoleOwned { property } => {
                f.write_str(&tr!("{property} is set by the console and is never written", property = property))
            }
            Refusal::UnknownEffect { property } => f.write_str(&tr!(
                "the effect of writing {property} is unknown, so it is not written",
                property = property
            )),
            Refusal::LinkedCell { property } => f.write_str(&tr!(
                "{property} was written on a mix cell that follows its fader: unlink it first, or write the fader position",
                property = property
            )),
            Refusal::CapabilityOff(c) => f.write_str(&tr!(
                "'{name}' is switched off until it has been checked on a console",
                name = c.name()
            )),
            Refusal::NotPhysical => {
                f.write_str(&tr!("this fader is virtual: move it by writing its position"))
            }
            Refusal::StillLinked => f.write_str(&tr!(
                "the console did not take the source off its fader, so its level was left as it is"
            )),
            Refusal::OutOfStep => f.write_str(&tr!(
                "a message of the console was lost, so the place of this pad is not sure. Unplug the console \
                 and plug it back, or start OpenStentor again"
            )),
        }
    }
}

impl std::error::Error for Refusal {}

impl From<Refusal> for SessionError {
    fn from(refusal: Refusal) -> Self {
        SessionError::Refused(refusal)
    }
}

/// Properties that need a [`Permit`], with the danger they carry.
pub const GUARDED: &[(&str, Danger)] = &[
    ("updateResetDeviceRequested", Danger::FactoryReset),
    ("updateResetAfterFWURequested", Danger::FactoryReset),
    ("updateResetAppRequested", Danger::FactoryReset),
    ("showControlNewFromDefault", Danger::FactoryShow),
    ("showControlNewFromDefaultMuted", Danger::FactoryShow),
    ("storageVolumeErase", Danger::Format),
    ("showControlImport", Danger::ShowTransfer),
    ("showControlExport", Danger::ShowTransfer),
    ("showControlExportImport", Danger::ShowTransfer),
    ("showControlDelete", Danger::ShowTransfer),
    ("requestDeleteUID", Danger::DeleteRecording),
    ("padRecordStateRequest", Danger::Restart),
    ("outputMonFixed", Danger::LoudOutput),
    ("outputMultiMode", Danger::UsbReenumerate),
];

/// Properties only the console writes.
pub const CONSOLE_OWNED: &[&str] = &["mixLink", "inputType"];

/// Properties whose effect is not known.
pub const UNKNOWN_EFFECT: &[&str] = &["mixRcSyncLevelRequest"];

/// Index of the internal pad storage among the `STORAGEVOLUME` nodes.
pub const INTERNAL_VOLUME: usize = 2;

fn is_internal_volume(tree: &Node, path: &[usize]) -> bool {
    let Some((&last, parent_path)) = path.split_last() else { return false };
    let (Some(parent), Some(node)) = (tree.at(parent_path), tree.at(path)) else { return false };
    node.name == "STORAGEVOLUME"
        && parent.children_named("STORAGEVOLUME").position(|(i, _)| i == last) == Some(INTERNAL_VOLUME)
}

fn level_write_allowed(tree: Option<&Node>, path: &[usize], value: &Value) -> bool {
    if permitted(Danger::CellLevel) {
        return true;
    }
    let Some(cell) = tree.and_then(|t| t.at(path)) else { return false };
    if cell.prop("mixLink").and_then(Value::as_bool) == Some(false) {
        return true;
    }
    let written = value.as_str().and_then(Anchored::parse);
    let current = Anchored::from_node(cell);
    matches!((written, current), (Some(w), Some(c)) if w.follows_fader() && (w.anchor - c.anchor).abs() < 1e-6)
}

/// The central guard. Returns the reason when `change` must not be sent.
///
/// `tree` is the mirror of the console, `None` before the first full sync (then nothing that
/// depends on the state is allowed).
pub fn check(tree: Option<&Node>, change: &Change) -> Result<(), Refusal> {
    let Change::PropertyChanged { path, name, value } = change else { return Ok(()) };
    let property = || name.clone();
    if CONSOLE_OWNED.contains(&name.as_str()) {
        return Err(Refusal::ConsoleOwned { property: property() });
    }
    if UNKNOWN_EFFECT.contains(&name.as_str()) {
        return Err(Refusal::UnknownEffect { property: property() });
    }
    if let Some((_, danger)) = GUARDED.iter().find(|(n, _)| *n == name) {
        return if permitted(*danger) {
            Ok(())
        } else {
            Err(Refusal::NeedsPermit { property: property(), danger: *danger })
        };
    }
    if name == "mixLevelWithAnchor" && !level_write_allowed(tree, path, value) {
        return Err(Refusal::LinkedCell { property: property() });
    }
    if let Some(tree) = tree
        && is_internal_volume(tree, path)
        && !permitted(Danger::PadStorage)
    {
        return Err(Refusal::NeedsPermit { property: property(), danger: Danger::PadStorage });
    }
    Ok(())
}

/// A write the interface should announce before making it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Risk {
    /// 48 V phantom power goes on: dangerous for some microphones and ribbon mics.
    PhantomPowerOn { input: i64 },
    /// The preamp gain rises by a lot: loud in the headphones and on air.
    GainIncrease { input: i64, from_db: i64, to_db: i64 },
    /// A headphone type that raises the output level.
    LouderHeadphones { output: usize },
    /// The monitor output goes to a fixed level (or back to its knob): the speakers can open.
    OpensSpeakers { fixed: bool },
    /// The console disconnects from the computer for a moment.
    UsbReconnect,
}

impl Risk {
    pub fn describe(&self) -> String {
        match self {
            Risk::PhantomPowerOn { input } => tr!(
                "Input {number}: 48 V phantom power goes on. It can damage ribbon microphones.",
                number = input + 1
            ),
            Risk::GainIncrease { input, from_db, to_db } => tr!(
                "Input {number}: the gain rises from {from_db} dB to {to_db} dB. It will be much louder.",
                number = input + 1,
                from_db = from_db,
                to_db = to_db
            ),
            Risk::LouderHeadphones { output } => tr!(
                "Headphones {number}: this type raises the output level. Turn the knob down first.",
                number = output + 1
            ),
            Risk::OpensSpeakers { fixed: true } => tr!(
                "Speakers: the level becomes fixed and the knob stops controlling it. The speakers can suddenly play loud."
            ),
            Risk::OpensSpeakers { fixed: false } => tr!(
                "Speakers: the knob controls the level again, wherever it stands now. The speakers can suddenly play loud."
            ),
            Risk::UsbReconnect => tr!(
                "The console disconnects from the computer for a moment. Anything using its USB audio stops, and the application reconnects when it is back."
            ),
        }
    }
}

/// Writes to send in order, and what to tell the user first.
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use]
pub struct Plan {
    pub changes: Vec<Change>,
    pub risks: Vec<Risk>,
}

impl Plan {
    pub fn is_safe(&self) -> bool {
        self.risks.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: Vec<usize>, name: &str, value: Value) -> Change {
        Change::PropertyChanged { path, name: name.into(), value }
    }

    fn tree(link: bool, level: &str) -> Node {
        let mut root = Node::new("Rodecaster");
        let mut cell = Node::new("MIX");
        cell.set("mixLink", Value::Bool(link));
        cell.set("mixLevelWithAnchor", Value::String(level.into()));
        root.children.push(cell);
        let mut sys = Node::new("SYSTEM");
        for _ in 0..3 {
            sys.children.push(Node::new("STORAGEVOLUME"));
        }
        root.children.push(sys);
        root
    }

    #[test]
    fn dangerous_properties_need_a_permit() {
        let erase = write(vec![1, 0], "storageVolumeErase", Value::Bool(true));
        assert!(matches!(check(None, &erase), Err(Refusal::NeedsPermit { danger: Danger::Format, .. })));
        {
            let _permit = Permit::grant(Danger::Format);
            assert_eq!(check(None, &erase), Ok(()));
        }
        assert!(check(None, &erase).is_err());
        for (name, _) in GUARDED {
            assert!(check(None, &write(vec![0], name, Value::Bool(true))).is_err(), "{name}");
        }
    }

    #[test]
    fn console_owned_and_unknown_properties_are_never_written() {
        for name in CONSOLE_OWNED {
            let result = check(None, &write(vec![0], name, Value::Int(0)));
            assert!(matches!(result, Err(Refusal::ConsoleOwned { .. })), "{name}");
        }
        let unknown = write(vec![0], "mixRcSyncLevelRequest", Value::Double(0.0));
        assert!(matches!(check(None, &unknown), Err(Refusal::UnknownEffect { .. })));
    }

    #[test]
    fn levels_are_written_only_on_unlinked_cells_or_back_to_the_fader() {
        let linked = tree(true, "0.5|0.5");
        let unlinked = tree(false, "0.5|0.5");
        let level = |text: &str| write(vec![0], "mixLevelWithAnchor", Value::String(text.into()));
        assert!(matches!(check(Some(&linked), &level("0.3|0.5")), Err(Refusal::LinkedCell { .. })));
        assert_eq!(check(Some(&linked), &level("0.5|0.5")), Ok(()));
        assert!(check(Some(&linked), &level("0.4|0.4")).is_err(), "outdated anchor");
        assert_eq!(check(Some(&unlinked), &level("0.3|0.5")), Ok(()));
        assert!(check(None, &level("0.3|0.5")).is_err());
        let _permit = Permit::grant(Danger::CellLevel);
        assert_eq!(check(Some(&linked), &level("0.3|0.5")), Ok(()));
    }

    #[test]
    fn the_internal_storage_is_protected() {
        let tree = tree(true, "0|0");
        let on_card = write(vec![1, 0], "storageVolumeEject", Value::Bool(true));
        let on_pads = write(vec![1, 2], "storageVolumeEject", Value::Bool(true));
        assert_eq!(check(Some(&tree), &on_card), Ok(()));
        assert!(matches!(
            check(Some(&tree), &on_pads),
            Err(Refusal::NeedsPermit { danger: Danger::PadStorage, .. })
        ));
        let other = Change::PropertyRemoved { path: vec![1, 2], name: "x".into() };
        assert_eq!(check(Some(&tree), &other), Ok(()));
    }

    #[test]
    fn ordinary_writes_pass() {
        let gain = write(vec![0], "inputMicrophoneGain", Value::Int(40));
        assert_eq!(check(None, &gain), Ok(()));
    }

    #[test]
    fn capabilities_are_off_by_default() {
        let caps = Capabilities::default();
        for capability in Capability::ALL {
            assert!(!caps.has(capability), "{}", capability.name());
            let on = Capabilities::parse(capability.name());
            assert_eq!(on, Capabilities::none().with(capability));
            assert_eq!(Capability::ALL.into_iter().filter(|c| on.has(*c)).count(), 1);
        }
        assert_eq!(
            caps.require(Capability::PhysicalLevel),
            Err(Refusal::CapabilityOff(Capability::PhysicalLevel))
        );
        assert!(Capabilities::parse("physical-level").has(Capability::PhysicalLevel));
        assert!(!Capabilities::parse("nothing, else").has(Capability::PhysicalLevel));
        assert!(
            Capabilities::none().with(Capability::PhysicalLevel).require(Capability::PhysicalLevel).is_ok()
        );
    }

    #[test]
    fn refusals_become_session_errors_and_never_a_lost_connection() {
        let error: SessionError = Refusal::CapabilityOff(Capability::PhysicalLevel).into();
        assert!(error.to_string().contains("physical-level"));
        assert!(matches!(error, SessionError::Refused(_)) && !error.is_loss());
    }
}
