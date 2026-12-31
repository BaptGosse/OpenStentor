//! The names and steps the daemon uses, spelled as it spells them.
//!
//! Every type has an `Unknown` value, so that a newer daemon stays readable. It is never sent:
//! serialising it is an error.

use serde::de::{Deserialize, Deserializer};
use serde::ser::{Error as _, Serialize, Serializer};
use serde_json::Value;

const UNSENDABLE: &str = "an unknown value cannot be sent";

macro_rules! names {
    ($($(#[$doc:meta])* $name:ident { $($variant:ident),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant,)+
            #[default]
            Unknown,
        }

        impl $name {
            /// Every known value, in the order of the daemon.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => stringify!($variant),)+
                    $name::Unknown => "Unknown",
                }
            }

            pub fn from_name(name: &str) -> Self {
                match name {
                    $(stringify!($variant) => $name::$variant,)+
                    _ => $name::Unknown,
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    $name::Unknown => Err(S::Error::custom(UNSENDABLE)),
                    known => serializer.serialize_str(known.as_str()),
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = Value::deserialize(deserializer)?;
                Ok(value.as_str().map_or($name::Unknown, $name::from_name))
            }
        }
    )+};
}

macro_rules! steps {
    ($($(#[$doc:meta])* $name:ident { $($variant:ident = $amount:literal),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant,)+
            #[default]
            Unknown,
        }

        impl $name {
            /// Every known step, from the lowest; the position is the number the daemon uses.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// What the step stands for, in the unit of the type.
            pub fn amount(self) -> Option<f32> {
                match self {
                    $($name::$variant => Some($amount as f32),)+
                    $name::Unknown => None,
                }
            }

            pub fn from_index(index: u64) -> Self {
                usize::try_from(index).ok().and_then(|i| $name::ALL.get(i)).copied().unwrap_or_default()
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    $name::Unknown => Err(S::Error::custom(UNSENDABLE)),
                    known => serializer.serialize_u8(*known as u8),
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = Value::deserialize(deserializer)?;
                Ok(value.as_u64().map_or($name::Unknown, $name::from_index))
            }
        }
    )+};
}

names! {
    DeviceType { Full, Mini }
    ChannelName { Mic, LineIn, Console, System, Game, Chat, Sample, Music, Headphones, MicMonitor, LineOut }
    FaderName { A, B, C, D }
    InputDevice { Microphone, Chat, Music, Game, Console, LineIn, System, Samples }
    OutputDevice { Headphones, BroadcastMix, ChatMic, Sampler, LineOut, StreamMix2 }
    /// One of the two submixes.
    Mix { A, B }
    MuteFunction { All, ToStream, ToVoiceChat, ToPhones, ToLineOut, ToStream2, ToStreams }
    MuteState { Unmuted, MutedToX, MutedToAll }
    MicrophoneType { Dynamic, Condenser, Jack }
    EqFrequencies {
        Equalizer31Hz, Equalizer63Hz, Equalizer125Hz, Equalizer250Hz, Equalizer500Hz,
        Equalizer1KHz, Equalizer2KHz, Equalizer4KHz, Equalizer8KHz, Equalizer16KHz,
    }
    MiniEqFrequencies {
        Equalizer90Hz, Equalizer250Hz, Equalizer500Hz, Equalizer1KHz, Equalizer3KHz, Equalizer8KHz,
    }
    EffectBankPresets { Preset1, Preset2, Preset3, Preset4, Preset5, Preset6 }
    SampleBank { A, B, C }
    SampleButtons { TopLeft, TopRight, BottomLeft, BottomRight }
    SamplePlaybackMode { PlayNext, PlayStop, PlayFade, StopOnRelease, FadeOnRelease, Loop }
    SamplePlayOrder { Sequential, Random }
    ReverbStyle { Library, DarkBloom, MusicClub, RealPlate, Chapel, HockeyArena }
    EchoStyle { Quarter, Eighth, Triplet, PingPong, ClassicSlap, MultiTap }
    PitchStyle { Narrow, Wide }
    GenderStyle { Narrow, Medium, Wide }
    MegaphoneStyle { Megaphone, Radio, OnThePhone, Overdrive, BuzzCutt, Tweed }
    RobotStyle { Robot1, Robot2, Robot3 }
    HardTuneStyle { Natural, Medium, Hard }
    HardTuneSource { All, Music, Game, LineIn, System }
    Button {
        Fader1Mute, Fader2Mute, Fader3Mute, Fader4Mute, Bleep, Cough,
        EffectSelect1, EffectSelect2, EffectSelect3, EffectSelect4, EffectSelect5, EffectSelect6,
        EffectFx, EffectMegaphone, EffectRobot, EffectHardTune,
        SamplerSelectA, SamplerSelectB, SamplerSelectC,
        SamplerTopLeft, SamplerTopRight, SamplerBottomLeft, SamplerBottomRight, SamplerClear,
    }
}

steps! {
    /// Attack and release of the noise gate, in milliseconds.
    GateTimes {
        Gate10ms = 10, Gate20ms = 20, Gate30ms = 30, Gate40ms = 40, Gate50ms = 50, Gate60ms = 60,
        Gate70ms = 70, Gate80ms = 80, Gate90ms = 90, Gate100ms = 100, Gate110ms = 110,
        Gate120ms = 120, Gate130ms = 130, Gate140ms = 140, Gate150ms = 150, Gate160ms = 160,
        Gate170ms = 170, Gate180ms = 180, Gate190ms = 190, Gate200ms = 200, Gate250ms = 250,
        Gate300ms = 300, Gate350ms = 350, Gate400ms = 400, Gate450ms = 450, Gate500ms = 500,
        Gate550ms = 550, Gate600ms = 600, Gate650ms = 650, Gate700ms = 700, Gate750ms = 750,
        Gate800ms = 800, Gate850ms = 850, Gate900ms = 900, Gate950ms = 950, Gate1000ms = 1000,
        Gate1100ms = 1100, Gate1200ms = 1200, Gate1300ms = 1300, Gate1400ms = 1400,
        Gate1500ms = 1500, Gate1600ms = 1600, Gate1700ms = 1700, Gate1800ms = 1800,
        Gate1900ms = 1900, Gate2000ms = 2000,
    }
    /// The ratio of the compressor, to one.
    CompressorRatio {
        Ratio1_0 = 1.0, Ratio1_1 = 1.1, Ratio1_2 = 1.2, Ratio1_4 = 1.4, Ratio1_6 = 1.6,
        Ratio1_8 = 1.8, Ratio2_0 = 2.0, Ratio2_5 = 2.5, Ratio3_2 = 3.2, Ratio4_0 = 4.0,
        Ratio5_6 = 5.6, Ratio8_0 = 8.0, Ratio16_0 = 16.0, Ratio32_0 = 32.0, Ratio64_0 = 64.0,
    }
    /// The attack of the compressor, in milliseconds.
    CompressorAttackTime {
        Comp0ms = 0, Comp2ms = 2, Comp3ms = 3, Comp4ms = 4, Comp5ms = 5, Comp6ms = 6, Comp7ms = 7,
        Comp8ms = 8, Comp9ms = 9, Comp10ms = 10, Comp12ms = 12, Comp14ms = 14, Comp16ms = 16,
        Comp18ms = 18, Comp20ms = 20, Comp23ms = 23, Comp26ms = 26, Comp30ms = 30, Comp35ms = 35,
        Comp40ms = 40,
    }
    /// The release of the compressor, in milliseconds.
    CompressorReleaseTime {
        Comp0ms = 0, Comp15ms = 15, Comp25ms = 25, Comp35ms = 35, Comp45ms = 45, Comp55ms = 55,
        Comp65ms = 65, Comp75ms = 75, Comp85ms = 85, Comp100ms = 100, Comp115ms = 115,
        Comp140ms = 140, Comp170ms = 170, Comp230ms = 230, Comp340ms = 340, Comp680ms = 680,
        Comp1000ms = 1000, Comp1500ms = 1500, Comp2000ms = 2000, Comp3000ms = 3000,
    }
}
