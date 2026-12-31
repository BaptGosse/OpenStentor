//! What the MIDI bindings editor shows and builds: summaries of triggers and actions, and the
//! conversion between a binding and the fields of the editor.

use crate::api::Command;
use crate::api::midi::{Action, Binding, Kind, Message, Trigger};
use crate::api::obs::Toggle;
use crate::api::types::ChannelRef;
use openstentor_i18n::{self as i18n, tr, tr_noop};

/// What a binding does, as the editor lists it. `Custom` is an action the editor cannot show
/// as fields (written in the preferences file); it is kept as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Mute,
    Unmute,
    PadPress,
    BankSelect,
    BankNext,
    BankPrevious,
    RecordStart,
    RecordPause,
    RecordResume,
    RecordStop,
    RecordMarker,
    SaveShow,
    ShowWindow,
    Program,
    StopSounds,
    /// A sound played on this computer; it is set from the pad on the Pads page and kept as it is here.
    PlaySound,
    /// A keyboard shortcut pressed on this computer; set from the pad, kept as it is here.
    PressKeys,
    /// The scene of OBS to switch to; set from the pad, kept as it is here.
    ObsScene,
    /// Start or stop the recording of OBS; set from the pad.
    ObsRecording,
    /// Start or stop the stream of OBS; set from the pad.
    ObsStreaming,
    /// A pad of the scene switcher of OBS; set from the OBS page.
    ObsSwitch,
    ObsTake,
    ObsSource,
    ObsMute,
    ObsReplay,
    ObsScreenshot,
    ObsVirtualCam,
    /// A composition to run; set from the pad.
    Composition,
    Custom,
}

impl ActionKind {
    /// The ones that can be chosen, in the order of the list. The program stays at index 13: the
    /// editor of the settings knows it by that number.
    pub const CHOICES: [ActionKind; 15] = [
        ActionKind::Mute,
        ActionKind::Unmute,
        ActionKind::PadPress,
        ActionKind::BankSelect,
        ActionKind::BankNext,
        ActionKind::BankPrevious,
        ActionKind::RecordStart,
        ActionKind::RecordPause,
        ActionKind::RecordResume,
        ActionKind::RecordStop,
        ActionKind::RecordMarker,
        ActionKind::SaveShow,
        ActionKind::ShowWindow,
        ActionKind::Program,
        ActionKind::StopSounds,
    ];

    /// The actions of OpenStentor itself, for the pad editor, where a program has a choice of its own.
    pub fn of_openstentor() -> Vec<ActionKind> {
        Self::CHOICES.iter().copied().filter(|k| *k != ActionKind::Program).collect()
    }

    /// Whether the editor of the settings only shows this action: the pad sets it.
    pub fn from_pad(self) -> bool {
        matches!(
            self,
            ActionKind::PlaySound
                | ActionKind::PressKeys
                | ActionKind::ObsScene
                | ActionKind::ObsRecording
                | ActionKind::ObsStreaming
                | ActionKind::ObsSwitch
                | ActionKind::ObsTake
                | ActionKind::ObsSource
                | ActionKind::ObsMute
                | ActionKind::ObsReplay
                | ActionKind::ObsScreenshot
                | ActionKind::ObsVirtualCam
                | ActionKind::Composition
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            ActionKind::Mute => tr_noop!("Mute a channel"),
            ActionKind::Unmute => tr_noop!("Unmute a channel"),
            ActionKind::PadPress => tr_noop!("Press a pad"),
            ActionKind::BankSelect => tr_noop!("Select a pad bank"),
            ActionKind::BankNext => tr_noop!("Next pad bank"),
            ActionKind::BankPrevious => tr_noop!("Previous pad bank"),
            ActionKind::RecordStart => tr_noop!("Start recording"),
            ActionKind::RecordPause => tr_noop!("Pause recording"),
            ActionKind::RecordResume => tr_noop!("Resume recording"),
            ActionKind::RecordStop => tr_noop!("Stop recording"),
            ActionKind::RecordMarker => tr_noop!("Drop a marker"),
            ActionKind::SaveShow => tr_noop!("Save the show"),
            ActionKind::ShowWindow => tr_noop!("Show the OpenStentor window"),
            ActionKind::Program => tr_noop!("Run a program"),
            ActionKind::StopSounds => tr_noop!("Stop all sounds of this computer"),
            ActionKind::PlaySound => tr_noop!("Play a sound"),
            ActionKind::PressKeys => tr_noop!("Press a keyboard shortcut"),
            ActionKind::ObsScene => tr_noop!("Switch the OBS scene"),
            ActionKind::ObsRecording => tr_noop!("Start or stop recording in OBS"),
            ActionKind::ObsStreaming => tr_noop!("Start or stop streaming in OBS"),
            ActionKind::ObsSwitch => tr_noop!("Pad of the OBS scene switcher"),
            ActionKind::ObsTake => tr_noop!("Take the preview on air in OBS"),
            ActionKind::ObsSource => tr_noop!("Show or hide a source in OBS"),
            ActionKind::ObsMute => tr_noop!("Mute or unmute a source in OBS"),
            ActionKind::ObsReplay => tr_noop!("Save the replay buffer of OBS"),
            ActionKind::ObsScreenshot => tr_noop!("Take a screenshot in OBS"),
            ActionKind::ObsVirtualCam => tr_noop!("Start or stop the virtual camera of OBS"),
            ActionKind::Composition => tr_noop!("Run a composition"),
            ActionKind::Custom => tr_noop!("Custom command"),
        }
    }

    /// Names of the numbers the action takes: none, one or two.
    pub fn parameters(self) -> &'static [&'static str] {
        match self {
            ActionKind::Mute | ActionKind::Unmute => &[tr_noop!("Channel")],
            ActionKind::PadPress => &[tr_noop!("Bank"), tr_noop!("Pad")],
            ActionKind::BankSelect => &[tr_noop!("Bank")],
            _ => &[],
        }
    }

    pub fn index(self) -> i32 {
        Self::CHOICES.iter().position(|k| *k == self).map_or(-1, |i| i as i32)
    }

    pub fn from_index(index: i32) -> Option<ActionKind> {
        usize::try_from(index).ok().and_then(|i| Self::CHOICES.get(i)).copied()
    }
}

pub const KINDS: [Kind; 4] = [Kind::NoteOn, Kind::NoteOff, Kind::ControlChange, Kind::ProgramChange];

pub fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::NoteOn => tr_noop!("Note on"),
        Kind::NoteOff => tr_noop!("Note off"),
        Kind::ControlChange => tr_noop!("Controller"),
        Kind::ProgramChange => tr_noop!("Program change"),
    }
}

pub fn kind_index(kind: Kind) -> i32 {
    KINDS.iter().position(|k| *k == kind).map_or(0, |i| i as i32)
}

/// "Note on 36 on channel 10, velocity 100", for the list.
pub fn trigger_summary(t: &Trigger) -> String {
    let mut text = format!("{} {}", i18n::t(kind_label(t.kind)), t.number);
    if let Some(c) = t.channel {
        text.push_str(&tr!(" on channel {c}", c = c));
    }
    if let Some(v) = t.value {
        text.push_str(&match t.kind {
            Kind::NoteOn | Kind::NoteOff => tr!(", velocity {value}", value = v),
            _ => tr!(", value {value}", value = v),
        });
    }
    text
}

fn number(c: &ChannelRef) -> Option<u8> {
    match c {
        ChannelRef::Number(n) => u8::try_from(*n).ok(),
        ChannelRef::Name(_) => None,
    }
}

/// The kind of an action and its numbers.
pub fn classify(action: &Action) -> (ActionKind, [i32; 2]) {
    match action {
        Action::Shell { .. } => (ActionKind::Program, [0, 0]),
        Action::Sound(_) => (ActionKind::PlaySound, [0, 0]),
        Action::Keys { .. } => (ActionKind::PressKeys, [0, 0]),
        Action::StopSounds => (ActionKind::StopSounds, [0, 0]),
        Action::ObsScene { .. } => (ActionKind::ObsScene, [0, 0]),
        Action::ObsRecording => (ActionKind::ObsRecording, [0, 0]),
        Action::ObsStreaming => (ActionKind::ObsStreaming, [0, 0]),
        Action::ObsSwitch { .. } => (ActionKind::ObsSwitch, [0, 0]),
        Action::ObsTake => (ActionKind::ObsTake, [0, 0]),
        Action::ObsSource { .. } => (ActionKind::ObsSource, [0, 0]),
        Action::ObsMute { .. } => (ActionKind::ObsMute, [0, 0]),
        Action::ObsReplay => (ActionKind::ObsReplay, [0, 0]),
        Action::ObsScreenshot => (ActionKind::ObsScreenshot, [0, 0]),
        Action::ObsVirtualCam => (ActionKind::ObsVirtualCam, [0, 0]),
        Action::Composition { .. } => (ActionKind::Composition, [0, 0]),
        Action::Api { command } => match command {
            Command::ChannelMute { channel, muted } => match number(channel) {
                Some(n) => (if *muted { ActionKind::Mute } else { ActionKind::Unmute }, [i32::from(n), 0]),
                None => (ActionKind::Custom, [0, 0]),
            },
            Command::PadPress { bank, pad } => (ActionKind::PadPress, [i32::from(*bank), i32::from(*pad)]),
            Command::BankSelect { bank } => (ActionKind::BankSelect, [i32::from(*bank), 0]),
            Command::BankStep { step: 1 } => (ActionKind::BankNext, [0, 0]),
            Command::BankStep { step: -1 } => (ActionKind::BankPrevious, [0, 0]),
            Command::RecorderStart => (ActionKind::RecordStart, [0, 0]),
            Command::RecorderPause => (ActionKind::RecordPause, [0, 0]),
            Command::RecorderResume => (ActionKind::RecordResume, [0, 0]),
            Command::RecorderStop => (ActionKind::RecordStop, [0, 0]),
            Command::RecorderMarker => (ActionKind::RecordMarker, [0, 0]),
            Command::ShowSave { include_credentials: false, output: None } => (ActionKind::SaveShow, [0, 0]),
            Command::AppShow => (ActionKind::ShowWindow, [0, 0]),
            _ => (ActionKind::Custom, [0, 0]),
        },
    }
}

/// "Mute channel 1", "Run notify-send", for the list.
pub fn action_summary(action: &Action) -> String {
    action_summary_named(action, &|_| None)
}

/// [`action_summary`], with the name given to a channel after its number; `given` tells the name of
/// the channel counted from 1.
pub fn action_summary_named(action: &Action, given: &dyn Fn(i32) -> Option<String>) -> String {
    let (kind, n) = classify(action);
    match (kind, action) {
        (ActionKind::Mute, _) => match given(n[0]) {
            Some(name) => tr!("Mute channel {number} ({name})", number = n[0], name = name),
            None => tr!("Mute channel {number}", number = n[0]),
        },
        (ActionKind::Unmute, _) => match given(n[0]) {
            Some(name) => tr!("Unmute channel {number} ({name})", number = n[0], name = name),
            None => tr!("Unmute channel {number}", number = n[0]),
        },
        (ActionKind::PadPress, _) => tr!("Press pad {pad} of bank {bank}", pad = n[1], bank = n[0]),
        (ActionKind::BankSelect, _) => tr!("Select bank {bank}", bank = n[0]),
        (ActionKind::Program, Action::Shell { program, .. }) => tr!("Run {program}", program = program),
        (ActionKind::PlaySound, Action::Sound(play)) => {
            let name = play.file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            tr!("Play {sound}", sound = name)
        }
        (ActionKind::PressKeys, Action::Keys { keys }) => {
            let shown = crate::chord::Chord::parse(keys).map_or_else(|_| keys.clone(), |c| c.shown());
            tr!("Press {keys}", keys = shown)
        }
        (ActionKind::ObsScene, Action::ObsScene { scene }) => tr!("Switch OBS to {scene}", scene = scene),
        (ActionKind::ObsSwitch, Action::ObsSwitch { scene }) => tr!("OBS switcher: {scene}", scene = scene),
        (ActionKind::ObsSource, Action::ObsSource { source, show, .. }) => match show {
            Toggle::On => tr!("Show {source} in OBS", source = source),
            Toggle::Off => tr!("Hide {source} in OBS", source = source),
            Toggle::Flip => tr!("Show or hide {source} in OBS", source = source),
        },
        (ActionKind::ObsMute, Action::ObsMute { input, mute }) => match mute {
            Toggle::On => tr!("Mute {source} in OBS", source = input),
            Toggle::Off => tr!("Unmute {source} in OBS", source = input),
            Toggle::Flip => tr!("Mute or unmute {source} in OBS", source = input),
        },
        (ActionKind::Composition, Action::Composition { id }) => {
            match crate::compositions::find(&crate::compositions::Reference::Id(*id)) {
                Some(c) => tr!("Run {composition}", composition = c.name),
                None => tr!("Run a composition that no longer exists"),
            }
        }
        (ActionKind::Custom, Action::Api { command }) => {
            let text = serde_json::to_value(command).ok();
            let method = text.as_ref().and_then(|v| v.get("method")?.as_str().map(str::to_string));
            tr!("Command {name}", name = method.unwrap_or_else(|| tr!("unknown")))
        }
        _ => i18n::t(kind.label()),
    }
}

/// The arguments of a program as one line of text: one that is empty, or that has a space or a
/// double quote, stands between double quotes.
pub fn join_args(args: &[String]) -> String {
    let written = |arg: &String| {
        if arg.is_empty() || arg.contains(|c: char| c.is_whitespace() || c == '"') {
            format!("\"{}\"", arg.replace('"', "\"\""))
        } else {
            arg.clone()
        }
    };
    args.iter().map(written).collect::<Vec<_>>().join(" ")
}

/// The arguments written in a line of text, as [`join_args`] writes them: separated by spaces, but
/// for those between double quotes, where two quotes in a row are one quote.
pub fn split_args(text: &str) -> Result<Vec<String>, String> {
    let (mut args, mut arg, mut quoted) = (Vec::new(), None::<String>, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.next_if_eq(&'"').is_some() => arg.get_or_insert_default().push('"'),
            '"' => {
                quoted = !quoted;
                arg.get_or_insert_default();
            }
            c if c.is_whitespace() && !quoted => args.extend(arg.take()),
            c => arg.get_or_insert_default().push(c),
        }
    }
    if quoted {
        return Err(tr!("A double quote is not closed."));
    }
    args.extend(arg);
    Ok(args)
}

/// Everything the editor holds for one binding.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub name: String,
    pub kind: Kind,
    pub number: i32,
    /// 0 for any channel.
    pub channel: i32,
    /// `None` for any value.
    pub value: Option<i32>,
    pub action: ActionKind,
    pub params: [i32; 2],
    pub program: String,
    pub args: String,
    /// The scene of OBS.
    pub scene: String,
}

impl Default for Draft {
    fn default() -> Self {
        Draft {
            name: String::new(),
            kind: Kind::NoteOn,
            number: 36,
            channel: 0,
            value: None,
            action: ActionKind::Mute,
            params: [1, 1],
            program: String::new(),
            args: String::new(),
            scene: String::new(),
        }
    }
}

impl Draft {
    pub fn of(binding: &Binding) -> Draft {
        let (action, params) = classify(&binding.action);
        let (program, args) = match &binding.action {
            Action::Shell { program, args } => (program.clone(), join_args(args)),
            _ => (String::new(), String::new()),
        };
        let scene = match &binding.action {
            Action::ObsScene { scene } => scene.clone(),
            _ => String::new(),
        };
        Draft {
            name: binding.name.clone(),
            kind: binding.trigger.kind,
            number: i32::from(binding.trigger.number),
            channel: binding.trigger.channel.map_or(0, i32::from),
            value: binding.trigger.value.map(i32::from),
            action,
            params,
            program,
            args,
            scene,
        }
    }

    /// Takes the trigger from a message the console sent.
    pub fn learn(&mut self, message: &Message) {
        self.kind = message.kind;
        self.number = i32::from(message.number);
        self.channel = i32::from(message.channel);
        self.value = match message.kind {
            Kind::NoteOn | Kind::NoteOff | Kind::ProgramChange => None,
            Kind::ControlChange => Some(i32::from(message.value)),
        };
    }

    /// The binding to save. `original` is the binding being edited: a custom action is kept.
    pub fn build(&self, original: Option<&Binding>) -> Result<Binding, String> {
        let byte = |v: i32, what: &str| {
            u8::try_from(v)
                .ok()
                .filter(|v| *v <= 127)
                .ok_or_else(|| tr!("{what} must be between 0 and 127", what = what))
        };
        let channel = match self.channel {
            0 => None,
            c if (1..=16).contains(&c) => Some(c as u8),
            _ => return Err(tr!("The MIDI channel must be between 1 and 16")),
        };
        let trigger = Trigger {
            kind: self.kind,
            number: byte(self.number, &tr!("The note or controller number"))?,
            channel,
            value: self.value.map(|v| byte(v, &tr!("The value"))).transpose()?,
        };
        let range = |v: i32, what: &str, max: i32| {
            u8::try_from(v)
                .ok()
                .filter(|v| (1..=max as u8).contains(v))
                .ok_or_else(|| tr!("{what} must be between 1 and {max}", what = what, max = max))
        };
        let [p1, p2] = self.params;
        let console = original.and_then(|b| b.console.clone());
        let source = original.and_then(|b| b.source.clone());
        let command = match self.action {
            ActionKind::Mute => Command::ChannelMute {
                channel: ChannelRef::Number(range(p1, &tr!("The channel"), 9)?.into()),
                muted: true,
            },
            ActionKind::Unmute => Command::ChannelMute {
                channel: ChannelRef::Number(range(p1, &tr!("The channel"), 9)?.into()),
                muted: false,
            },
            ActionKind::PadPress => Command::PadPress {
                bank: range(p1, &tr!("The bank"), 8)?,
                pad: range(p2, &tr!("The pad"), 8)?,
            },
            ActionKind::BankSelect => Command::BankSelect { bank: range(p1, &tr!("The bank"), 8)? },
            ActionKind::BankNext => Command::BankStep { step: 1 },
            ActionKind::BankPrevious => Command::BankStep { step: -1 },
            ActionKind::RecordStart => Command::RecorderStart,
            ActionKind::RecordPause => Command::RecorderPause,
            ActionKind::RecordResume => Command::RecorderResume,
            ActionKind::RecordStop => Command::RecorderStop,
            ActionKind::RecordMarker => Command::RecorderMarker,
            ActionKind::SaveShow => Command::ShowSave { include_credentials: false, output: None },
            ActionKind::ShowWindow => Command::AppShow,
            ActionKind::StopSounds => {
                return Ok(Binding {
                    name: self.name.trim().to_string(),
                    console,
                    source,
                    trigger,
                    action: Action::StopSounds,
                });
            }
            ActionKind::ObsScene => {
                let scene = self.scene.trim();
                if scene.is_empty() {
                    return Err(tr!("Enter the name of the OBS scene"));
                }
                return Ok(Binding {
                    name: self.name.trim().to_string(),
                    console,
                    source,
                    trigger,
                    action: Action::ObsScene { scene: scene.to_string() },
                });
            }
            ActionKind::ObsRecording | ActionKind::ObsStreaming => {
                let action = if self.action == ActionKind::ObsRecording {
                    Action::ObsRecording
                } else {
                    Action::ObsStreaming
                };
                return Ok(Binding { name: self.name.trim().to_string(), console, source, trigger, action });
            }
            ActionKind::Program => {
                let program = self.program.trim();
                if program.is_empty() {
                    return Err(tr!("Enter the program to run"));
                }
                let args = split_args(&self.args)?;
                return Ok(Binding {
                    name: self.name.trim().to_string(),
                    console,
                    source,
                    trigger,
                    action: Action::Shell { program: program.to_string(), args },
                });
            }
            ActionKind::Custom
            | ActionKind::PlaySound
            | ActionKind::PressKeys
            | ActionKind::ObsSwitch
            | ActionKind::ObsTake
            | ActionKind::ObsSource
            | ActionKind::ObsMute
            | ActionKind::ObsReplay
            | ActionKind::ObsScreenshot
            | ActionKind::ObsVirtualCam
            | ActionKind::Composition => {
                let action = original
                    .map(|b| b.action.clone())
                    .ok_or_else(|| tr!("This action cannot be created here"))?;
                return Ok(Binding { name: self.name.trim().to_string(), console, source, trigger, action });
            }
        };
        let name = self.name.trim().to_string();
        Ok(Binding { name, console, source, trigger, action: Action::Api { command } })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::sounds::{Play, SoundMode};

    fn binding(action: Action) -> Binding {
        Binding {
            name: "Mic".into(),
            console: Some("Studio".into()),
            source: Some("00000000000000ff".into()),
            trigger: Trigger { kind: Kind::NoteOn, number: 36, channel: Some(10), value: Some(100) },
            action,
        }
    }

    #[test]
    fn summaries_read_in_words() {
        let b = binding(Action::Api {
            command: Command::ChannelMute { channel: ChannelRef::Number(1), muted: true },
        });
        assert_eq!(trigger_summary(&b.trigger), "Note on 36 on channel 10, velocity 100");
        assert_eq!(action_summary(&b.action), "Mute channel 1");
        let named = |n: i32| (n == 1).then(|| "Alice".to_string());
        assert_eq!(action_summary_named(&b.action, &named), "Mute channel 1 (Alice)");
        assert_eq!(action_summary_named(&b.action, &|_| None), "Mute channel 1");
        let cc = Trigger { kind: Kind::ControlChange, number: 7, channel: None, value: Some(127) };
        assert_eq!(trigger_summary(&cc), "Controller 7, value 127");
        assert_eq!(
            action_summary(&Action::Shell { program: "notify-send".into(), args: vec![] }),
            "Run notify-send"
        );
        assert_eq!(action_summary(&Action::Api { command: Command::Version }), "Command api.version");
        assert_eq!(action_summary(&Action::Keys { keys: "Alt+F4".into() }), "Press Alt+F4");
        assert_eq!(action_summary(&Action::StopSounds), "Stop all sounds of this computer");
        assert_eq!(action_summary(&Action::ObsScene { scene: "Intro".into() }), "Switch OBS to Intro");
        assert_eq!(action_summary(&Action::ObsRecording), "Start or stop recording in OBS");
        assert_eq!(action_summary(&Action::ObsStreaming), "Start or stop streaming in OBS");
        let sound =
            Play { file: "/sounds/horn.wav".into(), output: None, volume: 100, mode: SoundMode::Toggle };
        assert_eq!(action_summary(&Action::Sound(sound)), "Play horn.wav");
    }

    #[test]
    fn a_binding_round_trips_through_the_editor() {
        for action in [
            Action::Api { command: Command::ChannelMute { channel: ChannelRef::Number(3), muted: false } },
            Action::Api { command: Command::PadPress { bank: 2, pad: 5 } },
            Action::Api { command: Command::BankStep { step: -1 } },
            Action::Api { command: Command::RecorderMarker },
            Action::Shell { program: "notify-send".into(), args: vec!["Hello".into(), "world".into()] },
            Action::Shell { program: "notify-send".into(), args: vec!["Fader at the top".into()] },
            Action::StopSounds,
            Action::ObsScene { scene: "Interview".into() },
            Action::ObsRecording,
            Action::ObsStreaming,
            Action::Keys { keys: "Ctrl+Shift+M".into() },
            Action::Sound(Play {
                file: "/sounds/horn.wav".into(),
                output: Some("game".into()),
                volume: 60,
                mode: SoundMode::Hold,
            }),
        ] {
            let original = binding(action);
            let draft = Draft::of(&original);
            assert_eq!(draft.build(Some(&original)).expect("build"), original);
        }
    }

    #[test]
    fn arguments_are_the_same_once_written_in_a_line_and_read_again() {
        for args in [
            vec![],
            vec!["-l", "/home/me"],
            vec!["Fader at the top", "-t", "10"],
            vec!["", " ", "a\tb"],
            vec![r#"say "hello""#, r#"5""#, r"C:\Program Files\x\", r#"""#],
        ] {
            let args: Vec<String> = args.into_iter().map(str::to_string).collect();
            assert_eq!(split_args(&join_args(&args)), Ok(args));
        }
        assert_eq!(join_args(&["-t".into(), "Fader at the top".into()]), r#"-t "Fader at the top""#);
        let read = |text| split_args(text).expect("read");
        assert_eq!(read("  Hello   world "), ["Hello", "world"]);
        assert_eq!(read(r#"--title="On air" it's"#), ["--title=On air", "it's"]);
        assert!(split_args(r#"one "two three"#).is_err());
    }

    #[test]
    fn a_custom_action_is_kept_and_other_fields_are_checked() {
        let custom = binding(Action::Api { command: Command::ParamGet { name: "x".into() } });
        let mut draft = Draft::of(&custom);
        assert_eq!(draft.action, ActionKind::Custom);
        draft.number = 40;
        let rebuilt = draft.build(Some(&custom)).expect("kept");
        assert_eq!(rebuilt.action, custom.action);
        assert_eq!(rebuilt.trigger.number, 40);
        assert!(draft.build(None).is_err());

        let bad = Draft { number: 200, ..Draft::default() };
        assert!(bad.build(None).is_err());
        let mut bad = Draft { action: ActionKind::PadPress, params: [9, 1], ..Draft::default() };
        assert!(bad.build(None).is_err());
        bad.params = [8, 8];
        assert!(bad.build(None).is_ok());
        let empty = Draft { action: ActionKind::Program, ..Draft::default() };
        assert!(empty.build(None).is_err());
    }

    #[test]
    fn learning_takes_the_trigger_from_a_message() {
        let mut draft = Draft::default();
        draft.learn(&Message { kind: Kind::ControlChange, channel: 2, number: 7, value: 127 });
        assert_eq!(
            (draft.kind, draft.number, draft.channel, draft.value),
            (Kind::ControlChange, 7, 2, Some(127))
        );
        draft.learn(&Message { kind: Kind::NoteOn, channel: 10, number: 36, value: 90 });
        assert_eq!((draft.kind, draft.number, draft.channel, draft.value), (Kind::NoteOn, 36, 10, None));
    }

    #[test]
    fn the_actions_of_the_pad_are_shown_but_not_offered_in_the_settings() {
        let sound = Action::Sound(Play {
            file: "/a.wav".into(),
            output: None,
            volume: 100,
            mode: SoundMode::OneShot,
        });
        assert_eq!(classify(&sound).0, ActionKind::PlaySound);
        assert!(ActionKind::PlaySound.from_pad() && ActionKind::PressKeys.from_pad());
        assert!(!ActionKind::Mute.from_pad());
        assert!(ActionKind::ObsScene.from_pad() && ActionKind::ObsRecording.from_pad());
        assert_eq!(ActionKind::ObsScene.index(), -1);
        let kept = [
            Action::ObsSwitch { scene: "Intro".into() },
            Action::ObsTake,
            Action::ObsSource { scene: "Intro".into(), source: "Logo".into(), show: Toggle::Off },
            Action::ObsMute { input: "Mic/Aux".into(), mute: Toggle::Flip },
            Action::ObsReplay,
            Action::ObsScreenshot,
            Action::ObsVirtualCam,
        ];
        for action in kept {
            let (kind, _) = classify(&action);
            assert!(kind.from_pad() && kind.index() == -1, "{kind:?} is made on the OBS page");
            let draft = Draft { action: kind, ..Draft::default() };
            assert_eq!(draft.build(Some(&binding(action.clone()))).expect("kept").action, action);
            assert!(draft.build(None).is_err());
        }
        assert_eq!(
            action_summary(&Action::ObsSource {
                scene: "A".into(),
                source: "Logo".into(),
                show: Toggle::Off
            }),
            "Hide Logo in OBS"
        );
        assert_eq!(
            action_summary(&Action::ObsMute { input: "Mic".into(), mute: Toggle::Flip }),
            "Mute or unmute Mic in OBS"
        );
        assert_eq!(action_summary(&Action::ObsSwitch { scene: "Intro".into() }), "OBS switcher: Intro");
        assert_eq!(ActionKind::PlaySound.index(), -1);
        let list = ActionKind::of_openstentor();
        assert!(!list.contains(&ActionKind::Program) && list.contains(&ActionKind::StopSounds));
        assert_eq!(ActionKind::Program.index(), 13);
    }

    #[test]
    fn every_choice_has_an_index() {
        for (i, k) in ActionKind::CHOICES.iter().enumerate() {
            assert_eq!(k.index(), i as i32);
            assert_eq!(ActionKind::from_index(i as i32), Some(*k));
        }
        assert_eq!(ActionKind::Custom.index(), -1);
    }
}
