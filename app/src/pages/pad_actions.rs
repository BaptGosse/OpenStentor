//! What a MIDI trigger pad does on this computer: the message the pad sends, the pads that send the
//! same one, a free number for it, and the binding of the settings that answers it. The binding is
//! the one of Settings, MIDI bindings: the pad only finds it by its message, and creates or changes
//! it.

use openstentor_i18n::{tr, tr_noop};

use crate::api::midi::{Action, Binding, Kind, Message, Trigger};
use crate::api::sounds::{Play, SoundMode};
use crate::chord::Chord;
use crate::pages::midi_bindings::{ActionKind, Draft, classify, trigger_summary};

/// What a pad does on this computer, in the order of the list of the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Nothing,
    Sound,
    Keys,
    Command,
    Openstentor,
}

impl What {
    pub const ALL: [What; 5] = [What::Nothing, What::Sound, What::Keys, What::Command, What::Openstentor];

    pub fn label(self) -> &'static str {
        match self {
            What::Nothing => tr_noop!("Nothing"),
            What::Sound => tr_noop!("Play a sound"),
            What::Keys => tr_noop!("Press a keyboard shortcut"),
            What::Command => tr_noop!("Run a command"),
            What::Openstentor => tr_noop!("Do an action of OpenStentor"),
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

fn seven_bits(value: i32) -> u8 {
    value.clamp(0, 127) as u8
}

/// The MIDI message settings of one trigger pad, as the console keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadTrigger {
    /// Index of the pad on the console, all banks counted.
    pub index: i32,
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

/// The lowest number no other pad sends with the note or controller and the channel `pad` has
/// once its message is its own.
pub fn free_number(all: &[PadTrigger], pad: &PadTrigger) -> Option<u8> {
    let (note, channel) = (pad.note, pad.channel.clamp(1, 16) as u8);
    (0..=127u8).find(|n| {
        !all.iter().any(|o| {
            o.index != pad.index
                && o.sends_note() == note
                && o.channel_sent() == channel
                && o.number_sent() == *n
        })
    })
}

/// The bindings of the settings that answer the message of `pad`, first to last.
pub fn bindings_for(bindings: &[Binding], pad: &PadTrigger) -> Vec<usize> {
    let message = pad.answered();
    bindings.iter().enumerate().filter(|(_, b)| b.trigger.matches(&message)).map(|(i, _)| i).collect()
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
    /// The action of OpenStentor; `None` for one the editor cannot show.
    pub action: Option<ActionKind>,
    pub params: [i32; 2],
}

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
                fields.args = args.join(" ");
            }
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
    /// No binding answers the pad.
    Remove,
    Set(Action),
    /// Something is missing, which this says: there is no binding until it is given.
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
        What::Openstentor => match fields.action {
            Some(kind) => {
                let draft = Draft { action: kind, params: fields.params, ..Draft::default() };
                Ok(Built::Set(draft.build(None)?.action))
            }
            None => Ok(original.map_or_else(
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
    Removed(usize, Binding),
}

/// Creates the binding of `pad`, changes the one that answers it, or removes it.
pub fn apply(bindings: &mut Vec<Binding>, pad: &PadTrigger, built: Built) -> Applied {
    let found = bindings_for(bindings, pad).first().copied();
    match (built, found) {
        (Built::Incomplete(_) | Built::Remove, None) => Applied::Unchanged,
        (Built::Incomplete(_) | Built::Remove, Some(i)) => Applied::Removed(i, bindings.remove(i)),
        (Built::Set(action), Some(i)) => {
            if bindings[i].action == action {
                Applied::Unchanged
            } else {
                bindings[i].action = action;
                Applied::Changed
            }
        }
        (Built::Set(action), None) => {
            bindings.push(Binding { name: String::new(), console: None, trigger: pad.trigger(), action });
            Applied::Changed
        }
    }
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
    }

    #[test]
    fn a_pad_finds_the_binding_of_the_settings() {
        let p = own(1, false, 20, 3);
        let mine =
            Binding { name: "Horn".into(), console: None, trigger: p.trigger(), action: sound("/a.wav") };
        let wide = Binding {
            name: String::new(),
            console: None,
            trigger: Trigger { kind: Kind::ControlChange, number: 20, channel: None, value: None },
            action: Action::StopSounds,
        };
        let other = Binding { trigger: Trigger { number: 21, ..p.trigger() }, ..mine.clone() };
        assert_eq!(bindings_for(&[other, wide, mine], &p), vec![1, 2]);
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
    fn an_action_the_editor_cannot_show_is_kept() {
        let custom = Action::Api { command: Command::ParamGet { name: "x".into() } };
        let fields = Fields::of(&custom);
        assert_eq!((fields.what, fields.action), (What::Openstentor, None));
        assert_eq!(build(&fields, Some(&custom)), Ok(Built::Set(custom)));
        assert!(matches!(build(&fields, None), Ok(Built::Incomplete(_))));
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
        assert!(
            matches!(
                apply(&mut list, &p, Built::Incomplete("a sound is missing".into())),
                Applied::Removed(0, _)
            ),
            "a choice that lacks something leaves no binding"
        );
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
}
