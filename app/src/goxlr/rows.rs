//! The lines of the tabs of the GoXLR, and the command each of them sends.

use openstentor_goxlr::model::Files;
use openstentor_goxlr::types::*;
use openstentor_goxlr::{Command, Mixer, range};
use openstentor_i18n::tr;
use slint::SharedString;

use super::view::{self, channel_name, percent};
use crate::mixer::rows::{
    CHOICE, Change, KEY, LOAD, SAMPLE, SAVE_AS, SEGMENTS, advanced, heading, list, position, row, slider,
    switch,
};
#[cfg(test)]
use crate::mixer::rows::{HEADING, SLIDER, SWITCH};
use crate::{RouteCell, SettingRow};

pub fn output_name(output: OutputDevice) -> String {
    use OutputDevice as O;
    match output {
        O::Headphones => tr!("GoXLR output" => "Headphones"),
        O::BroadcastMix => tr!("GoXLR output" => "Stream"),
        O::ChatMic => tr!("GoXLR output" => "Voice chat"),
        O::Sampler => tr!("GoXLR output" => "Sampler"),
        O::LineOut => tr!("GoXLR output" => "Line out"),
        O::StreamMix2 => tr!("GoXLR output" => "Stream 2"),
        O::Unknown => tr!("GoXLR output" => "Unknown"),
    }
}

fn input_name(input: InputDevice) -> String {
    use InputDevice as I;
    channel_name(match input {
        I::Microphone => ChannelName::Mic,
        I::Chat => ChannelName::Chat,
        I::Music => ChannelName::Music,
        I::Game => ChannelName::Game,
        I::Console => ChannelName::Console,
        I::LineIn => ChannelName::LineIn,
        I::System => ChannelName::System,
        I::Samples => ChannelName::Sample,
        I::Unknown => ChannelName::Unknown,
    })
}

fn function_name(function: MuteFunction) -> String {
    match function {
        MuteFunction::All => tr!("Everything"),
        other => view::mute_target(other),
    }
}

fn channels_list() -> Vec<String> {
    ChannelName::ALL.iter().map(|c| channel_name(*c)).collect()
}

fn functions_list() -> Vec<String> {
    MuteFunction::ALL.iter().map(|f| function_name(*f)).collect()
}

/// The volume of every channel, what each fader holds and what each mute key cuts.
pub fn channels(mixer: &Mixer) -> Vec<SettingRow> {
    let mut rows = vec![heading(tr!("Volumes"))];
    for channel in ChannelName::ALL {
        let value = percent(mixer.volume(*channel)) as f32;
        let key = format!("volume.{}", channel.as_str());
        rows.push(slider(key, channel_name(*channel), value, (0.0, 100.0), "%"));
    }
    rows.push(heading(tr!("Faders")));
    for name in FaderName::ALL {
        let fader = mixer.fader_status.get(name).cloned().unwrap_or_default();
        let letter = name.as_str();
        rows.push(list(
            CHOICE,
            format!("fader.{letter}"),
            tr!("Channel of fader {fader}", fader = letter),
            channels_list(),
            position(ChannelName::ALL, fader.channel),
        ));
        rows.push(list(
            CHOICE,
            format!("function.{letter}"),
            tr!("Mute key of fader {fader} cuts", fader = letter),
            functions_list(),
            position(MuteFunction::ALL, fader.mute_type),
        ));
    }
    rows.push(heading(tr!("Cough key")));
    rows.push(list(
        CHOICE,
        "cough.function",
        tr!("The cough key cuts"),
        functions_list(),
        position(MuteFunction::ALL, mixer.cough_button.mute_type),
    ));
    rows.push(list(
        SEGMENTS,
        "cough.mode",
        tr!("The cough key mutes"),
        vec![tr!("While held"), tr!("Until pressed again")],
        Some(usize::from(mixer.cough_button.is_toggle)),
    ));
    rows
}

/// What the headphones play, then the two mixes of each channel.
pub fn monitor(mixer: &Mixer) -> Vec<SettingRow> {
    let outputs: Vec<OutputDevice> =
        shown_outputs(mixer).into_iter().filter(|o| *o != OutputDevice::StreamMix2).collect();
    let mut rows = vec![list(
        CHOICE,
        "monitor",
        tr!("Heard in the headphones"),
        outputs.iter().map(|o| output_name(*o)).collect(),
        position(&outputs, mixer.levels.output_monitor),
    )];
    if !mixer.levels.submix_supported {
        return rows;
    }
    rows.push(advanced(heading(tr!("Submixes"))));
    rows.push(advanced(switch("submix.on", tr!("Two mixes of each channel"), mixer.levels.submix.is_some())));
    let Some(submix) = &mixer.levels.submix else { return rows };
    for channel in ChannelName::ALL {
        let Some(mix) = submix.inputs.get(channel) else { continue };
        let name = channel.as_str();
        rows.push(advanced(slider(
            format!("submix.{name}"),
            tr!("{channel} in mix B", channel = channel_name(*channel)),
            percent(mix.volume) as f32,
            (0.0, 100.0),
            "%",
        )));
        rows.push(advanced(switch(
            format!("link.{name}"),
            tr!("{channel} in mix B follows its volume", channel = channel_name(*channel)),
            mix.linked,
        )));
    }
    for output in shown_outputs(mixer) {
        let Some(mix) = submix.outputs.get(&output) else { continue };
        rows.push(advanced(list(
            SEGMENTS,
            format!("mix.{}", output.as_str()),
            tr!("Mix played by {output}", output = output_name(output)),
            vec!["A".into(), "B".into()],
            position(Mix::ALL, *mix),
        )));
    }
    rows
}

fn shown_outputs(mixer: &Mixer) -> Vec<OutputDevice> {
    OutputDevice::ALL
        .iter()
        .copied()
        .filter(|o| mixer.router.values().any(|outputs| outputs.contains_key(o)))
        .collect()
}

/// The routing as a table: the names of the inputs and of the outputs, then a cell for each pair,
/// line by line.
pub fn routing(mixer: &Mixer) -> (Vec<SharedString>, Vec<SharedString>, Vec<RouteCell>) {
    let outputs = shown_outputs(mixer);
    let cells = InputDevice::ALL
        .iter()
        .flat_map(|input| {
            outputs.iter().map(move |output| RouteCell {
                on: mixer.routed(*input, *output),
                possible: !(*input == InputDevice::Chat && *output == OutputDevice::ChatMic),
                label: tr!("{input} to {output}", input = input_name(*input), output = output_name(*output))
                    .into(),
            })
        })
        .collect();
    let inputs = InputDevice::ALL.iter().map(|i| input_name(*i).into()).collect();
    (inputs, outputs.iter().map(|o| output_name(*o).into()).collect(), cells)
}

/// The command of a cell of the routing table.
pub fn route(mixer: &Mixer, input: usize, output: usize, on: bool) -> Option<Command> {
    let input = InputDevice::ALL.get(input)?;
    let output = *shown_outputs(mixer).get(output)?;
    Some(Command::SetRouter(*input, output, on))
}

const EQ_NAMES: [&str; 10] =
    ["31 Hz", "63 Hz", "125 Hz", "250 Hz", "500 Hz", "1 kHz", "2 kHz", "4 kHz", "8 kHz", "16 kHz"];
const MINI_EQ_NAMES: [&str; 6] = ["90 Hz", "250 Hz", "500 Hz", "1 kHz", "3 kHz", "8 kHz"];

fn steps<T: Copy>(all: &[T], text: impl Fn(T) -> String) -> Vec<String> {
    all.iter().map(|v| text(*v)).collect()
}

fn milliseconds(amount: Option<f32>) -> String {
    format!("{} ms", amount.unwrap_or_default())
}

fn bounds<T: Into<f32> + Copy>(range: &std::ops::RangeInclusive<T>) -> (f32, f32) {
    ((*range.start()).into(), (*range.end()).into())
}

fn equaliser(mixer: &Mixer, rows: &mut Vec<SettingRow>) {
    let mic = &mixer.mic_status;
    let gain_range = bounds(&range::EQ_GAIN);
    let mut band = |i: usize, name: &str, gain: i8, frequency: f32, range: (f32, f32), step: f32| {
        rows.push(slider(format!("eq.{i}"), name.to_string(), gain.into(), gain_range, "dB"));
        let label = tr!("Frequency of the {band} band", band = name);
        let line = slider(format!("eqf.{i}"), label, frequency, range, "Hz");
        rows.push(advanced(SettingRow { step, ..line }));
    };
    if mixer.device_type() == DeviceType::Mini {
        for (i, (which, name)) in MiniEqFrequencies::ALL.iter().zip(MINI_EQ_NAMES).enumerate() {
            let eq = &mic.equaliser_mini;
            let gain = eq.gain.get(which).copied().unwrap_or_default();
            let frequency = eq.frequency.get(which).copied().unwrap_or_default();
            let range = range::mini_eq_frequency(*which);
            band(i, name, gain, frequency, bounds(&range), 1.0);
        }
    } else {
        for (i, (which, name)) in EqFrequencies::ALL.iter().zip(EQ_NAMES).enumerate() {
            let gain = mic.equaliser.gain.get(which).copied().unwrap_or_default();
            let frequency = mic.equaliser.frequency.get(which).copied().unwrap_or_default();
            let (range, step) = range::eq_frequency(*which);
            band(i, name, gain, frequency, bounds(&range), step);
        }
    }
}

/// The microphone and its processing.
pub fn microphone(mixer: &Mixer) -> Vec<SettingRow> {
    let mic = &mixer.mic_status;
    let gain = mic.mic_gains.get(&mic.mic_type).copied().unwrap_or_default();
    let mut rows = vec![
        heading(tr!("Microphone")),
        list(
            SEGMENTS,
            "mic.type",
            tr!("Type"),
            vec![tr!("Dynamic"), tr!("Condenser"), tr!("3.5 mm jack")],
            position(MicrophoneType::ALL, mic.mic_type),
        ),
        slider("mic.gain", tr!("Gain"), gain.into(), bounds(&range::MIC_GAIN), "dB"),
        heading(tr!("Noise gate")),
        switch("gate.on", tr!("Noise gate"), mic.noise_gate.enabled),
        slider(
            "gate.threshold",
            tr!("Gate threshold"),
            mic.noise_gate.threshold.into(),
            bounds(&range::GATE_THRESHOLD),
            "dB",
        ),
        slider(
            "gate.attenuation",
            tr!("Gate attenuation"),
            mic.noise_gate.attenuation.into(),
            bounds(&range::GATE_ATTENUATION),
            "%",
        ),
        advanced(list(
            CHOICE,
            "gate.attack",
            tr!("Gate attack"),
            steps(GateTimes::ALL, |t| milliseconds(t.amount())),
            position(GateTimes::ALL, mic.noise_gate.attack),
        )),
        advanced(list(
            CHOICE,
            "gate.release",
            tr!("Gate release"),
            steps(GateTimes::ALL, |t| milliseconds(t.amount())),
            position(GateTimes::ALL, mic.noise_gate.release),
        )),
        heading(tr!("Compressor")),
        slider(
            "comp.threshold",
            tr!("Compressor threshold"),
            mic.compressor.threshold.into(),
            bounds(&range::COMPRESSOR_THRESHOLD),
            "dB",
        ),
        list(
            CHOICE,
            "comp.ratio",
            tr!("Ratio"),
            steps(CompressorRatio::ALL, |r| format!("{}:1", r.amount().unwrap_or_default())),
            position(CompressorRatio::ALL, mic.compressor.ratio),
        ),
        slider(
            "comp.makeup",
            tr!("Make-up gain"),
            mic.compressor.makeup_gain.into(),
            bounds(&range::COMPRESSOR_MAKEUP_GAIN),
            "dB",
        ),
        advanced(list(
            CHOICE,
            "comp.attack",
            tr!("Compressor attack"),
            steps(CompressorAttackTime::ALL, |t| milliseconds(t.amount())),
            position(CompressorAttackTime::ALL, mic.compressor.attack),
        )),
        advanced(list(
            CHOICE,
            "comp.release",
            tr!("Compressor release"),
            steps(CompressorReleaseTime::ALL, |t| milliseconds(t.amount())),
            position(CompressorReleaseTime::ALL, mic.compressor.release),
        )),
        heading(tr!("Equaliser")),
    ];
    equaliser(mixer, &mut rows);
    rows.push(heading(tr!("Voice")));
    rows.push(slider("deess", tr!("De-esser"), mixer.levels.deess.into(), bounds(&range::DEESSER), "%"));
    rows.push(slider(
        "bleep",
        tr!("Bleep level"),
        mixer.levels.bleep.into(),
        bounds(&range::BLEEP_LEVEL),
        "dB",
    ));
    rows
}

/// FX and its presets, the three voices and the four amounts. Nothing for a Mini.
pub fn effects(mixer: &Mixer) -> Vec<SettingRow> {
    let Some(effects) = &mixer.effects else { return Vec::new() };
    let [fx, megaphone, robot, tune] = view::effects_on(mixer);
    let presets = EffectBankPresets::ALL
        .iter()
        .enumerate()
        .map(|(i, preset)| {
            let name = effects.preset_names.get(preset).map(String::as_str).unwrap_or_default();
            format!("{}. {name}", i + 1)
        })
        .collect();
    let mut rows = vec![
        switch("fx.on", tr!("Effects"), fx),
        list(
            CHOICE,
            "fx.preset",
            tr!("Preset"),
            presets,
            position(EffectBankPresets::ALL, effects.active_preset),
        ),
        heading(tr!("Voice")),
        switch("fx.megaphone", tr!("Megaphone"), megaphone),
        switch("fx.robot", tr!("Robot"), robot),
        switch("fx.tune", tr!("Hard tune"), tune),
        heading(tr!("Amounts")),
    ];
    let names = [tr!("Pitch"), tr!("Gender"), tr!("Reverb"), tr!("Echo")];
    for (which, name) in names.into_iter().enumerate() {
        let Some((amount, range)) = view::encoder(mixer, which) else { continue };
        let unit = if which < 2 { "" } else { "%" };
        let bounds = (*range.start() as f32, *range.end() as f32);
        rows.push(slider(format!("fx.amount{which}"), name, amount as f32, bounds, unit));
    }
    rows
}

fn pad_name(pad: SampleButtons) -> String {
    match pad {
        SampleButtons::TopLeft => tr!("Top left"),
        SampleButtons::TopRight => tr!("Top right"),
        SampleButtons::BottomLeft => tr!("Bottom left"),
        SampleButtons::BottomRight => tr!("Bottom right"),
        SampleButtons::Unknown => String::new(),
    }
}

/// The bank in use and its four keys. Nothing for a Mini.
pub fn sampler(mixer: &Mixer) -> Vec<SettingRow> {
    let Some(sampler) = &mixer.sampler else { return Vec::new() };
    let mut rows = vec![list(
        SEGMENTS,
        "bank",
        tr!("Sample bank"),
        SampleBank::ALL.iter().map(|b| b.as_str().to_string()).collect(),
        position(SampleBank::ALL, sampler.active_bank),
    )];
    let bank = sampler.banks.get(&sampler.active_bank);
    for (i, pad) in SampleButtons::ALL.iter().enumerate() {
        let held = bank.and_then(|b| b.get(pad)).cloned().unwrap_or_default();
        let names: Vec<&str> = held.samples.iter().map(|s| s.name.trim_end_matches(".wav")).collect();
        rows.push(SettingRow {
            note: names.join(", ").into(),
            checked: held.is_playing,
            ..row(SAMPLE, format!("sample.{i}"), pad_name(*pad))
        });
    }
    rows
}

/// The profile and the microphone profile in use, with those the daemon keeps.
pub fn profiles(mixer: &Mixer, files: &Files) -> Vec<SettingRow> {
    let load = |key: &str, label: String, names: &[String], used: &str| {
        let current = names.iter().position(|n| n == used);
        SettingRow { note: used.into(), ..list(LOAD, key, label, names.to_vec(), current) }
    };
    vec![
        heading(tr!("Profile")),
        load("profile.load", tr!("Profile in use"), &files.profiles, &mixer.profile_name),
        row(KEY, "profile.save", tr!("Save the profile")),
        row(SAVE_AS, "profile.saveas", tr!("Name of a new profile")),
        heading(tr!("Microphone profile")),
        load(
            "micprofile.load",
            tr!("Microphone profile in use"),
            &files.mic_profiles,
            &mixer.mic_profile_name,
        ),
        row(KEY, "micprofile.save", tr!("Save the microphone profile")),
        row(SAVE_AS, "micprofile.saveas", tr!("Name of a new microphone profile")),
    ]
}

fn whole<T: TryFrom<i32>>(value: f32) -> Option<T> {
    T::try_from(value.round() as i32).ok()
}

/// A volume in percent as the daemon counts it.
fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 100.0) * 2.55).round() as u8
}

/// The command that does on the mixer what was done on the line `key`.
pub fn command(mixer: &Mixer, files: &Files, key: &str, change: &Change) -> Option<Command> {
    use Change::{Chosen, Moved, Named, Pressed, Switched};
    use Command as C;
    let (group, rest) = key.split_once('.').unwrap_or((key, ""));
    let channel = || Some(ChannelName::from_name(rest)).filter(|c| *c != ChannelName::Unknown);
    let fader = || Some(FaderName::from_name(rest)).filter(|f| *f != FaderName::Unknown);
    let kind = mixer.mic_status.mic_type;
    Some(match (group, change) {
        ("volume", Moved(v)) => C::SetVolume(channel()?, byte(*v)),
        ("fader", Chosen(i)) => C::SetFader(fader()?, *ChannelName::ALL.get(*i)?),
        ("function", Chosen(i)) => C::SetFaderMuteFunction(fader()?, *MuteFunction::ALL.get(*i)?),
        ("cough", Chosen(i)) if rest == "function" => C::SetCoughMuteFunction(*MuteFunction::ALL.get(*i)?),
        ("cough", Chosen(i)) => C::SetCoughIsHold(*i == 0),
        ("monitor", Chosen(i)) => {
            let outputs = shown_outputs(mixer);
            let playable = outputs.iter().filter(|o| **o != OutputDevice::StreamMix2);
            C::SetMonitorMix(*playable.copied().collect::<Vec<_>>().get(*i)?)
        }
        ("submix", Switched(on)) => C::SetSubMixEnabled(*on),
        ("submix", Moved(v)) => C::SetSubMixVolume(channel()?, byte(*v)),
        ("link", Switched(on)) => C::SetSubMixLinked(channel()?, *on),
        ("mix", Chosen(i)) => C::SetSubMixOutputMix(OutputDevice::from_name(rest), *Mix::ALL.get(*i)?),
        ("mic", Chosen(i)) => C::SetMicrophoneType(*MicrophoneType::ALL.get(*i)?),
        ("mic", Moved(v)) => C::SetMicrophoneGain(kind, whole(*v)?),
        ("gate", Switched(on)) => C::SetGateActive(*on),
        ("gate", Moved(v)) if rest == "threshold" => C::SetGateThreshold(whole(*v)?),
        ("gate", Moved(v)) => C::SetGateAttenuation(whole(*v)?),
        ("gate", Chosen(i)) if rest == "attack" => C::SetGateAttack(*GateTimes::ALL.get(*i)?),
        ("gate", Chosen(i)) => C::SetGateRelease(*GateTimes::ALL.get(*i)?),
        ("comp", Moved(v)) if rest == "threshold" => C::SetCompressorThreshold(whole(*v)?),
        ("comp", Moved(v)) => C::SetCompressorMakeupGain(whole(*v)?),
        ("comp", Chosen(i)) if rest == "ratio" => C::SetCompressorRatio(*CompressorRatio::ALL.get(*i)?),
        ("comp", Chosen(i)) if rest == "attack" => {
            C::SetCompressorAttack(*CompressorAttackTime::ALL.get(*i)?)
        }
        ("comp", Chosen(i)) => C::SetCompressorReleaseTime(*CompressorReleaseTime::ALL.get(*i)?),
        ("eq", Moved(v)) if mixer.device_type() == DeviceType::Mini => {
            C::SetEqMiniGain(*MiniEqFrequencies::ALL.get(rest.parse::<usize>().ok()?)?, whole(*v)?)
        }
        ("eq", Moved(v)) => C::SetEqGain(*EqFrequencies::ALL.get(rest.parse::<usize>().ok()?)?, whole(*v)?),
        ("eqf", Moved(v)) if mixer.device_type() == DeviceType::Mini => {
            C::SetEqMiniFreq(*MiniEqFrequencies::ALL.get(rest.parse::<usize>().ok()?)?, v.round())
        }
        ("eqf", Moved(v)) => {
            let band = *EqFrequencies::ALL.get(rest.parse::<usize>().ok()?)?;
            let (_, step) = range::eq_frequency(band);
            C::SetEqFreq(band, (v / step).round() * step)
        }
        ("deess", Moved(v)) => C::SetDeeser(whole(*v)?),
        ("bleep", Moved(v)) => C::SetSwearButtonVolume(whole(*v)?),
        ("fx", Switched(on)) => match rest {
            "on" => C::SetFXEnabled(*on),
            "megaphone" => C::SetMegaphoneEnabled(*on),
            "robot" => C::SetRobotEnabled(*on),
            _ => C::SetHardTuneEnabled(*on),
        },
        ("fx", Chosen(i)) => C::SetActiveEffectPreset(*EffectBankPresets::ALL.get(*i)?),
        ("fx", Moved(v)) => match rest {
            "amount0" => C::SetPitchAmount(whole(*v)?),
            "amount1" => C::SetGenderAmount(whole(*v)?),
            "amount2" => C::SetReverbAmount(whole(*v)?),
            _ => C::SetEchoAmount(whole(*v)?),
        },
        ("bank", Chosen(i)) => C::SetActiveSamplerBank(*SampleBank::ALL.get(*i)?),
        ("sample", Pressed(which)) => {
            let bank = mixer.sampler.as_ref()?.active_bank;
            let pad = *SampleButtons::ALL.get(rest.parse::<usize>().ok()?)?;
            match which {
                0 => C::PlayNextSample(bank, pad),
                _ => C::StopSamplePlayback(bank, pad),
            }
        }
        ("profile", Chosen(i)) => C::LoadProfile(files.profiles.get(*i)?.clone(), true),
        ("profile", Pressed(_)) => C::SaveProfile(),
        ("profile", Named(name)) => C::SaveProfileAs(named(name)?),
        ("micprofile", Chosen(i)) => C::LoadMicProfile(files.mic_profiles.get(*i)?.clone(), true),
        ("micprofile", Pressed(_)) => C::SaveMicProfile(),
        ("micprofile", Named(name)) => C::SaveMicProfileAs(named(name)?),
        _ => return None,
    })
}

fn named(name: &str) -> Option<String> {
    Some(name.trim().to_string()).filter(|n| !n.is_empty())
}

#[cfg(test)]
mod tests {
    use openstentor_goxlr::{Fixture, Status};

    use super::*;

    fn mixer(fixture: Fixture, serial: &str) -> Mixer {
        let raw = fixture.status().expect("fixture");
        Status::from_value(&raw).mixer(serial).expect("mixer").clone()
    }

    fn line<'a>(rows: &'a [SettingRow], key: &str) -> &'a SettingRow {
        rows.iter().find(|r| r.key == key).unwrap_or_else(|| panic!("no line {key}"))
    }

    #[test]
    fn every_line_that_can_be_moved_sends_a_command() {
        for (fixture, serial) in [(Fixture::Full, "S000000000001"), (Fixture::Mini, "S000000000002")] {
            let mixer = mixer(fixture, serial);
            let files = Files {
                profiles: vec!["Default".into()],
                mic_profiles: vec!["Default".into()],
                ..Files::default()
            };
            let rows = [
                channels(&mixer),
                monitor(&mixer),
                microphone(&mixer),
                effects(&mixer),
                sampler(&mixer),
                profiles(&mixer, &files),
            ]
            .concat();
            for row in rows.iter().filter(|r| r.kind != HEADING) {
                let change = match row.kind {
                    SLIDER => Change::Moved(row.value),
                    SWITCH => Change::Switched(!row.checked),
                    SAMPLE | KEY => Change::Pressed(0),
                    SAVE_AS => Change::Named("Podcast".into()),
                    _ => Change::Chosen(0),
                };
                assert!(command(&mixer, &files, &row.key, &change).is_some(), "{}", row.key);
            }
        }
    }

    #[test]
    fn the_equaliser_has_ten_bands_on_the_goxlr_and_six_on_the_mini() {
        let bands = |rows: &[SettingRow]| rows.iter().filter(|r| r.key.starts_with("eq.")).count();
        assert_eq!(bands(&microphone(&mixer(Fixture::Full, "S000000000001"))), 10);
        assert_eq!(bands(&microphone(&mixer(Fixture::Mini, "S000000000002"))), 6);
    }

    #[test]
    fn lines_show_what_the_mixer_holds() {
        let full = mixer(Fixture::Full, "S000000000001");
        let rows = channels(&full);
        assert_eq!(line(&rows, "volume.Music").value, 63.0);
        assert_eq!(line(&rows, "fader.B").current, 7);
        assert_eq!(line(&microphone(&full), "mic.gain").value, 45.0);
        let music = Change::Moved(50.0);
        let sent = command(&full, &Files::default(), "volume.Music", &music);
        assert_eq!(sent, Some(Command::SetVolume(ChannelName::Music, 128)));
    }

    #[test]
    fn the_chat_cannot_be_sent_back_to_the_voice_chat() {
        let full = mixer(Fixture::Full, "S000000000001");
        let (inputs, outputs, cells) = routing(&full);
        assert_eq!(cells.len(), inputs.len() * outputs.len());
        assert_eq!(cells.iter().filter(|c| !c.possible).count(), 1);
    }
}
