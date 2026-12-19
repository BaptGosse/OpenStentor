//! What a MIDI trigger pad does on this computer: the message the pad sends, the pads that send the
//! same one, a free number for it, and the binding of the settings that answers it. The binding is
//! the one of Settings, MIDI bindings: the pad only finds it by its message, and creates or changes
//! it. A binding that can answer more than the pad is shown on it and left as it is.

use openstentor_device::discovery::ConsoleKey;
use openstentor_i18n::{tr, tr_noop};

use crate::api::midi::{Action, Binding, Kind, Message, Trigger};
use crate::api::obs::Toggle;
use crate::api::sounds::{Play, SoundMode};
use crate::chord::Chord;
use crate::pages::midi_bindings::{ActionKind, Draft, classify, join_args, trigger_summary};

/// What a pad does on this computer, in the order of the list of the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Nothing,
    Sound,
    Keys,
    Command,
    Openstentor,
    Obs,
    Composition,
}

impl What {
    pub const ALL: [What; 7] = [
        What::Nothing,
        What::Sound,
        What::Keys,
        What::Command,
        What::Openstentor,
        What::Obs,
        What::Composition,
    ];

    pub fn label(self) -> &'static str {
        match self {
            What::Nothing => tr_noop!("Nothing"),
            What::Sound => tr_noop!("Play a sound"),
            What::Keys => tr_noop!("Press a keyboard shortcut"),
            What::Command => tr_noop!("Run a command"),
            What::Openstentor => tr_noop!("Do an action of OpenStentor"),
            What::Obs => tr_noop!("Control OBS"),
            What::Composition => tr_noop!("Run a composition"),
        }
    }

    pub fn index(self) -> i32 {
        Self::ALL.iter().position(|w| *w == self).map_or(0, |i| i as i32)
    }

    pub fn from_index(index: i32) -> What {
        usize::try_from(index).ok().and_then(|i| Self::ALL.get(i)).copied().unwrap_or(What::Nothing)
    }

    /// What a binding's action is, among these choices.
    pub fn of(action: &Action) -> What {
        match action {
            Action::Sound(_) => What::Sound,
            Action::Keys { .. } => What::Keys,
            Action::Shell { .. } => What::Command,
            Action::Api { .. } | Action::StopSounds => What::Openstentor,
            Action::ObsScene { .. }
            | Action::ObsRecording
            | Action::ObsStreaming
            | Action::ObsSwitch { .. }
            | Action::ObsTake
            | Action::ObsSource { .. }
            | Action::ObsMute { .. }
            | Action::ObsReplay
            | Action::ObsScreenshot
            | Action::ObsVirtualCam => What::Obs,
            Action::Composition { .. } => What::Composition,
        }
    }
}

/// When a pad sends its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sends {
    Press,
    Release,
    Both,
}

impl Sends {
    pub fn from_raw(raw: i32) -> Sends {
        match raw {
            0 => Sends::Press,
            1 => Sends::Release,
            _ => Sends::Both,
        }
    }
}

/// What the record key of the console sends, by its user guide: controller 17 on channel 1, with the
/// value 1 then 0.
const RECORD_KEY: u8 = 17;

fn seven_bits(value: i32) -> u8 {
    value.clamp(0, 127) as u8
}

/// The MIDI message settings of one trigger pad, as the console keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadTrigger {
    /// Index of the pad on the console, all banks counted.
    pub index: i32,
    /// The console of the pad, once it is known.
    pub console: Option<ConsoleKey>,
    /// This computer never met another console: a binding made for any console is for this one.
    pub alone: bool,
    /// False: the console sends its usual message, whatever the other fields hold.
    pub custom: bool,
    /// A note instead of a controller.
    pub note: bool,
    pub control: i32,
    pub channel: i32,
    pub on: i32,
    pub off: i32,
    pub send: Sends,
}

impl PadTrigger {
    /// Whether the pad sends a note. The usual message is a controller.
    pub fn sends_note(&self) -> bool {
        self.custom && self.note
    }

    pub fn channel_sent(&self) -> u8 {
        if self.custom { self.channel.clamp(1, 16) as u8 } else { 1 }
    }

    /// The controller or note number: the usual one is the index of the pad.
    pub fn number_sent(&self) -> u8 {
        seven_bits(if self.custom { self.control } else { self.index })
    }

    fn on_sent(&self) -> u8 {
        if self.custom { seven_bits(self.on) } else { 127 }
    }

    fn off_sent(&self) -> u8 {
        if self.custom { seven_bits(self.off) } else { 0 }
    }

    /// The message when the pad is pressed.
    pub fn pressed(&self) -> Message {
        let kind = if self.sends_note() { Kind::NoteOn } else { Kind::ControlChange };
        Message { kind, channel: self.channel_sent(), number: self.number_sent(), value: self.on_sent() }
    }

    /// The message when the pad is released; a note ends with a note off.
    pub fn released(&self) -> Message {
        if self.sends_note() {
            Message {
                kind: Kind::NoteOff,
                channel: self.channel_sent(),
                number: self.number_sent(),
                value: 0,
            }
        } else {
            Message { value: self.off_sent(), ..self.pressed() }
        }
    }

    /// The message a binding waits for: the press, or the release for a pad that only sends that.
    pub fn answered(&self) -> Message {
        if self.send == Sends::Release { self.released() } else { self.pressed() }
    }

    /// Every message the pad sends, the press first.
    pub fn messages(&self) -> Vec<Message> {
        match self.send {
            Sends::Press => vec![self.pressed()],
            Sends::Release => vec![self.released()],
            Sends::Both => vec![self.pressed(), self.released()],
        }
    }

    /// Whether pressing or releasing the pad runs `binding`.
    pub fn runs(&self, binding: &Binding) -> bool {
        self.is_heard_by(binding) && self.messages().iter().any(|m| binding.trigger.matches(m))
    }

    fn is_heard_by(&self, binding: &Binding) -> bool {
        binding.listens_to(self.console.map(|k| k.to_hex()).as_deref())
    }

    /// Whether the record key of the console sends what a binding made for this pad waits for.
    pub fn same_as_record(&self) -> bool {
        let trigger = self.trigger();
        [1, 0].into_iter().any(|value| {
            trigger.matches(&Message { kind: Kind::ControlChange, channel: 1, number: RECORD_KEY, value })
        })
    }

    /// The trigger of a binding made for this pad.
    pub fn trigger(&self) -> Trigger {
        let message = self.answered();
        let value = match message.kind {
            Kind::NoteOn if self.off_sent() == 0 => None,
            Kind::NoteOff => None,
            _ => Some(message.value),
        };
        Trigger { kind: message.kind, number: message.number, channel: Some(message.channel), value }
    }

    /// Whether the two pads send the same note or controller on the same channel.
    pub fn same_message(&self, other: &PadTrigger) -> bool {
        self.sends_note() == other.sends_note()
            && self.channel_sent() == other.channel_sent()
            && self.number_sent() == other.number_sent()
    }

    /// "Controller 3 on channel 1", for the editor.
    pub fn summary(&self) -> String {
        let message = self.pressed();
        trigger_summary(&Trigger {
            kind: message.kind,
            number: message.number,
            channel: Some(message.channel),
            value: None,
        })
    }
}

/// The other pads that send the same message as `pad`.
pub fn sharing(all: &[PadTrigger], pad: &PadTrigger) -> Vec<i32> {
    all.iter().filter(|o| o.index != pad.index && o.same_message(pad)).map(|o| o.index).collect()
}

/// The lowest number that no other pad, nor the record key, sends with the note or controller and
/// the channel `pad` has once its message is its own.
pub fn free_number(all: &[PadTrigger], pad: &PadTrigger) -> Option<u8> {
    let (note, channel) = (pad.note, pad.channel.clamp(1, 16) as u8);
    (0..=127u8).filter(|n| note || channel != 1 || *n != RECORD_KEY).find(|n| {
        !all.iter().any(|o| {
            o.index != pad.index
                && o.sends_note() == note
                && o.channel_sent() == channel
                && o.number_sent() == *n
        })
    })
}

/// The bindings of the settings that a press or a release of `pad` runs, first to last.
pub fn bindings_for(bindings: &[Binding], pad: &PadTrigger) -> Vec<usize> {
    bindings.iter().enumerate().filter(|(_, b)| pad.runs(b)).map(|(i, _)| i).collect()
}

/// Whether `binding` can answer something else than `pad`: any channel, any value of a controller,
/// any of several consoles.
pub fn is_wide(binding: &Binding, pad: &PadTrigger) -> bool {
    answers_several(&binding.trigger) || (binding.source.is_none() && !pad.alone)
}

fn answers_several(trigger: &Trigger) -> bool {
    trigger.channel.is_none() || (trigger.kind == Kind::ControlChange && trigger.value.is_none())
}

/// The binding of `pad` itself, which its editor shows and changes: the first that answers the
/// message of the pad and nothing else.
pub fn own_binding(bindings: &[Binding], pad: &PadTrigger) -> Option<usize> {
    let message = pad.answered();
    bindings.iter().position(|b| pad.is_heard_by(b) && b.trigger.matches(&message) && !is_wide(b, pad))
}

/// What became of the binding of a pad whose message changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Followed {
    /// There was none, or it answers the new message too.
    Same,
    Moved,
    /// It stays on the message the pad sent before.
    Left,
}

/// Puts the binding of a pad that was like `before` on the message it sends `now`. It stays where
/// it is when another pad sends one of the two messages, or when the new one has a binding.
pub fn follow(
    bindings: &mut [Binding],
    all: &[PadTrigger],
    before: &PadTrigger,
    now: &PadTrigger,
) -> Followed {
    let Some(i) = own_binding(bindings, before) else { return Followed::Same };
    if bindings[i].trigger.matches(&now.answered()) {
        return Followed::Same;
    }
    let trigger = now.trigger();
    let shared = all
        .iter()
        .filter(|o| o.index != now.index)
        .any(|o| o.runs(&bindings[i]) || o.messages().iter().any(|message| trigger.matches(message)));
    if shared || own_binding(bindings, now).is_some() {
        return Followed::Left;
    }
    bindings[i].trigger = trigger;
    Followed::Moved
}

/// What the editor holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Fields {
    pub what: What,
    pub file: String,
    /// The name of the output; the usual one when absent.
    pub output: Option<String>,
    pub volume: i32,
    pub mode: SoundMode,
    pub keys: String,
    pub program: String,
    pub args: String,
    /// The action of OpenStentor; `None` for one the editor cannot show, or not chosen yet.
    pub action: Option<ActionKind>,
    pub params: [i32; 2],
    /// What is asked of OBS: one of [`OBS_CHOICES`].
    pub obs: ActionKind,
    pub scene: String,
    /// The source of a scene, or the audio source to mute.
    pub source: String,
    pub toggle: Toggle,
    /// The composition to run, by its number; 0 when none is chosen.
    pub composition: u32,
}

/// What OBS can be asked, in the order of the list of the editor; the first three keep their place.
pub const OBS_CHOICES: [ActionKind; 10] = [
    ActionKind::ObsScene,
    ActionKind::ObsRecording,
    ActionKind::ObsStreaming,
    ActionKind::ObsSwitch,
    ActionKind::ObsTake,
    ActionKind::ObsSource,
    ActionKind::ObsMute,
    ActionKind::ObsReplay,
    ActionKind::ObsScreenshot,
    ActionKind::ObsVirtualCam,
];

impl Default for Fields {
    fn default() -> Self {
        Fields {
            what: What::Nothing,
            file: String::new(),
            output: None,
            volume: 100,
            mode: SoundMode::Toggle,
            keys: String::new(),
            program: String::new(),
            args: String::new(),
            action: Some(ActionKind::Mute),
            params: [1, 1],
            obs: ActionKind::ObsScene,
            scene: String::new(),
            source: String::new(),
            toggle: Toggle::Flip,
            composition: 0,
        }
    }
}

impl Fields {
    /// What a binding's action looks like in the editor.
    pub fn of(action: &Action) -> Fields {
        let mut fields = Fields { what: What::of(action), ..Fields::default() };
        match action {
            Action::Sound(play) => {
                fields.file = play.file.to_string_lossy().into_owned();
                fields.output = play.output.clone();
                fields.volume = i32::from(play.volume);
                fields.mode = play.mode;
            }
            Action::Keys { keys } => fields.keys = keys.clone(),
            Action::Shell { program, args } => {
                fields.program = program.clone();
                fields.args = join_args(args);
            }
            Action::ObsScene { scene } => {
                fields.obs = ActionKind::ObsScene;
                fields.scene = scene.clone();
            }
            Action::ObsRecording => fields.obs = ActionKind::ObsRecording,
            Action::ObsStreaming => fields.obs = ActionKind::ObsStreaming,
            Action::ObsSwitch { scene } => {
                fields.obs = ActionKind::ObsSwitch;
                fields.scene = scene.clone();
            }
            Action::ObsTake => fields.obs = ActionKind::ObsTake,
            Action::ObsSource { scene, source, show } => {
                fields.obs = ActionKind::ObsSource;
                fields.scene = scene.clone();
                fields.source = source.clone();
                fields.toggle = *show;
            }
            Action::ObsMute { input, mute } => {
                fields.obs = ActionKind::ObsMute;
                fields.source = input.clone();
                fields.toggle = *mute;
            }
            Action::ObsReplay => fields.obs = ActionKind::ObsReplay,
            Action::ObsScreenshot => fields.obs = ActionKind::ObsScreenshot,
            Action::ObsVirtualCam => fields.obs = ActionKind::ObsVirtualCam,
            Action::Composition { id } => fields.composition = *id,
            Action::Api { .. } | Action::StopSounds => {
                let (kind, params) = classify(action);
                fields.action = (kind != ActionKind::Custom).then_some(kind);
                fields.params = [params[0].max(1), params[1].max(1)];
            }
        }
        fields
    }
}

/// What the editor asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Built {
    /// The pad has no binding of its own.
    Remove,
    Set(Action),
    /// Something is missing, which this says: the binding stays as it is until it is given.
    Incomplete(String),
}

/// The action the editor describes. `original` is the action of the binding that exists, which an
/// action the editor cannot show is kept from.
pub fn build(fields: &Fields, original: Option<&Action>) -> Result<Built, String> {
    match fields.what {
        What::Nothing => Ok(Built::Remove),
        What::Sound => {
            if fields.file.trim().is_empty() {
                return Ok(Built::Incomplete(tr!("Choose the sound to play.")));
            }
            Ok(Built::Set(Action::Sound(Play {
                file: fields.file.trim().into(),
                output: fields.output.clone(),
                volume: fields.volume.clamp(0, 100) as u8,
                mode: fields.mode,
            })))
        }
        What::Keys => {
            if fields.keys.trim().is_empty() {
                return Ok(Built::Incomplete(tr!("Press the keys to use.")));
            }
            let chord = Chord::parse(&fields.keys)
                .map_err(|_| tr!("{keys} is not a keyboard shortcut", keys = fields.keys.trim()))?;
            Ok(Built::Set(Action::Keys { keys: chord.text() }))
        }
        What::Command => {
            if fields.program.trim().is_empty() {
                return Ok(Built::Incomplete(tr!("Enter the program to run")));
            }
            let draft = Draft {
                action: ActionKind::Program,
                program: fields.program.clone(),
                args: fields.args.clone(),
                ..Draft::default()
            };
            Ok(Built::Set(draft.build(None)?.action))
        }
        What::Obs => {
            let (scene, source) = (fields.scene.trim().to_string(), fields.source.trim().to_string());
            let no_scene = || Built::Incomplete(tr!("Enter the name of the OBS scene"));
            let no_source = || Built::Incomplete(tr!("Enter the name of the OBS source"));
            Ok(match fields.obs {
                ActionKind::ObsRecording => Built::Set(Action::ObsRecording),
                ActionKind::ObsStreaming => Built::Set(Action::ObsStreaming),
                ActionKind::ObsTake => Built::Set(Action::ObsTake),
                ActionKind::ObsReplay => Built::Set(Action::ObsReplay),
                ActionKind::ObsScreenshot => Built::Set(Action::ObsScreenshot),
                ActionKind::ObsVirtualCam => Built::Set(Action::ObsVirtualCam),
                ActionKind::ObsSwitch if scene.is_empty() => no_scene(),
                ActionKind::ObsSwitch => Built::Set(Action::ObsSwitch { scene }),
                ActionKind::ObsSource if scene.is_empty() => no_scene(),
                ActionKind::ObsSource if source.is_empty() => no_source(),
                ActionKind::ObsSource => Built::Set(Action::ObsSource { scene, source, show: fields.toggle }),
                ActionKind::ObsMute if source.is_empty() => no_source(),
                ActionKind::ObsMute => Built::Set(Action::ObsMute { input: source, mute: fields.toggle }),
                _ if scene.is_empty() => no_scene(),
                _ => Built::Set(Action::ObsScene { scene }),
            })
        }
        What::Composition => Ok(if fields.composition == 0 {
            Built::Incomplete(tr!("Choose the composition to run."))
        } else {
            Built::Set(Action::Composition { id: fields.composition })
        }),
        What::Openstentor => match fields.action {
            Some(kind) => {
                let draft = Draft { action: kind, params: fields.params, ..Draft::default() };
                Ok(Built::Set(draft.build(None)?.action))
            }
            None => Ok(original.filter(|a| What::of(a) == What::Openstentor).map_or_else(
                || Built::Incomplete(tr!("Choose the action to run.")),
                |a| Built::Set(a.clone()),
            )),
        },
    }
}

/// What applying the editor did to the bindings.
#[derive(Debug, PartialEq)]
pub enum Applied {
    Unchanged,
    Changed,
    /// The binding that was at this place in the list is gone; it can be given back.
    Removed(usize, Box<Binding>),
}

/// Creates the binding of `pad`, changes it or removes it; those that answer more than the pad are
/// left alone.
pub fn apply(bindings: &mut Vec<Binding>, pad: &PadTrigger, built: Built) -> Applied {
    let found = own_binding(bindings, pad);
    match (built, found) {
        (Built::Incomplete(_), _) | (Built::Remove, None) => Applied::Unchanged,
        (Built::Remove, Some(i)) => Applied::Removed(i, Box::new(bindings.remove(i))),
        (Built::Set(action), Some(i)) => {
            if bindings[i].action == action {
                Applied::Unchanged
            } else {
                bindings[i].action = action;
                Applied::Changed
            }
        }
        (Built::Set(action), None) => {
            bindings.push(Binding {
                name: String::new(),
                console: None,
                source: pad.console.map(|k| k.to_hex()),
                trigger: pad.trigger(),
                action,
            });
            Applied::Changed
        }
    }
}

/// What a tile of the soundboard may do to the binding of its pad.
#[derive(Debug, PartialEq)]
pub enum TilePlan {
    /// Nothing to do.
    Nothing,
    /// Create, change or remove the binding: it is the tile's own, or there is none.
    Apply(Built),
    /// Put the sound over another action of the person, which is given here to be named and given
    /// back.
    Replace(Built, Binding),
    /// The binding is gone or does something else than what the tile put there: it is left alone
    /// and the tile lets go of the pad.
    Lost(Option<Binding>),
}

/// How a tile deals with the binding `found` of its pad. `play` is the sound it plays now, `None`
/// to let go of the pad. `was` is the sound it put there before: a tile that follows its own
/// binding only touches it while it is exactly that; a tile that takes a pad (`was` is `None`)
/// puts its sound over whatever is there.
pub fn plan_tile(found: Option<&Binding>, play: Option<&Play>, was: Option<&Play>) -> TilePlan {
    let built = || play.map_or(Built::Remove, |p| Built::Set(Action::Sound(p.clone())));
    match (was, found) {
        (Some(_), None) => TilePlan::Lost(None),
        (Some(was), Some(b)) if b.action == Action::Sound(was.clone()) => TilePlan::Apply(built()),
        (Some(_), Some(b)) => TilePlan::Lost(Some(b.clone())),
        (None, _) if play.is_none() => TilePlan::Nothing,
        (None, None) => TilePlan::Apply(built()),
        (None, Some(b)) if play.is_some_and(|p| b.action == Action::Sound(p.clone())) => {
            TilePlan::Apply(built())
        }
        (None, Some(b)) => TilePlan::Replace(built(), b.clone()),
    }
}

/// The binding that a tile made for the pad `index` of `console`, while the message of that pad is not
/// known because its console is not the one shown: the one that plays exactly `was`. Among several, the
/// one for the usual message of the pad; `None` when nothing tells them apart.
fn away_binding(bindings: &[Binding], index: i32, console: Option<&str>, was: &Play) -> Option<usize> {
    let ours = Action::Sound(was.clone());
    let found: Vec<usize> = bindings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.action == ours && b.listens_to(console) && !answers_several(&b.trigger))
        .map(|(i, _)| i)
        .collect();
    if let [one] = found.as_slice() {
        return Some(*one);
    }
    let mut usual = found.into_iter().filter(|i| {
        let trigger = &bindings[*i].trigger;
        trigger.kind == Kind::ControlChange
            && trigger.channel == Some(1)
            && trigger.number == seven_bits(index)
    });
    usual.next().filter(|_| usual.next().is_none())
}

/// Makes the pad `index` of `console`, which is not the console shown, play `play` in place of `was`, or
/// nothing without `play`. `None` when its binding is not found.
pub fn apply_away(
    bindings: &mut Vec<Binding>,
    index: i32,
    console: Option<&str>,
    play: Option<Play>,
    was: &Play,
) -> Option<Applied> {
    let at = away_binding(bindings, index, console, was)?;
    Some(match play {
        None => Applied::Removed(at, Box::new(bindings.remove(at))),
        Some(play) if play == *was => Applied::Unchanged,
        Some(play) => {
            bindings[at].action = Action::Sound(play);
            Applied::Changed
        }
    })
}

/// An output a sound can play on: the label of the list, and the name the sound system knows it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub label: String,
    /// `None` for the usual output of the system.
    pub node: Option<String>,
}

/// The place of `wanted` in `outputs`; an output that is not there is added at the end, under its
/// own name, so that a choice is never lost because a device is unplugged.
pub fn with_output(outputs: &mut Vec<Output>, wanted: &Option<String>) -> usize {
    if let Some(i) = outputs.iter().position(|o| &o.node == wanted) {
        return i;
    }
    let label = tr!("{name} (not connected)", name = wanted.as_deref().unwrap_or_default());
    outputs.push(Output { label, node: wanted.clone() });
    outputs.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::Command;

    fn pad(index: i32) -> PadTrigger {
        PadTrigger {
            index,
            console: ConsoleKey::from_hex("ff"),
            alone: true,
            custom: false,
            note: false,
            control: 0,
            channel: 1,
            on: 127,
            off: 0,
            send: Sends::Both,
        }
    }

    fn own(index: i32, note: bool, control: i32, channel: i32) -> PadTrigger {
        PadTrigger { custom: true, note, control, channel, ..pad(index) }
    }

    fn sound(file: &str) -> Action {
        Action::Sound(Play { file: file.into(), output: None, volume: 100, mode: SoundMode::Toggle })
    }

    fn binding(trigger: Trigger, action: Action) -> Binding {
        Binding { name: String::new(), console: None, source: None, trigger, action }
    }

    #[test]
    fn the_usual_message_is_a_controller_numbered_like_the_pad() {
        let p = pad(9);
        assert_eq!(p.pressed(), Message { kind: Kind::ControlChange, channel: 1, number: 9, value: 127 });
        assert_eq!(p.released().value, 0);
        assert_eq!(p.summary(), "Controller 9 on channel 1");
        let own = own(9, true, 36, 10);
        assert_eq!(own.pressed(), Message { kind: Kind::NoteOn, channel: 10, number: 36, value: 127 });
        assert_eq!(own.released(), Message { kind: Kind::NoteOff, channel: 10, number: 36, value: 0 });
        assert_eq!(own.summary(), "Note on 36 on channel 10");
    }

    #[test]
    fn a_binding_made_for_a_pad_answers_what_the_pad_sends() {
        for p in [pad(3), own(1, true, 40, 2), own(1, false, 7, 16), own(1, true, 40, 2)] {
            for send in [Sends::Press, Sends::Release, Sends::Both] {
                let p = PadTrigger { send, ..p };
                assert!(p.trigger().matches(&p.answered()), "{p:?}");
            }
        }
        let note = PadTrigger { send: Sends::Release, ..own(1, true, 40, 2) };
        assert_eq!(note.trigger().kind, Kind::NoteOff);
        let both = own(1, true, 40, 2);
        assert!(!both.trigger().matches(&both.released()), "a note on never answers the release");
    }

    #[test]
    fn two_pads_with_the_same_message_are_found() {
        let all = [pad(0), pad(1), own(2, false, 1, 1), own(3, true, 1, 1)];
        assert_eq!(sharing(&all, &all[1]), vec![2]);
        assert_eq!(sharing(&all, &all[2]), vec![1]);
        assert!(sharing(&all, &all[3]).is_empty(), "a note is not a controller of the same number");
        assert!(sharing(&all, &all[0]).is_empty());
    }

    #[test]
    fn the_free_number_is_not_sent_by_another_pad() {
        let all = [pad(0), pad(1), pad(2), own(3, false, 1, 1)];
        assert_eq!(free_number(&all, &all[3]), Some(3));
        let busy: Vec<PadTrigger> = (0..128).map(|n| own(n + 1, false, n, 1)).collect();
        assert_eq!(free_number(&busy, &own(0, false, 5, 1)), None);
        assert_eq!(free_number(&busy, &own(0, true, 5, 1)), Some(0), "notes have their own numbers");
        assert_eq!(free_number(&busy, &own(0, false, 5, 2)), Some(0), "so does each channel");
        let most: Vec<PadTrigger> = (0..17).map(|n| own(n + 1, false, n, 1)).collect();
        assert_eq!(free_number(&most, &own(0, false, 5, 1)), Some(18), "17 is the one of the record key");
        assert_eq!(free_number(&most, &own(0, false, 5, 2)), Some(0));
    }

    #[test]
    fn a_pad_that_sends_what_the_record_key_sends_is_known() {
        let usual = pad(17);
        assert!(!usual.same_as_record(), "its press is 127, the record key sends 1");
        assert!(PadTrigger { send: Sends::Release, ..usual }.same_as_record());
        assert!(PadTrigger { on: 1, ..own(3, false, 17, 1) }.same_as_record());
        assert!(!PadTrigger { on: 1, ..own(3, false, 17, 2) }.same_as_record());
        assert!(!PadTrigger { send: Sends::Release, ..own(3, true, 17, 1) }.same_as_record());
    }

    #[test]
    fn a_pad_finds_the_binding_of_the_settings() {
        let p = own(1, false, 20, 3);
        let mine = binding(p.trigger(), sound("/a.wav"));
        let any = Trigger { kind: Kind::ControlChange, number: 20, channel: None, value: None };
        let wide = binding(any, Action::StopSounds);
        let other = binding(Trigger { number: 21, ..p.trigger() }, sound("/a.wav"));
        let list = [other, wide, mine];
        assert_eq!(bindings_for(&list, &p), vec![1, 2]);
        assert_eq!(own_binding(&list, &p), Some(2), "the one for any channel is not the pad's own");
    }

    #[test]
    fn a_binding_that_answers_more_than_the_pad_is_shown_and_left_alone() {
        let p = own(1, false, 20, 3);
        for trigger in [
            Trigger { channel: None, ..p.trigger() },
            Trigger { value: None, ..p.trigger() },
            Trigger { channel: None, value: None, ..p.trigger() },
        ] {
            let mut list = vec![binding(trigger, Action::StopSounds)];
            assert_eq!(bindings_for(&list, &p), vec![0]);
            assert!(is_wide(&list[0], &p) && own_binding(&list, &p).is_none());
            assert_eq!(apply(&mut list, &p, Built::Remove), Applied::Unchanged);
            assert_eq!(apply(&mut list, &p, Built::Set(sound("/a.wav"))), Applied::Changed);
            assert_eq!((list.len(), &list[0].action), (2, &Action::StopSounds));
            assert_eq!(own_binding(&list, &p), Some(1));
        }
        let note = own(1, true, 40, 1);
        assert!(
            !is_wide(&binding(note.trigger(), Action::StopSounds), &note),
            "a note has no value to wait for"
        );
    }

    #[test]
    fn a_binding_belongs_to_the_console_it_was_made_for() {
        let here = own(1, true, 40, 1);
        let there = PadTrigger { console: ConsoleKey::from_hex("ee"), ..here };
        let mut list = Vec::new();
        apply(&mut list, &here, Built::Set(Action::StopSounds));
        assert_eq!(list[0].source.as_deref(), Some("00000000000000ff"));
        assert!(here.runs(&list[0]) && !there.runs(&list[0]));
        assert!(own_binding(&list, &there).is_none());

        list[0].source = None;
        assert_eq!(own_binding(&list, &here), Some(0), "made before consoles were told apart");
        let one_of_two = PadTrigger { alone: false, ..here };
        assert!(one_of_two.runs(&list[0]) && own_binding(&list, &one_of_two).is_none());
        assert_eq!(apply(&mut list, &one_of_two, Built::Remove), Applied::Unchanged);
    }

    #[test]
    fn a_binding_follows_the_message_of_its_pad() {
        let before = PadTrigger { send: Sends::Release, ..own(1, false, 20, 1) };
        for now in [
            PadTrigger { send: Sends::Both, ..before },
            PadTrigger { control: 21, ..before },
            PadTrigger { channel: 2, ..before },
            PadTrigger { note: true, ..before },
            PadTrigger { off: 3, ..before },
        ] {
            let mut list = Vec::new();
            apply(&mut list, &before, Built::Set(Action::StopSounds));
            assert_eq!(follow(&mut list, &[now, pad(5)], &before, &now), Followed::Moved, "{now:?}");
            assert_eq!((list.len(), own_binding(&list, &now)), (1, Some(0)));
            assert_eq!(follow(&mut list, &[now, pad(5)], &before, &now), Followed::Same);
        }
    }

    #[test]
    fn a_release_that_still_runs_something_is_found() {
        let both = own(1, false, 20, 1);
        let release = PadTrigger { send: Sends::Release, ..both };
        let mut list = Vec::new();
        apply(&mut list, &release, Built::Set(Action::StopSounds));
        assert!(own_binding(&list, &both).is_none());
        assert_eq!(bindings_for(&list, &both), vec![0], "the pad says what its release does");
        assert!(bindings_for(&list, &PadTrigger { send: Sends::Press, ..both }).is_empty());
    }

    #[test]
    fn a_binding_stays_where_another_pad_has_to_do_with_it() {
        let before = own(1, false, 20, 1);
        let now = PadTrigger { control: 21, ..before };
        let made = || {
            let mut list = Vec::new();
            apply(&mut list, &before, Built::Set(Action::StopSounds));
            list
        };
        for other in [own(2, false, 20, 1), own(2, false, 21, 1)] {
            let mut list = made();
            assert_eq!(follow(&mut list, &[now, other], &before, &now), Followed::Left);
            assert_eq!(list, made());
        }
        let mut list = made();
        apply(&mut list, &now, Built::Set(sound("/a.wav")));
        let both = list.clone();
        assert_eq!(follow(&mut list, &[now], &before, &now), Followed::Left, "two would run at once");
        assert_eq!(list, both);
        assert_eq!(follow(&mut [], &[now], &before, &now), Followed::Same);
    }

    #[test]
    fn the_editor_builds_each_kind_of_action() {
        let base = Fields::default();
        assert_eq!(build(&base, None), Ok(Built::Remove));
        let sound_fields = Fields { what: What::Sound, ..base.clone() };
        assert!(matches!(build(&sound_fields, None), Ok(Built::Incomplete(_))));
        let ready =
            Fields { file: "/sounds/a.wav".into(), volume: 250, mode: SoundMode::Hold, ..sound_fields };
        assert!(matches!(
            build(&ready, None),
            Ok(Built::Set(Action::Sound(p))) if p.volume == 100 && p.mode == SoundMode::Hold
        ));
        let keys = Fields { what: What::Keys, keys: "shift+ctrl+m".into(), ..base.clone() };
        assert_eq!(build(&keys, None), Ok(Built::Set(Action::Keys { keys: "Ctrl+Shift+M".into() })));
        let wrong = Fields { keys: "Ctrl+Banana".into(), ..keys };
        assert!(build(&wrong, None).is_err());
        let command = Fields { what: What::Command, ..base.clone() };
        assert!(matches!(build(&command, None), Ok(Built::Incomplete(_))));
        let command = Fields { program: "notify-send".into(), args: "Hello world".into(), ..command };
        assert_eq!(
            build(&command, None),
            Ok(Built::Set(Action::Shell {
                program: "notify-send".into(),
                args: vec!["Hello".into(), "world".into()]
            }))
        );
        let internal =
            Fields { what: What::Openstentor, action: Some(ActionKind::RecordMarker), ..base.clone() };
        assert_eq!(build(&internal, None), Ok(Built::Set(Action::Api { command: Command::RecorderMarker })));
        let stop = Fields { action: Some(ActionKind::StopSounds), ..internal.clone() };
        assert_eq!(build(&stop, None), Ok(Built::Set(Action::StopSounds)));
        let bad = Fields { action: Some(ActionKind::Mute), params: [12, 1], ..internal.clone() };
        assert!(build(&bad, None).is_err());
    }

    #[test]
    fn the_obs_actions_are_built_and_read_back() {
        let base = Fields { what: What::Obs, ..Fields::default() };
        assert!(matches!(build(&base, None), Ok(Built::Incomplete(_))));
        let scene = Fields { scene: "  Interview ".into(), ..base.clone() };
        let action = Action::ObsScene { scene: "Interview".into() };
        assert_eq!(build(&scene, None), Ok(Built::Set(action.clone())));
        let fields = Fields::of(&action);
        assert_eq!(
            (fields.what, fields.obs, fields.scene.as_str()),
            (What::Obs, ActionKind::ObsScene, "Interview")
        );
        for (kind, action) in [
            (ActionKind::ObsRecording, Action::ObsRecording),
            (ActionKind::ObsStreaming, Action::ObsStreaming),
        ] {
            let fields = Fields { obs: kind, ..base.clone() };
            assert_eq!(build(&fields, None), Ok(Built::Set(action.clone())));
            assert_eq!(Fields::of(&action).obs, kind);
        }
        let mut list = Vec::new();
        let pad = own(1, false, 20, 1);
        assert_eq!(apply(&mut list, &pad, Built::Set(action.clone())), Applied::Changed);
        assert_eq!(list[0].action, action, "stored, then read back by the message of the pad");
        assert_eq!(own_binding(&list, &pad), Some(0));
        let text = serde_json::to_string(&list).expect("write");
        let again: Vec<Binding> = serde_json::from_str(&text).expect("read");
        assert_eq!(again, list);
    }

    #[test]
    fn the_other_obs_actions_are_built_and_read_back() {
        let base = Fields { what: What::Obs, ..Fields::default() };
        let source = Fields { obs: ActionKind::ObsSource, scene: "Intro".into(), ..base.clone() };
        assert!(matches!(build(&source, None), Ok(Built::Incomplete(_))), "the source is missing");
        let source = Fields { source: " Logo ".into(), toggle: Toggle::Off, ..source };
        let action = Action::ObsSource { scene: "Intro".into(), source: "Logo".into(), show: Toggle::Off };
        assert_eq!(build(&source, None), Ok(Built::Set(action.clone())));
        let read = Fields::of(&action);
        assert_eq!(
            (read.obs, read.scene.as_str(), read.source.as_str(), read.toggle),
            (ActionKind::ObsSource, "Intro", "Logo", Toggle::Off)
        );
        let mute = Action::ObsMute { input: "Mic/Aux".into(), mute: Toggle::Flip };
        let fields = Fields { obs: ActionKind::ObsMute, source: "Mic/Aux".into(), ..base.clone() };
        assert_eq!(build(&fields, None), Ok(Built::Set(mute.clone())));
        assert_eq!(Fields::of(&mute).source, "Mic/Aux");
        let switch = Action::ObsSwitch { scene: "Intro".into() };
        let fields = Fields { obs: ActionKind::ObsSwitch, scene: "Intro".into(), ..base.clone() };
        assert_eq!(build(&fields, None), Ok(Built::Set(switch.clone())));
        assert!(matches!(
            build(&Fields { obs: ActionKind::ObsSwitch, ..base.clone() }, None),
            Ok(Built::Incomplete(_))
        ));
        for (kind, action) in [
            (ActionKind::ObsTake, Action::ObsTake),
            (ActionKind::ObsReplay, Action::ObsReplay),
            (ActionKind::ObsScreenshot, Action::ObsScreenshot),
            (ActionKind::ObsVirtualCam, Action::ObsVirtualCam),
        ] {
            assert_eq!(build(&Fields { obs: kind, ..base.clone() }, None), Ok(Built::Set(action.clone())));
            assert_eq!((Fields::of(&action).what, Fields::of(&action).obs), (What::Obs, kind));
        }
        for kind in OBS_CHOICES {
            assert!(kind.from_pad(), "{kind:?}");
        }
        assert_eq!(
            &OBS_CHOICES[..3],
            &[ActionKind::ObsScene, ActionKind::ObsRecording, ActionKind::ObsStreaming]
        );
    }

    #[test]
    fn an_action_the_editor_cannot_show_is_kept() {
        let custom = Action::Api { command: Command::ParamGet { name: "x".into() } };
        let fields = Fields::of(&custom);
        assert_eq!((fields.what, fields.action), (What::Openstentor, None));
        assert_eq!(build(&fields, Some(&custom)), Ok(Built::Set(custom)));
        assert!(matches!(build(&fields, None), Ok(Built::Incomplete(_))));
        assert!(matches!(build(&fields, Some(&sound("/a.wav"))), Ok(Built::Incomplete(_))));
    }

    #[test]
    fn what_a_binding_does_is_read_back_into_the_editor() {
        let play = Play {
            file: "/s/a.wav".into(),
            output: Some("game".into()),
            volume: 40,
            mode: SoundMode::OneShot,
        };
        let fields = Fields::of(&Action::Sound(play.clone()));
        assert_eq!((fields.what, fields.file.as_str(), fields.volume), (What::Sound, "/s/a.wav", 40));
        assert_eq!(build(&fields, None), Ok(Built::Set(Action::Sound(play))));
        let keys = Fields::of(&Action::Keys { keys: "F5".into() });
        assert_eq!((keys.what, keys.keys.as_str()), (What::Keys, "F5"));
        let shell = Action::Shell { program: "ls".into(), args: vec!["-l".into()] };
        assert_eq!(build(&Fields::of(&shell), None), Ok(Built::Set(shell)));
        let spaced = Action::Shell { program: "notify-send".into(), args: vec!["Fader at the top".into()] };
        assert_eq!(build(&Fields::of(&spaced), None), Ok(Built::Set(spaced)));
        let open =
            Fields { what: What::Command, program: "ls".into(), args: "\"a".into(), ..Fields::default() };
        assert!(build(&open, None).is_err());
        let mute = Action::Api {
            command: Command::ChannelMute { channel: crate::api::types::ChannelRef::Number(3), muted: true },
        };
        let fields = Fields::of(&mute);
        assert_eq!((fields.action, fields.params[0]), (Some(ActionKind::Mute), 3));
        assert_eq!(build(&fields, None), Ok(Built::Set(mute)));
    }

    #[test]
    fn applying_creates_changes_and_removes_one_binding() {
        let p = own(1, true, 40, 1);
        let mut list = Vec::new();
        assert_eq!(apply(&mut list, &p, Built::Remove), Applied::Unchanged);
        assert_eq!(apply(&mut list, &p, Built::Incomplete("x".into())), Applied::Unchanged);
        assert!(list.is_empty());
        assert_eq!(apply(&mut list, &p, Built::Set(sound("/a.wav"))), Applied::Changed);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].trigger, p.trigger());
        assert_eq!(apply(&mut list, &p, Built::Set(sound("/a.wav"))), Applied::Unchanged);
        list[0].name = "Horn".into();
        assert_eq!(apply(&mut list, &p, Built::Set(Action::StopSounds)), Applied::Changed);
        assert_eq!((list.len(), list[0].name.as_str()), (1, "Horn"), "the name of the binding is kept");
        match apply(&mut list, &p, Built::Remove) {
            Applied::Removed(0, binding) => assert_eq!(binding.action, Action::StopSounds),
            other => panic!("{other:?}"),
        }
        assert!(list.is_empty());
        apply(&mut list, &p, Built::Set(sound("/b.wav")));
        let missing = Built::Incomplete("a sound is missing".into());
        assert_eq!(apply(&mut list, &p, missing), Applied::Unchanged);
        assert_eq!(list[0].action, sound("/b.wav"), "what the pad does stays until the choice is complete");
    }

    #[test]
    fn a_tile_follows_its_own_binding_and_leaves_the_persons_alone() {
        let mine = sound("/a.wav");
        let play =
            |file: &str| Play { file: file.into(), output: None, volume: 100, mode: SoundMode::Toggle };
        let louder = Play { volume: 60, ..play("/a.wav") };
        let on = |action: Action| binding(pad(3).trigger(), action);
        let (own, other) = (on(mine.clone()), on(Action::StopSounds));
        let set = |p: &Play| Built::Set(Action::Sound(p.clone()));

        assert_eq!(
            plan_tile(Some(&own), Some(&louder), Some(&play("/a.wav"))),
            TilePlan::Apply(set(&louder))
        );
        assert_eq!(plan_tile(Some(&own), None, Some(&play("/a.wav"))), TilePlan::Apply(Built::Remove));
        assert_eq!(
            plan_tile(Some(&other), Some(&louder), Some(&play("/a.wav"))),
            TilePlan::Lost(Some(other.clone())),
            "an action of the person is never replaced by a tile that follows its pad"
        );
        assert_eq!(plan_tile(Some(&other), None, Some(&play("/a.wav"))), TilePlan::Lost(Some(other.clone())));
        assert_eq!(
            plan_tile(None, Some(&louder), Some(&play("/a.wav"))),
            TilePlan::Lost(None),
            "a binding the person removed is not made again"
        );
        assert_eq!(
            plan_tile(Some(&on(sound("/b.wav"))), Some(&louder), Some(&play("/a.wav"))),
            TilePlan::Lost(Some(on(sound("/b.wav"))))
        );

        assert_eq!(plan_tile(None, Some(&louder), None), TilePlan::Apply(set(&louder)));
        assert_eq!(
            plan_tile(Some(&other), Some(&louder), None),
            TilePlan::Replace(set(&louder), other.clone())
        );
        assert_eq!(
            plan_tile(Some(&on(sound("/a.wav"))), Some(&play("/a.wav")), None),
            TilePlan::Apply(set(&play("/a.wav")))
        );
        assert_eq!(plan_tile(Some(&other), None, None), TilePlan::Nothing);
        assert_eq!(plan_tile(None, None, None), TilePlan::Nothing);
    }

    #[test]
    fn a_tile_changed_while_its_console_is_absent_takes_its_pad_along() {
        let play =
            |file: &str| Play { file: file.into(), output: None, volume: 100, mode: SoundMode::Toggle };
        let louder = Play { volume: 60, ..play("/a.wav") };
        let on = |pad: PadTrigger, console: &str, file: &str| Binding {
            source: Some(console.into()),
            ..binding(pad.trigger(), sound(file))
        };
        let mut list = vec![
            on(pad(3), "b2", "/a.wav"),
            on(own(3, true, 40, 2), "a1", "/a.wav"),
            on(pad(4), "a1", "/b.wav"),
        ];
        let change =
            |list: &mut Vec<Binding>, to: Option<Play>, was: &Play| apply_away(list, 3, Some("a1"), to, was);
        assert_eq!(change(&mut list, Some(louder.clone()), &play("/a.wav")), Some(Applied::Changed));
        assert_eq!(list[1].action, Action::Sound(louder.clone()), "found by its console and its sound");
        assert_eq!(list[0].action, sound("/a.wav"), "the pad of another console keeps its own");
        assert_eq!(change(&mut list, Some(louder.clone()), &play("/a.wav")), None, "no such sound any more");
        assert!(matches!(change(&mut list, None, &louder), Some(Applied::Removed(1, _))));
        assert_eq!(list.len(), 2, "a tile that is removed frees its pad");
    }

    #[test]
    fn two_pads_of_an_absent_console_with_one_sound_are_told_apart_by_the_usual_message() {
        let was = Play { file: "/a.wav".into(), output: None, volume: 100, mode: SoundMode::Toggle };
        let on = |pad: PadTrigger| Binding {
            source: Some("a1".into()),
            ..binding(pad.trigger(), sound("/a.wav"))
        };
        let usual = [on(pad(3)), on(pad(5))];
        assert_eq!(away_binding(&usual, 5, Some("a1"), &was), Some(1));
        let changed = [on(own(3, true, 40, 1)), on(own(5, true, 41, 1))];
        assert_eq!(away_binding(&changed, 5, Some("a1"), &was), None, "nothing tells which is which");
        let any = Trigger { kind: Kind::ControlChange, number: 5, channel: None, value: None };
        let wide = [Binding { source: Some("a1".into()), ..binding(any, sound("/a.wav")) }];
        assert_eq!(away_binding(&wide, 5, Some("a1"), &was), None, "the person made that one");
    }

    #[test]
    fn an_output_that_is_gone_stays_in_the_list_under_its_name() {
        let mut outputs = vec![
            Output { label: "System".into(), node: None },
            Output { label: "Game".into(), node: Some("game".into()) },
        ];
        assert_eq!(with_output(&mut outputs, &None), 0);
        assert_eq!(with_output(&mut outputs, &Some("game".into())), 1);
        assert_eq!(with_output(&mut outputs, &Some("usb".into())), 2);
        assert_eq!(outputs[2].label, "usb (not connected)");
        assert_eq!(with_output(&mut outputs, &Some("usb".into())), 2);
        assert_eq!(outputs.len(), 3);
    }

    #[test]
    fn the_choices_have_an_index() {
        for (i, what) in What::ALL.iter().enumerate() {
            assert_eq!(what.index(), i as i32);
            assert_eq!(What::from_index(i as i32), *what);
        }
        assert_eq!(What::from_index(-1), What::Nothing);
    }

    #[test]
    fn a_pad_runs_a_composition() {
        let action = Action::Composition { id: 4 };
        let fields = Fields::of(&action);
        assert_eq!((fields.what, fields.composition), (What::Composition, 4));
        assert_eq!(build(&fields, None), Ok(Built::Set(action.clone())));
        let none = Fields { what: What::Composition, ..Fields::default() };
        assert!(matches!(build(&none, None), Ok(Built::Incomplete(_))));
        assert_eq!(classify(&action).0, ActionKind::Composition);
        assert!(ActionKind::Composition.from_pad());
        let mut bindings = Vec::new();
        let pad = PadTrigger {
            index: 3,
            console: None,
            alone: true,
            custom: false,
            note: false,
            control: 0,
            channel: 1,
            on: 127,
            off: 0,
            send: Sends::Press,
        };
        assert_eq!(apply(&mut bindings, &pad, Built::Set(action.clone())), Applied::Changed);
        assert_eq!(bindings[0].action, action);
        let text = serde_json::to_string(&bindings[0]).expect("written");
        assert!(text.contains(r#""type":"composition""#));
        let back: Binding = serde_json::from_str(&text).expect("read");
        assert_eq!(back.action, action);
    }
}
