use openstentor_goxlr::command::all_examples;
use openstentor_goxlr::types::*;
use openstentor_goxlr::{Command, Fixture, Mixer, Status};
use serde_json::{Value, json};

const FULL: &str = "S000000000001";
const MINI: &str = "S000000000002";

fn mixer<'a>(status: &'a Status, serial: &str) -> &'a Mixer {
    match status.mixers.get(serial) {
        Some(Ok(mixer)) => mixer,
        other => panic!("{serial}: {other:?}"),
    }
}

/// Fails on any value of the fixtures that reads as unknown.
fn all_known(value: &impl std::fmt::Debug) {
    let text = format!("{value:?}");
    assert!(!text.contains("Unknown"), "{text}");
}

#[test]
fn the_fixtures_read_into_the_model() {
    let status = Status::from_value(&Fixture::Both.status().unwrap());
    assert_eq!(status.daemon_version, "1.2.4");
    assert_eq!(status.files.profiles, ["Default", "Stream"]);
    assert!(!status.files.samples.is_empty());

    let full = mixer(&status, FULL);
    all_known(full);
    assert_eq!(full.device_type(), DeviceType::Full);
    assert_eq!(full.serial(), FULL);
    assert_eq!(full.firmware(), "1.5.0.0");
    assert_eq!(full.fader_status[&FaderName::B].channel, ChannelName::Music);
    assert_eq!(full.volume(ChannelName::Music), 160);
    assert_eq!(full.levels.volumes.len(), ChannelName::ALL.len());
    assert!(full.routed(InputDevice::Microphone, OutputDevice::BroadcastMix));
    assert!(!full.routed(InputDevice::Chat, OutputDevice::ChatMic));
    assert_eq!(full.router.len(), InputDevice::ALL.len());
    assert_eq!(full.mic_status.mic_gains[&MicrophoneType::Dynamic], 45);
    assert_eq!(full.mic_status.compressor.ratio, CompressorRatio::Ratio3_2);
    assert_eq!(full.mic_status.equaliser.frequency.len(), EqFrequencies::ALL.len());
    assert_eq!(full.mic_status.equaliser_mini.gain.len(), MiniEqFrequencies::ALL.len());
    assert!(full.levels.submix.is_some());
    assert!(full.effects.as_ref().is_some_and(|e| e.preset_names.len() == 6));
    let sampler = full.sampler.as_ref().unwrap();
    assert_eq!(sampler.banks.len(), 3);
    assert!(sampler.banks.values().all(|bank| bank.len() == 4));
    assert_eq!(full.buttons_held().count(), 0);

    let mini = mixer(&status, MINI);
    all_known(mini);
    assert_eq!(mini.device_type(), DeviceType::Mini);
    assert!(mini.effects.is_none() && mini.sampler.is_none());
    assert!(mini.fader_status.values().all(|f| f.scribble.is_none()));
}

#[test]
fn unknown_names_and_missing_fields_are_tolerated() {
    let status = Status::from_value(&json!({
        "mixers": {
            "a": {
                "hardware": { "device_type": "Ultra" },
                "fader_status": { "A": { "channel": "Hologram" }, "E": {} },
                "levels": { "volumes": { "Mic": 3, "Hologram": 4 } },
                "mic_status": { "compressor": { "ratio": 200 } }
            },
            "b": { "levels": "broken" }
        }
    }));
    let a = mixer(&status, "a");
    assert_eq!(a.device_type(), DeviceType::Unknown);
    assert_eq!(a.fader_status.len(), 1);
    assert_eq!(a.fader_status[&FaderName::A].channel, ChannelName::Unknown);
    assert_eq!(a.levels.volumes.len(), 1);
    assert_eq!(a.mic_status.compressor.ratio, CompressorRatio::Unknown);
    assert!(status.mixers["b"].is_err());
    assert!(status.mixer("b").is_none());
}

#[test]
fn commands_are_written_as_the_daemon_reads_them() {
    let cases: [(Command, Value); 6] = [
        (Command::SetGateActive(true), json!({"SetGateActive": true})),
        (Command::SetVolume(ChannelName::Mic, 255), json!({"SetVolume": ["Mic", 255]})),
        (
            Command::SetRouter(InputDevice::Samples, OutputDevice::StreamMix2, false),
            json!({"SetRouter": ["Samples", "StreamMix2", false]}),
        ),
        (Command::SetGateAttack(GateTimes::Gate2000ms), json!({"SetGateAttack": 45})),
        (Command::SaveProfile(), json!({"SaveProfile": []})),
        (Command::LoadProfile("Night".into(), true), json!({"LoadProfile": ["Night", true]})),
    ];
    for (command, expected) in cases {
        assert_eq!(serde_json::to_value(&command).unwrap(), expected);
        assert_eq!(serde_json::from_str::<Command>(&expected.to_string()).unwrap(), command);
    }
    assert!(serde_json::to_value(Command::SetVolume(ChannelName::Unknown, 1)).is_err());
}

#[test]
fn every_command_has_one_example() {
    let tags: std::collections::BTreeSet<String> = all_examples()
        .iter()
        .map(|c| serde_json::to_value(c).unwrap().as_object().unwrap().keys().next().unwrap().clone())
        .collect();
    assert_eq!(tags.len(), 54);
    assert_eq!(all_examples().len(), 54);
}

#[test]
fn the_steps_are_complete() {
    assert_eq!(GateTimes::ALL.len(), 46);
    assert_eq!(CompressorRatio::ALL.len(), 15);
    assert_eq!(CompressorAttackTime::ALL.len(), 20);
    assert_eq!(CompressorReleaseTime::ALL.len(), 20);
}
