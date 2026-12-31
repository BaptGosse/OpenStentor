//! What the page shows of a mixer, and the command each gesture on it sends.

use openstentor_goxlr::types::*;
use openstentor_goxlr::{Command, Mixer, range};
use openstentor_i18n::tr;
use serde_json::Value;
use slint::{Color, SharedString};

use crate::{GoxlrDial, GoxlrFader, GoxlrKey, GoxlrMute, GoxlrSample};

/// The lighting the daemon reports for one mixer.
#[derive(Clone, Copy)]
pub struct Lighting<'a>(pub Option<&'a Value>);

impl Lighting<'_> {
    fn hex(self, path: &str) -> Option<Color> {
        let text = self.0?.pointer(path)?.as_str()?;
        let value = u32::from_str_radix(text, 16).ok().filter(|v| *v != 0 && text.len() == 6)?;
        let [_, r, g, b] = value.to_be_bytes();
        Some(Color::from_rgb_u8(r, g, b))
    }

    fn fader(self, fader: FaderName) -> Option<Color> {
        self.hex(&format!("/faders/{}/colours/colour_one", fader.as_str()))
    }

    fn button(self, button: Button) -> Option<Color> {
        self.hex(&format!("/buttons/{}/colours/colour_one", button.as_str()))
    }

    fn encoder(self, name: &str) -> Option<Color> {
        self.hex(&format!("/encoders/{name}/colour_one"))
    }
}

pub fn channel_name(channel: ChannelName) -> String {
    use ChannelName as C;
    match channel {
        C::Mic => tr!("GoXLR channel" => "Mic"),
        C::LineIn => tr!("GoXLR channel" => "Line in"),
        C::Console => tr!("GoXLR channel" => "Console"),
        C::System => tr!("GoXLR channel" => "System"),
        C::Game => tr!("GoXLR channel" => "Game"),
        C::Chat => tr!("GoXLR channel" => "Chat"),
        C::Sample => tr!("GoXLR channel" => "Sample"),
        C::Music => tr!("GoXLR channel" => "Music"),
        C::Headphones => tr!("GoXLR channel" => "Headphones"),
        C::MicMonitor => tr!("GoXLR channel" => "Mic monitor"),
        C::LineOut => tr!("GoXLR channel" => "Line out"),
        C::Unknown => tr!("GoXLR channel" => "Unknown"),
    }
}

/// The output a mute cuts, empty when it cuts everything.
pub fn mute_target(function: MuteFunction) -> String {
    use MuteFunction as F;
    match function {
        F::All | F::Unknown => String::new(),
        F::ToStream => tr!("GoXLR output" => "Stream"),
        F::ToVoiceChat => tr!("GoXLR output" => "Voice chat"),
        F::ToPhones => tr!("GoXLR output" => "Phones"),
        F::ToLineOut => tr!("GoXLR output" => "Line out"),
        F::ToStream2 => tr!("GoXLR output" => "Stream 2"),
        F::ToStreams => tr!("GoXLR output" => "Streams"),
    }
}

fn mute(state: MuteState) -> GoxlrMute {
    match state {
        MuteState::MutedToX => GoxlrMute::MutedToX,
        MuteState::MutedToAll => GoxlrMute::MutedToAll,
        MuteState::Unmuted | MuteState::Unknown => GoxlrMute::Unmuted,
    }
}

pub fn state_of(mute: GoxlrMute) -> MuteState {
    match mute {
        GoxlrMute::Unmuted => MuteState::Unmuted,
        GoxlrMute::MutedToX => MuteState::MutedToX,
        GoxlrMute::MutedToAll => MuteState::MutedToAll,
    }
}

/// The state a press of a mute key leads to.
pub fn pressed(state: MuteState, function: MuteFunction) -> MuteState {
    match state {
        MuteState::Unmuted if function == MuteFunction::All => MuteState::MutedToAll,
        MuteState::Unmuted => MuteState::MutedToX,
        _ => MuteState::Unmuted,
    }
}

/// A volume of the daemon, 0 to 255, in percent.
pub fn percent(volume: u8) -> u32 {
    (u32::from(volume) * 100 + 127) / 255
}

pub fn reading(volume: u8) -> SharedString {
    format!("{} %", percent(volume)).into()
}

pub fn volume(level: f32) -> u8 {
    (level.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn faders(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrFader> {
    FaderName::ALL
        .iter()
        .map(|name| {
            let fader = mixer.fader_status.get(name).cloned().unwrap_or_default();
            let level = mixer.volume(fader.channel);
            let button = [Button::Fader1Mute, Button::Fader2Mute, Button::Fader3Mute, Button::Fader4Mute]
                .get(*name as usize)
                .and_then(|b| lighting.button(*b));
            let colour = lighting.fader(*name);
            GoxlrFader {
                name: channel_name(fader.channel).into(),
                note: fader.scribble.and_then(|s| s.bottom_text).unwrap_or_default().into(),
                level: f32::from(level) / 255.0,
                reading: reading(level),
                mute: mute(fader.mute_state),
                target: mute_target(fader.mute_type).into(),
                colour: colour.unwrap_or_default(),
                has_colour: colour.is_some(),
                mute_colour: button.unwrap_or_default(),
                has_mute_colour: button.is_some(),
            }
        })
        .collect()
}

fn key(name: &str, on: bool, colour: Option<Color>) -> GoxlrKey {
    GoxlrKey { name: name.into(), on, colour: colour.unwrap_or_default(), has_colour: colour.is_some() }
}

fn held(mixer: &Mixer, button: Button) -> bool {
    mixer.button_down.get(&button).copied().unwrap_or(false)
}

pub fn bleep(mixer: &Mixer, lighting: Lighting) -> GoxlrKey {
    key("", held(mixer, Button::Bleep), lighting.button(Button::Bleep))
}

pub fn clearing(mixer: &Mixer) -> bool {
    held(mixer, Button::SamplerClear)
}

pub fn presets(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrKey> {
    let buttons = [
        Button::EffectSelect1,
        Button::EffectSelect2,
        Button::EffectSelect3,
        Button::EffectSelect4,
        Button::EffectSelect5,
        Button::EffectSelect6,
    ];
    let Some(effects) = &mixer.effects else { return Vec::new() };
    EffectBankPresets::ALL
        .iter()
        .zip(buttons)
        .map(|(preset, button)| {
            let name = effects.preset_names.get(preset).map(String::as_str).unwrap_or_default();
            key(name, effects.active_preset == *preset, lighting.button(button))
        })
        .collect()
}

/// FX, megaphone, robot, hard tune.
pub fn effects_on(mixer: &Mixer) -> [bool; 4] {
    mixer.effects.as_ref().map_or([false; 4], |e| {
        [
            e.is_enabled,
            e.current.megaphone.is_enabled,
            e.current.robot.is_enabled,
            e.current.hard_tune.is_enabled,
        ]
    })
}

pub fn effects(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrKey> {
    let buttons = [Button::EffectFx, Button::EffectMegaphone, Button::EffectRobot, Button::EffectHardTune];
    effects_on(mixer).into_iter().zip(buttons).map(|(on, b)| key("", on, lighting.button(b))).collect()
}

/// The amount of an encoder (pitch, gender, reverb, echo) and the values it takes.
pub fn encoder(mixer: &Mixer, which: usize) -> Option<(i32, std::ops::RangeInclusive<i32>)> {
    let current = &mixer.effects.as_ref()?.current;
    let wide = |r: std::ops::RangeInclusive<i8>| i32::from(*r.start())..=i32::from(*r.end());
    Some(match which {
        0 => (
            i32::from(current.pitch.amount),
            wide(range::pitch_amount(current.pitch.style, current.hard_tune.is_enabled)),
        ),
        1 => (i32::from(current.gender.amount), wide(range::gender_amount(current.gender.style))),
        2 => (i32::from(current.reverb.amount), 0..=100),
        3 => (i32::from(current.echo.amount), 0..=100),
        _ => return None,
    })
}

pub fn encoder_reading(which: usize, amount: i32) -> SharedString {
    match which {
        0 | 1 if amount > 0 => format!("+{amount}").into(),
        0 | 1 => amount.to_string().into(),
        _ => format!("{amount} %").into(),
    }
}

/// The command that turns an encoder to `value`, 0 to 1.
pub fn turn(mixer: &Mixer, which: usize, value: f32) -> Option<Command> {
    let (_, range) = encoder(mixer, which)?;
    let span = (range.end() - range.start()) as f32;
    let amount = range.start() + (value.clamp(0.0, 1.0) * span).round() as i32;
    Some(match which {
        0 => Command::SetPitchAmount(i8::try_from(amount).ok()?),
        1 => Command::SetGenderAmount(i8::try_from(amount).ok()?),
        2 => Command::SetReverbAmount(u8::try_from(amount).ok()?),
        _ => Command::SetEchoAmount(u8::try_from(amount).ok()?),
    })
}

pub fn dials(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrDial> {
    ["Pitch", "Gender", "Reverb", "Echo"]
        .iter()
        .enumerate()
        .filter_map(|(which, name)| {
            let (amount, range) = encoder(mixer, which)?;
            let span = (range.end() - range.start()).max(1) as f32;
            let colour = lighting.encoder(name);
            Some(GoxlrDial {
                value: ((amount - range.start()) as f32 / span).clamp(0.0, 1.0),
                reading: encoder_reading(which, amount),
                colour: colour.unwrap_or_default(),
                has_colour: colour.is_some(),
            })
        })
        .collect()
}

pub fn banks(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrKey> {
    let buttons = [Button::SamplerSelectA, Button::SamplerSelectB, Button::SamplerSelectC];
    let Some(sampler) = &mixer.sampler else { return Vec::new() };
    SampleBank::ALL
        .iter()
        .zip(buttons)
        .map(|(bank, b)| key(bank.as_str(), sampler.active_bank == *bank, lighting.button(b)))
        .collect()
}

fn sample_name(file: &str) -> &str {
    file.strip_suffix(".wav").or_else(|| file.strip_suffix(".mp3")).unwrap_or(file)
}

pub fn samples(mixer: &Mixer, lighting: Lighting) -> Vec<GoxlrSample> {
    let buttons = [
        Button::SamplerTopLeft,
        Button::SamplerTopRight,
        Button::SamplerBottomLeft,
        Button::SamplerBottomRight,
    ];
    let Some(sampler) = &mixer.sampler else { return Vec::new() };
    let bank = sampler.banks.get(&sampler.active_bank);
    SampleButtons::ALL
        .iter()
        .zip(buttons)
        .map(|(pad, button)| {
            let key = bank.and_then(|b| b.get(pad)).cloned().unwrap_or_default();
            let colour = lighting.button(button);
            GoxlrSample {
                name: key.samples.first().map_or("", |s| sample_name(&s.name)).into(),
                playing: key.is_playing,
                recording: key.is_recording,
                hold: matches!(
                    key.function,
                    SamplePlaybackMode::StopOnRelease | SamplePlaybackMode::FadeOnRelease
                ),
                colour: colour.unwrap_or_default(),
                has_colour: colour.is_some(),
            }
        })
        .collect()
}

pub fn cough_colour(lighting: Lighting) -> Option<Color> {
    lighting.button(Button::Cough)
}

pub fn cough(mixer: &Mixer) -> GoxlrMute {
    mute(mixer.cough_button.state)
}

#[cfg(test)]
mod tests {
    use openstentor_goxlr::{Fixture, Status};

    use super::*;

    fn mixer(fixture: Fixture, serial: &str) -> (Mixer, Value) {
        let raw = fixture.status().expect("fixture");
        let lighting = raw["mixers"][serial]["lighting"].clone();
        (Status::from_value(&raw).mixer(serial).expect("mixer").clone(), lighting)
    }

    #[test]
    fn the_faders_show_their_channel_level_and_light() {
        let (mixer, lighting) = mixer(Fixture::Full, "S000000000001");
        let faders = faders(&mixer, Lighting(Some(&lighting)));
        let names: Vec<_> = faders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Mic", "Music", "Chat", "System"]);
        assert_eq!(faders[1].reading, "63 %");
        assert_eq!(faders[2].target, "Stream");
        assert_eq!(faders[0].target, "");
        assert!(faders[0].has_colour);
        assert_eq!(faders[0].colour, Color::from_rgb_u8(0, 255, 255));
    }

    #[test]
    fn a_press_mutes_as_the_function_says_and_unmutes() {
        use MuteFunction as F;
        use MuteState as S;
        assert_eq!(pressed(S::Unmuted, F::All), S::MutedToAll);
        assert_eq!(pressed(S::Unmuted, F::ToStream), S::MutedToX);
        assert_eq!(pressed(S::MutedToX, F::ToStream), S::Unmuted);
        assert_eq!(pressed(S::MutedToAll, F::All), S::Unmuted);
    }

    #[test]
    fn percent_and_volume_agree_at_the_ends() {
        assert_eq!((percent(0), percent(255), volume(0.0), volume(1.0), volume(0.5)), (0, 100, 0, 255, 128));
        assert_eq!(volume(7.0), 255);
    }

    #[test]
    fn an_encoder_turns_over_the_range_of_its_style() {
        let (full, _) = mixer(Fixture::Full, "S000000000001");
        assert_eq!(turn(&full, 0, 1.0), Some(Command::SetPitchAmount(24)));
        assert_eq!(turn(&full, 0, 0.5), Some(Command::SetPitchAmount(0)));
        assert_eq!(turn(&full, 1, 0.0), Some(Command::SetGenderAmount(-25)));
        assert_eq!(turn(&full, 2, 0.4), Some(Command::SetReverbAmount(40)));
        let (mini, _) = mixer(Fixture::Mini, "S000000000002");
        assert_eq!(turn(&mini, 2, 0.4), None);
        assert!(dials(&mini, Lighting(None)).is_empty() && presets(&mini, Lighting(None)).is_empty());
    }

    #[test]
    fn the_sampler_shows_the_bank_in_use() {
        let (full, _) = mixer(Fixture::Full, "S000000000001");
        let keys = samples(&full, Lighting(None));
        assert_eq!(keys[0].name, "applause");
        assert_eq!(keys[2].name, "");
    }
}
