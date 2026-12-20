//! The settings of the pads that are not sounds, described as rows so that one list of controls
//! draws every type, and the writes each row makes.

use openstentor_device::inputs::Source;
use openstentor_device::pads::options::{
    self, CALL_TYPE, CallSlot, EffectsEdit, EffectsOptions, MixerAction, MixerEdit, MixerOptions, PadOptions,
    REVERB_SIZES, ROBOT_VOICES, SyncAction, TriggerEdit, TriggerMode, TriggerOptions, TriggerSend,
    TriggerType, Unknown,
};
use openstentor_device::pads::{self, BackChannel, PadType};
use openstentor_i18n::{self as i18n, tr};
use openstentor_protocol::{Change, Node, Value};
use slint::{ModelRc, SharedString, VecModel};

use crate::{OptionKind, OptionRow};

/// An [`OptionRow`] that can be compared, so that the interface is only touched when a row changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: OptionKindName,
    pub key: String,
    pub label: String,
    pub hint: String,
    pub value: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub decimals: i32,
    pub unit: String,
    pub display: String,
    pub choices: Vec<String>,
    pub advanced: bool,
    pub enabled: bool,
    pub reason: String,
    pub unsure: bool,
    /// Never written to a real console: the control stays locked until "Under test" allows it.
    pub test: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKindName {
    Heading,
    Switch,
    Slider,
    Choice,
    Number,
    Note,
    Fact,
}

impl Row {
    fn new(kind: OptionKindName, key: &str, label: &str) -> Row {
        Row {
            kind,
            key: key.into(),
            label: label.into(),
            hint: String::new(),
            value: 0.0,
            minimum: 0.0,
            maximum: 1.0,
            step: 1.0,
            decimals: 0,
            unit: String::new(),
            display: String::new(),
            choices: Vec::new(),
            advanced: false,
            enabled: true,
            reason: String::new(),
            unsure: false,
            test: false,
        }
    }

    fn under_test(mut self) -> Row {
        self.test = true;
        self
    }

    fn adv(mut self) -> Row {
        self.advanced = true;
        self
    }

    fn tip(mut self, hint: &str) -> Row {
        self.hint = hint.into();
        self
    }

    fn only_if(mut self, condition: bool, reason: &str) -> Row {
        self.enabled = condition;
        if !condition {
            self.reason = reason.into();
        }
        self
    }

    pub fn to_slint(&self) -> OptionRow {
        OptionRow {
            key: SharedString::from(self.key.as_str()),
            label: self.label.as_str().into(),
            hint: self.hint.as_str().into(),
            kind: match self.kind {
                OptionKindName::Heading => OptionKind::Heading,
                OptionKindName::Switch => OptionKind::Switch,
                OptionKindName::Slider => OptionKind::Slider,
                OptionKindName::Choice => OptionKind::Choice,
                OptionKindName::Number => OptionKind::Number,
                OptionKindName::Note => OptionKind::Note,
                OptionKindName::Fact => OptionKind::Fact,
            },
            value: self.value as f32,
            minimum: self.minimum as f32,
            maximum: self.maximum as f32,
            step: self.step as f32,
            decimals: self.decimals,
            unit: self.unit.as_str().into(),
            display: self.display.as_str().into(),
            choices: ModelRc::new(VecModel::from(
                self.choices.iter().map(|c| SharedString::from(c.as_str())).collect::<Vec<_>>(),
            )),
            advanced: self.advanced,
            enabled: self.enabled,
            reason: self.reason.as_str().into(),
            unsure: self.unsure,
            test: self.test,
        }
    }
}

fn heading(label: &str) -> Row {
    Row::new(OptionKindName::Heading, "", label)
}

fn note(text: &str) -> Row {
    Row::new(OptionKindName::Note, "", text)
}

fn switch(key: &str, label: &str, on: bool) -> Row {
    Row { value: f64::from(u8::from(on)), ..Row::new(OptionKindName::Switch, key, label) }
}

fn choice(key: &str, label: &str, choices: Vec<String>, current: usize) -> Row {
    Row { value: current as f64, choices, ..Row::new(OptionKindName::Choice, key, label) }
}

fn percent(key: &str, label: &str, fraction: f64) -> Row {
    Row {
        value: (fraction * 100.0).round(),
        maximum: 100.0,
        unit: "%".into(),
        ..Row::new(OptionKindName::Slider, key, label)
    }
}

fn number(key: &str, label: &str, value: i32, minimum: i32, maximum: i32) -> Row {
    Row {
        value: f64::from(value),
        minimum: f64::from(minimum),
        maximum: f64::from(maximum),
        ..Row::new(OptionKindName::Number, key, label)
    }
}

/// `min + (max - min) * x²`, the curve of the console's cut knobs.
fn square(x: f64, min: f64, max: f64) -> f64 {
    min + (max - min) * x * x
}

#[cfg(test)]
fn unsquare(hz: f64, min: f64, max: f64) -> f64 {
    ((hz - min) / (max - min)).max(0.0).sqrt()
}

fn hertz(hz: f64) -> String {
    if hz >= 1000.0 {
        tr!("{value} kHz", value = i18n::decimal(hz / 1000.0, 1))
    } else {
        tr!("{value} Hz", value = hz.round())
    }
}

fn cut(key: &str, label: &str, fraction: f64, min: f64, max: f64) -> Row {
    Row {
        value: fraction,
        step: 0.005,
        display: hertz(square(fraction, min, max)),
        ..Row::new(OptionKindName::Slider, key, label)
    }
}

const EFFECT_INPUTS: [i32; 6] = [0, 1, 2, 3, 19, 20];

fn trigger_mode(key: &str, mode: TriggerMode) -> Row {
    choice(
        key,
        &tr!("When pressed"),
        vec![tr!("Only while held"), tr!("Switches on and off")],
        usize::from(mode.raw() == 1),
    )
    .tip(&tr!(
        "Only while held: the effect lasts as long as the pad is down. Otherwise each press switches it."
    ))
}

fn effect_inputs() -> Vec<String> {
    let mut names: Vec<String> = (1..=4u8).map(|n| Source::Combo(n).shown()).collect();
    names.extend((1..=2u8).map(|n| Source::Wireless(n).shown()));
    names
}

fn effects(o: &EffectsOptions, rows: &mut Vec<Row>) {
    let mut names = effect_inputs();
    let current = match EFFECT_INPUTS.iter().position(|i| *i == o.input) {
        Some(i) => i,
        None => {
            names.push(tr!("Source {number}", number = o.input));
            names.len() - 1
        }
    };
    rows.push(choice("fx.input", &tr!("Applies to"), names, current));
    rows.push(trigger_mode("fx.mode", o.trigger_mode));
    let reverb_off = tr!("Turn the reverb on first.");
    rows.push(heading(&tr!("Reverb")));
    rows.push(switch("reverb.on", &tr!("Reverb"), o.reverb.on));
    rows.push(percent("reverb.mix", &tr!("Amount"), o.reverb.mix).only_if(o.reverb.on, &reverb_off));
    rows.push(
        choice(
            "reverb.size",
            &tr!("Size"),
            (1..=REVERB_SIZES).map(|n| n.to_string()).collect(),
            o.reverb.size,
        )
        .under_test()
        .only_if(o.reverb.on, &reverb_off),
    );
    rows.push(
        cut("reverb.low", &tr!("Low cut"), o.reverb.low_cut, 20.0, 500.0)
            .adv()
            .only_if(o.reverb.on, &reverb_off),
    );
    rows.push(
        cut("reverb.high", &tr!("High cut"), o.reverb.high_cut, 1000.0, 20_000.0)
            .adv()
            .only_if(o.reverb.on, &reverb_off),
    );
    let echo_off = tr!("Turn the echo on first.");
    rows.push(heading(&tr!("Echo")));
    rows.push(switch("echo.on", &tr!("Echo"), o.echo.on));
    rows.push(percent("echo.mix", &tr!("Amount"), o.echo.mix).only_if(o.echo.on, &echo_off));
    rows.push(percent("echo.decay", &tr!("Repeats"), o.echo.decay).only_if(o.echo.on, &echo_off));
    rows.push(percent("echo.delay", &tr!("Delay"), o.echo.delay).adv().only_if(o.echo.on, &echo_off));
    rows.push(
        cut("echo.low", &tr!("Low cut"), o.echo.low_cut, 20.0, 500.0).adv().only_if(o.echo.on, &echo_off),
    );
    rows.push(
        cut("echo.high", &tr!("High cut"), o.echo.high_cut, 1000.0, 20_000.0)
            .adv()
            .only_if(o.echo.on, &echo_off),
    );
    rows.push(heading(&tr!("Pitch")));
    rows.push(switch("pitch.on", &tr!("Pitch shift"), o.pitch_shift.on));
    rows.push(
        Row {
            value: o.pitch_shift.semitones.round(),
            minimum: -12.0,
            maximum: 12.0,
            unit: tr!("semitones"),
            ..Row::new(OptionKindName::Slider, "pitch.semi", &tr!("Change"))
        }
        .only_if(o.pitch_shift.on, &tr!("Turn the pitch shift on first.")),
    );
    rows.push(heading(&tr!("Character")));
    rows.push(switch("mega.on", &tr!("Megaphone"), o.megaphone.on));
    rows.push(
        Row {
            value: (o.megaphone.intensity * 9.0).round(),
            maximum: 9.0,
            display: tr!("{n} of 10", n = (o.megaphone.intensity * 9.0).round() as i32 + 1),
            ..Row::new(OptionKindName::Slider, "mega.level", &tr!("Strength"))
        }
        .only_if(o.megaphone.on, &tr!("Turn the megaphone on first.")),
    );
    let robot_off = tr!("Turn the robot on first.");
    rows.push(switch("robot.on", &tr!("Robot"), o.robot_on));
    rows.push(
        choice(
            "robot.voice",
            &tr!("Robot type"),
            (1..=ROBOT_VOICES).map(|n| tr!("Type {n}", n = n)).collect(),
            o.robot_voice,
        )
        .under_test()
        .only_if(o.robot_on, &robot_off),
    );
    let mut level = Row::new(OptionKindName::Fact, "", &tr!("Robot level"));
    level.display = tr!("{value} %, shown only", value = (o.robot_level * 100.0).round() as i32);
    rows.push(level);
    rows.push(switch("disguise.on", &tr!("Voice disguise"), o.voice_disguise_on));
}

fn mixer_actions() -> Vec<String> {
    vec![tr!("Censor"), tr!("Trash talk"), tr!("Fade"), tr!("Back channel"), tr!("Ducking")]
}

fn seconds() -> String {
    tr!("seconds, short" => "s")
}

fn mixer(o: &MixerOptions, rows: &mut Vec<Row>) {
    let actions = mixer_actions();
    let action = match o.action {
        MixerAction::Other(raw) => usize::try_from(raw).unwrap_or(0).min(actions.len() - 1),
        known => usize::try_from(known.raw()).unwrap_or(0),
    };
    rows.push(choice("mixer.action", &tr!("Action"), actions, action));
    rows.push(trigger_mode("mixer.mode", o.trigger_mode));
    match o.action {
        MixerAction::Censor => {
            rows.push(heading(&tr!("Censor")));
            rows.push(Row {
                value: o.gain_db,
                minimum: -24.0,
                maximum: 0.0,
                step: 0.1,
                decimals: 1,
                unit: "dB".into(),
                ..Row::new(OptionKindName::Slider, "mixer.gain", &tr!("Beep level"))
            });
            rows.push(
                switch("mixer.censor-custom", &tr!("Own sound"), o.censor_custom)
                    .tip(&tr!("Plays a sound of your own instead of the beep. Choose it on the console.")),
            );
            if o.censor_custom {
                let mut fact = Row::new(OptionKindName::Fact, "", &tr!("Sound file"));
                fact.display = o.censor_file_path.rsplit('/').next().unwrap_or_default().to_string();
                rows.push(fact.adv());
            }
        }
        MixerAction::Fade => {
            rows.push(heading(&tr!("Fade")));
            for (key, label, value) in [
                ("mixer.fade-in", tr!("Fade in"), o.fade_in_seconds),
                ("mixer.fade-out", tr!("Fade out"), o.fade_out_seconds),
            ] {
                rows.push(Row {
                    value,
                    maximum: 5.0,
                    step: 0.1,
                    decimals: 1,
                    unit: seconds(),
                    ..Row::new(OptionKindName::Slider, key, &label)
                });
            }
            rows.push(
                switch("mixer.exclude-host", &tr!("Leave the host alone"), o.fade_exclude_host)
                    .tip(&tr!("The host's microphone is left out of the fade, so only the guests fade.")),
            );
        }
        MixerAction::BackChannel => {
            rows.push(heading(&tr!("Back channel")));
            rows.push(note(&tr!("Choose who hears you while the pad is held.")));
            let b = o.back_channel;
            for (key, source, on) in [
                ("back.mic2", Source::Combo(2), b.mic2),
                ("back.mic3", Source::Combo(3), b.mic3),
                ("back.mic4", Source::Combo(4), b.mic4),
                ("back.usb1", Source::Usb1Chat, b.usb1_comms),
                ("back.usb2", Source::Usb2, b.usb2_main),
                ("back.bluetooth", Source::Bluetooth, b.bluetooth),
                ("back.call1", Source::CallMe(1), b.call_me1),
                ("back.call2", Source::CallMe(2), b.call_me2),
                ("back.call3", Source::CallMe(3), b.call_me3),
            ] {
                rows.push(switch(key, &source.shown(), on));
            }
        }
        MixerAction::TrashTalk | MixerAction::Ducking | MixerAction::Other(_) => {
            rows.push(note(&tr!("This action has no setting here.")));
        }
    }
}

fn note_word() -> String {
    tr!("MIDI" => "Note")
}

fn trigger(o: &TriggerOptions, rows: &mut Vec<Row>) {
    let own = tr!("Turn on “{own}” to change this.", own = tr!("Own message"));
    let is_note = o.kind == TriggerType::Note;
    rows.push(heading(&tr!("Message")));
    rows.push(
        switch("midi.custom", &tr!("Own message"), o.custom)
            .tip(&tr!("Off: the console sends its usual message for this pad. On: you choose it.")),
    );
    rows.push(
        choice("midi.kind", &tr!("Sends"), vec![tr!("Control change"), note_word()], usize::from(is_note))
            .only_if(o.custom, &own),
    );
    rows.push(number("midi.channel", &tr!("MIDI" => "Channel"), o.channel, 1, 16).only_if(o.custom, &own));
    rows.push(
        number("midi.control", &if is_note { note_word() } else { tr!("Controller") }, o.control, 0, 127)
            .only_if(o.custom, &own),
    );
    rows.push(number("midi.on", &tr!("Value when pressed"), o.on, 0, 127).only_if(o.custom, &own));
    rows.push(number("midi.off", &tr!("Value when released"), o.off, 0, 127).only_if(o.custom, &own));
    rows.push(heading(&tr!("Behaviour")));
    let send = match o.send {
        TriggerSend::OnPress => 0,
        TriggerSend::OnRelease => 1,
        TriggerSend::OnBoth | TriggerSend::Other(_) => 2,
    };
    rows.push(choice(
        "midi.send",
        &tr!("Sends"),
        vec![tr!("When pressed"), tr!("When released"), tr!("Both")],
        send,
    ));
    rows.push(
        choice(
            "midi.mode",
            &tr!("Pad acts"),
            vec![tr!("Momentary"), tr!("Latching")],
            usize::from(o.mode == TriggerMode::Latching),
        )
        .tip(&tr!("Momentary: on while held. Latching: each press switches between on and off.")),
    );
}

fn call_slots() -> Vec<String> {
    vec![
        tr!("Slot {n}", n = 1),
        tr!("Slot {n}", n = 2),
        tr!("Slot {n}", n = 3),
        tr!("Drop the call"),
        tr!("First free slot"),
    ]
}

fn call(o: &options::CallOptions, rows: &mut Vec<Row>) {
    let mut heading = heading(&tr!("Quick dial"));
    heading.unsure = true;
    rows.push(heading);
    rows.push(number("call.entry", &tr!("Phone book entry"), o.phone_book_entry, 0, 999));
    let slots = call_slots();
    let slot = match o.call_slot {
        CallSlot::Other(raw) => usize::try_from(raw).unwrap_or(0).min(slots.len() - 1),
        known => usize::try_from(known.raw()).unwrap_or(0),
    };
    rows.push(choice("call.slot", &tr!("Uses"), slots, slot));
}

fn sync_groups() -> Vec<String> {
    vec![tr!("Contribution"), tr!("Scene"), tr!("Media"), tr!("Overlay"), tr!("Control")]
}

const SYNC_LETTERS: [&str; 7] = ["A", "B", "C", "D", "E", "F", "G"];

fn sync_parts(action: SyncAction) -> (usize, usize) {
    match action {
        SyncAction::Input(n) => (0, usize::from(n.max(1)) - 1),
        SyncAction::Scene(n) => (1, usize::from(n.max(1)) - 1),
        SyncAction::Media(n) => (2, usize::from(n.max(1)) - 1),
        SyncAction::Overlay(n) => (3, usize::from(n.max(1)) - 1),
        SyncAction::FadeToBlack => (4, 0),
        SyncAction::AutoTransition => (4, 1),
        SyncAction::Cut | SyncAction::Other(_) => (4, 2),
    }
}

fn sync_action(group: usize, which: usize) -> SyncAction {
    let n = (which + 1).min(7) as u8;
    match group {
        0 => SyncAction::Input(n.min(6)),
        1 => SyncAction::Scene(n),
        2 => SyncAction::Media(n),
        3 => SyncAction::Overlay(n),
        _ => match which {
            0 => SyncAction::FadeToBlack,
            1 => SyncAction::AutoTransition,
            _ => SyncAction::Cut,
        },
    }
}

/// The name of one choice of a video pad: "Camera 1", "Scene A", "Fade to black".
fn sync_label(group: usize, which: usize) -> String {
    let letter = SYNC_LETTERS.get(which).copied().unwrap_or("A");
    match group {
        0 => tr!("Camera {number}", number = which + 1),
        1 => tr!("Scene {letter}", letter = letter),
        2 => tr!("Media {letter}", letter = letter),
        3 => tr!("Overlay {letter}", letter = letter),
        _ => match which {
            0 => tr!("Fade to black"),
            1 => tr!("Auto"),
            _ => tr!("video action" => "Cut"),
        },
    }
}

/// The choice with what it does in OBS beside it, while the video pads drive OBS.
fn sync_choice(group: usize, which: usize) -> String {
    let label = sync_label(group, which);
    match crate::api::video_pads::published() {
        Some(setup) => {
            let scenes = crate::api::obs::live().state().scenes;
            let means = crate::api::video_pads::meaning(&setup, &scenes, sync_action(group, which).raw());
            tr!("{label}: {means}", label = label, means = means)
        }
        None => label,
    }
}

fn sync(o: &options::SyncOptions, rows: &mut Vec<Row>) {
    let (group, which) = sync_parts(o.action);
    rows.push(choice("sync.group", &tr!("Does"), sync_groups(), group));
    let count = match group {
        0 => 6,
        1..=3 => 7,
        _ => 3,
    };
    let items = (0..count).map(|n| sync_choice(group, n)).collect();
    rows.push(choice("sync.which", &sync_groups()[group], items, which.min(count - 1)));
}

fn shown(value: &Value) -> String {
    match value {
        Value::Int(v) => v.to_string(),
        Value::Int64(v) => v.to_string(),
        Value::Bool(v) => {
            if *v {
                tr!("on")
            } else {
                tr!("off")
            }
        }
        Value::Double(v) => format!("{v}"),
        Value::String(v) => v.clone(),
        _ => "…".into(),
    }
}

fn not_decoded(unknown: &[Unknown], rows: &mut Vec<Row>) {
    if unknown.is_empty() {
        return;
    }
    rows.push(heading(&tr!("Not decoded")).adv());
    for u in unknown.iter().take(16) {
        let mut fact = Row::new(OptionKindName::Fact, "", &u.name);
        fact.display = shown(&u.value);
        rows.push(fact.adv());
    }
}

/// The rows of pad `index`; empty for a sound pad, whose controls are drawn by the page itself.
pub fn rows_for(tree: &Node, index: i32) -> Vec<Row> {
    let Some(options) = options::options(tree, index) else { return Vec::new() };
    let mut rows = Vec::new();
    match &options {
        PadOptions::Empty | PadOptions::Sound(_) => {}
        PadOptions::Effects(o) => effects(o, &mut rows),
        PadOptions::Mixer(o) => mixer(o, &mut rows),
        PadOptions::Trigger(o) => trigger(o, &mut rows),
        PadOptions::Call(o) => call(o, &mut rows),
        PadOptions::Sync(o) => sync(o, &mut rows),
        PadOptions::Icecast(_) => rows.push(note(&tr!(
            "This pad starts an Icecast stream. OpenStentor does not know its settings yet: change them on the console."
        ))),
        PadOptions::Other { kind, .. } => rows.push(note(&tr!(
            "Pad type {kind} is not known to OpenStentor. Its settings are left as they are.",
            kind = kind
        ))),
    }
    if !matches!(options, PadOptions::Empty) {
        not_decoded(options.unknown(), &mut rows);
    }
    rows
}

fn on(value: f64) -> bool {
    value > 0.5
}

fn index_of(value: f64) -> usize {
    value.max(0.0).round() as usize
}

fn fraction(percent: f64) -> f64 {
    (percent / 100.0).clamp(0.0, 1.0)
}

fn back(pad: &pads::Pad, key: &str, value: f64) -> Option<BackChannel> {
    let mut b = pad.mixer.back_channel;
    let flag = match key {
        "back.mic2" => &mut b.mic2,
        "back.mic3" => &mut b.mic3,
        "back.mic4" => &mut b.mic4,
        "back.usb1" => &mut b.usb1_comms,
        "back.usb2" => &mut b.usb2_main,
        "back.bluetooth" => &mut b.bluetooth,
        "back.call1" => &mut b.call_me1,
        "back.call2" => &mut b.call_me2,
        "back.call3" => &mut b.call_me3,
        _ => return None,
    };
    *flag = on(value);
    Some(b)
}

/// The settings that were never written to a real console: the interface refuses them until the
/// switch "Under test" is on.
pub fn needs_test(key: &str) -> bool {
    matches!(key, "reverb.size" | "robot.voice")
}

/// The write of a knob shown as a whole percent: nothing when the stored value already shows as
/// `percent`, so that writing back what a row shows never moves the console's finer value.
fn percent_write(
    tree: &Node,
    index: i32,
    percent: f64,
    current: impl Fn(&EffectsOptions) -> f64,
    edit: impl Fn(f64) -> EffectsEdit,
) -> Vec<Change> {
    if let Some(PadOptions::Effects(e)) = options::options(tree, index)
        && (current(&e) * 100.0).round() == percent.round()
    {
        return Vec::new();
    }
    options::effects_writes(tree, index, &edit(fraction(percent))).unwrap_or_default()
}

/// The writes that give the setting `key` of pad `index` the value `value`; nothing for a key or a
/// pad that does not fit.
pub fn set_option(tree: &Node, index: i32, key: &str, value: f64) -> Vec<Change> {
    if !value.is_finite() {
        return Vec::new();
    }
    let Some(pad) = pads::find_pad(tree, index) else { return Vec::new() };
    let fx = |edit: EffectsEdit| options::effects_writes(tree, index, &edit).unwrap_or_default();
    let mx = |edit: MixerEdit| options::mixer_writes(&pad, &edit).unwrap_or_default();
    let tr = |edit: TriggerEdit| options::trigger_edit_writes(&pad, &edit).unwrap_or_default();
    let d = EffectsEdit::default();
    let trigger_mode = |v: f64| if on(v) { TriggerMode::Latching } else { TriggerMode::Momentary };
    match key {
        "fx.input" => {
            let raw = EFFECT_INPUTS.get(index_of(value)).copied();
            options::effect_target_writes(&pad, raw, None).unwrap_or_default()
        }
        "fx.mode" => options::effect_target_writes(&pad, None, Some(trigger_mode(value))).unwrap_or_default(),
        "reverb.on" => fx(EffectsEdit { reverb_on: Some(on(value)), ..d }),
        "reverb.mix" => {
            percent_write(tree, index, value, |e| e.reverb.mix, |v| EffectsEdit { reverb_mix: Some(v), ..d })
        }
        "reverb.low" => fx(EffectsEdit { reverb_low_cut: Some(value), ..d }),
        "reverb.high" => fx(EffectsEdit { reverb_high_cut: Some(value), ..d }),
        "echo.on" => fx(EffectsEdit { echo_on: Some(on(value)), ..d }),
        "echo.mix" => {
            percent_write(tree, index, value, |e| e.echo.mix, |v| EffectsEdit { echo_mix: Some(v), ..d })
        }
        "echo.decay" => {
            percent_write(tree, index, value, |e| e.echo.decay, |v| EffectsEdit { echo_decay: Some(v), ..d })
        }
        "echo.delay" => {
            percent_write(tree, index, value, |e| e.echo.delay, |v| EffectsEdit { echo_delay: Some(v), ..d })
        }
        "echo.low" => fx(EffectsEdit { echo_low_cut: Some(value), ..d }),
        "echo.high" => fx(EffectsEdit { echo_high_cut: Some(value), ..d }),
        "pitch.on" => fx(EffectsEdit { pitch_shift_on: Some(on(value)), ..d }),
        "pitch.semi" => fx(EffectsEdit { pitch_shift_semitones: Some(value.round()), ..d }),
        "mega.on" => fx(EffectsEdit { megaphone_on: Some(on(value)), ..d }),
        "mega.level" => {
            let current = match options::options(tree, index) {
                Some(PadOptions::Effects(e)) => (e.megaphone.intensity * 9.0).round(),
                _ => f64::NAN,
            };
            if (current - value.round()).abs() < 0.5 {
                Vec::new()
            } else {
                fx(EffectsEdit { megaphone_intensity: Some(value.round() / 9.0), ..d })
            }
        }
        "robot.on" => fx(EffectsEdit { robot_on: Some(on(value)), ..d }),
        "reverb.size" => fx(EffectsEdit { reverb_size: Some(index_of(value)), ..d }),
        "robot.voice" => fx(EffectsEdit { robot_voice: Some(index_of(value)), ..d }),
        "disguise.on" => fx(EffectsEdit { voice_disguise_on: Some(on(value)), ..d }),
        "mixer.action" => mx(MixerEdit {
            action: Some(MixerAction::from_raw(index_of(value) as i32)),
            ..MixerEdit::default()
        }),
        "mixer.mode" => mx(MixerEdit { trigger_mode: Some(trigger_mode(value)), ..MixerEdit::default() }),
        "mixer.gain" => mx(MixerEdit { gain_db: Some(value), ..MixerEdit::default() }),
        "mixer.censor-custom" => mx(MixerEdit { censor_custom: Some(on(value)), ..MixerEdit::default() }),
        "mixer.fade-in" => mx(MixerEdit { fade_in_seconds: Some(value), ..MixerEdit::default() }),
        "mixer.fade-out" => mx(MixerEdit { fade_out_seconds: Some(value), ..MixerEdit::default() }),
        "mixer.exclude-host" => mx(MixerEdit { fade_exclude_host: Some(on(value)), ..MixerEdit::default() }),
        k if k.starts_with("back.") => back(&pad, k, value)
            .map(|b| mx(MixerEdit { back_channel: Some(b), ..MixerEdit::default() }))
            .unwrap_or_default(),
        "midi.custom" => tr(TriggerEdit { custom: Some(on(value)), ..TriggerEdit::default() }),
        "midi.kind" => tr(TriggerEdit {
            kind: Some(if on(value) { TriggerType::Note } else { TriggerType::ControlChange }),
            ..TriggerEdit::default()
        }),
        "midi.channel" => tr(TriggerEdit { channel: Some(value.round() as i32), ..TriggerEdit::default() }),
        "midi.control" => tr(TriggerEdit { control: Some(value.round() as i32), ..TriggerEdit::default() }),
        "midi.on" => tr(TriggerEdit { on: Some(value.round() as i32), ..TriggerEdit::default() }),
        "midi.off" => tr(TriggerEdit { off: Some(value.round() as i32), ..TriggerEdit::default() }),
        "midi.send" => tr(TriggerEdit {
            send: Some(match index_of(value) {
                0 => TriggerSend::OnPress,
                1 => TriggerSend::OnRelease,
                _ => TriggerSend::OnBoth,
            }),
            ..TriggerEdit::default()
        }),
        "midi.mode" => tr(TriggerEdit { mode: Some(trigger_mode(value)), ..TriggerEdit::default() }),
        "call.entry" => options::call_writes(&pad, Some(value.round() as i32), None).unwrap_or_default(),
        "call.slot" => options::call_writes(&pad, None, Some(CallSlot::from_raw(index_of(value) as i32)))
            .unwrap_or_default(),
        "sync.group" => {
            let (_, which) = sync_parts(SyncAction::from_raw(pad.rcv_sync_pad_type));
            options::sync_writes(&pad, sync_action(index_of(value), which)).unwrap_or_default()
        }
        "sync.which" => {
            let (group, _) = sync_parts(SyncAction::from_raw(pad.rcv_sync_pad_type));
            options::sync_writes(&pad, sync_action(group, index_of(value))).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// What a pad of type `old` loses when it becomes a pad of another type, in plain words.
pub fn loss_text(old: PadType, has_file: bool) -> String {
    let loss = match old {
        PadType::Sound if has_file => {
            tr!("The pad keeps its name and colour but loses its sound, trim and fades, play mode and gain.")
        }
        PadType::Sound => tr!("The pad keeps its name and colour but loses its play mode and gain."),
        PadType::Effect => tr!("The pad keeps its name and colour but loses its effect settings."),
        PadType::Mixer => tr!("The pad keeps its name and colour but loses its mixer action and settings."),
        PadType::Trigger => tr!("The pad keeps its name and colour but loses its MIDI message."),
        PadType::Video => tr!("The pad keeps its name and colour but loses its video action."),
        PadType::Other(CALL_TYPE) => {
            tr!("The pad keeps its name and colour but loses its contact and call slot.")
        }
        PadType::Other(_) | PadType::Empty => {
            tr!("The pad keeps its name and colour but loses its settings.")
        }
    };
    let kept = if has_file {
        format!(" {}", tr!("Its sound is copied to this computer first."))
    } else {
        String::new()
    };
    format!("{loss}{kept} {}", tr!("Undo brings them back."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn typed_pads(tree: &Node) -> Vec<(i32, PadType)> {
        pads::pads(tree).into_iter().filter(|p| p.kind != PadType::Empty).map(|p| (p.index, p.kind)).collect()
    }

    #[test]
    fn writing_back_what_a_row_shows_changes_nothing() {
        let tree = tree();
        for (index, kind) in typed_pads(&tree) {
            for row in rows_for(&tree, index) {
                if row.key.is_empty() || matches!(row.kind, OptionKindName::Fact) {
                    continue;
                }
                let writes = set_option(&tree, index, &row.key, row.value);
                assert!(writes.is_empty(), "pad {index} {kind:?} {}: {writes:?}", row.key);
            }
        }
    }

    #[test]
    fn every_non_sound_type_has_rows() {
        let tree = tree();
        for (index, kind) in typed_pads(&tree) {
            if kind != PadType::Sound {
                assert!(!rows_for(&tree, index).is_empty(), "pad {index} {kind:?}");
            }
        }
    }

    #[test]
    fn cuts_are_shown_in_hertz() {
        let row = cut("x", "Low cut", unsquare(233.0, 20.0, 500.0), 20.0, 500.0);
        assert_eq!(row.display, "233 Hz");
        assert_eq!(hertz(3111.0), "3.1 kHz");
    }

    #[test]
    fn sync_actions_round_trip_through_group_and_number() {
        for raw in 0..=29 {
            let action = SyncAction::from_raw(raw);
            let (group, which) = sync_parts(action);
            assert_eq!(sync_action(group, which), action, "{raw}");
        }
    }

    #[test]
    fn a_mixer_action_change_is_one_property() {
        let tree = tree();
        let Some((index, _)) = typed_pads(&tree).into_iter().find(|(_, k)| *k == PadType::Mixer) else {
            return;
        };
        let writes = set_option(&tree, index, "mixer.action", 2.0);
        assert!(
            writes
                .iter()
                .all(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "padMixerMode"))
        );
    }

    #[test]
    fn unknown_keys_and_numbers_write_nothing() {
        let tree = tree();
        assert!(set_option(&tree, 0, "nothing", 1.0).is_empty());
        assert!(set_option(&tree, 0, "reverb.on", f64::NAN).is_empty());
        assert!(set_option(&tree, 63, "reverb.on", 1.0).is_empty());
    }

    fn effect_pad(tree: &Node) -> i32 {
        typed_pads(tree).into_iter().find(|(_, k)| *k == PadType::Effect).map(|(i, _)| i).expect("effect pad")
    }

    #[test]
    fn the_reverb_size_and_the_robot_voice_are_locked_rows_in_simple_mode() {
        let tree = tree();
        let index = effect_pad(&tree);
        let rows = rows_for(&tree, index);
        let find = |key: &str| rows.iter().find(|r| r.key == key).expect("row");
        let (size, voice) = (find("reverb.size"), find("robot.voice"));
        assert!(size.test && !size.advanced && size.choices.len() == REVERB_SIZES);
        assert!(voice.test && !voice.advanced && voice.choices.len() == ROBOT_VOICES);
        assert!(rows.iter().filter(|r| r.test).count() == 2);
        assert!(rows.iter().all(|r| r.test == needs_test(&r.key)));
    }

    #[test]
    fn choosing_a_size_or_a_voice_writes_one_property_each() {
        let tree = tree();
        let index = effect_pad(&tree);
        let rows = rows_for(&tree, index);
        let current = |key: &str| rows.iter().find(|r| r.key == key).expect("row").value as usize;
        let written = |key: &str, to: usize| {
            set_option(&tree, index, key, to as f64)
                .into_iter()
                .filter_map(|c| match c {
                    Change::PropertyChanged { name, value, .. } => Some((name, value)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let size = (current("reverb.size") + 1) % REVERB_SIZES;
        let voice = (current("robot.voice") + 1) % ROBOT_VOICES;
        assert_eq!(
            written("reverb.size", size),
            vec![("reverbModel".to_string(), Value::Double(options::reverb_model(size)))]
        );
        assert_eq!(
            written("robot.voice", voice),
            vec![("robotMix".to_string(), Value::Double(options::robot_mix(voice)))]
        );
        assert!(written("reverb.size", current("reverb.size")).is_empty());
    }

    #[test]
    fn the_robot_level_is_shown_and_the_editor_never_changes_it() {
        let tree = tree();
        let index = effect_pad(&tree);
        let rows = rows_for(&tree, index);
        let level = rows.iter().find(|r| r.label == "Robot level").expect("robot level");
        assert_eq!(level.kind, OptionKindName::Fact);
        assert!(level.key.is_empty() && level.display.contains('%'));
        for key in ["robot.level", "robot.mix", "robotLevel"] {
            assert!(set_option(&tree, index, key, 1.0).is_empty(), "{key}");
        }
        assert!(!rows.iter().any(|r| r.label == "robotLevel"));
    }

    #[test]
    fn losses_are_described_per_type() {
        assert!(loss_text(PadType::Sound, true).contains("sound"));
        assert!(loss_text(PadType::Trigger, false).contains("MIDI"));
    }
}
