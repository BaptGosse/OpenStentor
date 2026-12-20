use openstentor_app::meters::{self, CaptureKind, SampleFormat, Source};

const PW_DUMP: &str = r#"
[
{"id": 75, "type": "PipeWire:Interface:Node", "info": {"props": {"audio.position": "[ FL FR ]", "media.class": "Audio/Source", "node.description": "Bluetooth (RØDECaster)", "node.name": "Bluetooth"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "F32P", "channels": 2, "position": ["FL", "FR"]}]}}},
{"id": 103, "type": "PipeWire:Interface:Device", "info": {"props": {"alsa.card": 3, "alsa.components": "USB19f7:0094", "api.alsa.card": 3, "api.alsa.path": "hw:3", "device.name": "alsa_card.usb-R__DE_RODECaster_Pro_II_GV0000001-00", "device.product.id": "0x0094", "device.vendor.id": "0x19f7", "media.class": "Audio/Device"}}},
{"id": 140, "type": "PipeWire:Interface:Node", "info": {"props": {"audio.position": "[AUX0,AUX1]", "media.class": "Stream/Input/Audio/Internal", "node.description": "Split RODECaster Pro II Main", "node.name": "alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Line15__source.split", "target.object": "alsa_input.hw_II_1"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "F32P", "channels": 2, "position": ["AUX0", "AUX1"]}]}}},
{"id": 142, "type": "PipeWire:Interface:Node", "info": {"props": {"alsa.card": 3, "alsa.components": "USB19f7:0094", "alsa.device": 1, "api.alsa.path": "hw:II,1", "api.alsa.pcm.card": 3, "api.alsa.split.position": "[AUX2,AUX3]", "audio.channels": 2, "audio.position": "[ FL, FR ]", "device.id": 103, "media.class": "Audio/Source", "node.description": "RODECaster Pro II Fader 1", "node.name": "alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Line12__source"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "F32P", "channels": 2, "position": ["FL", "FR"]}]}}},
{"id": 165, "type": "PipeWire:Interface:Node", "info": {"props": {"audio.position": "[ FL FR ]", "media.class": "Stream/Input/Audio", "node.description": "Chat (RØDECaster) input", "node.name": "input.Chat_alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Line4__source", "target.object": "alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Line4__source"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "F32P", "channels": 2, "position": ["FL", "FR"]}]}}},
{"id": 177, "type": "PipeWire:Interface:Node", "info": {"props": {"alsa.card": 3, "alsa.components": "USB19f7:0094", "alsa.device": 1, "api.alsa.path": "hw:II,1", "api.alsa.pcm.card": 3, "api.alsa.split.parent": true, "audio.channels": 10, "audio.position": "[AUX0,AUX1,AUX2,AUX3,AUX4,AUX5,AUX6,AUX7,AUX8,AUX9]", "device.id": 103, "media.class": "Audio/Sink/Internal", "node.description": "RODECaster Pro II 1", "node.name": "alsa_output.hw_II_1"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "S32LE", "rate": 48000, "channels": 10, "position": ["AUX0", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6", "AUX7", "AUX8", "AUX9"]}]}}},
{"id": 179, "type": "PipeWire:Interface:Node", "info": {"props": {"alsa.card": 3, "alsa.components": "USB19f7:0094", "alsa.device": 0, "api.alsa.path": "hw:II,0", "api.alsa.pcm.card": 3, "audio.channels": 2, "audio.position": "[ FL, FR ]", "device.id": 103, "media.class": "Audio/Source", "node.description": "RODECaster Pro II Microphone", "node.name": "alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Mic__source"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "S32LE", "rate": 48000, "channels": 2, "position": ["FL", "FR"]}]}}},
{"id": 180, "type": "PipeWire:Interface:Node", "info": {"props": {"alsa.card": 3, "alsa.components": "USB19f7:0094", "alsa.device": 1, "api.alsa.path": "hw:II,1", "api.alsa.pcm.card": 3, "api.alsa.split.parent": true, "audio.channels": 20, "audio.position": "[AUX0,AUX1,AUX2,AUX3,AUX4,AUX5,AUX6,AUX7,AUX8,AUX9,AUX10,AUX11,AUX12,AUX13,AUX14,AUX15,AUX16,AUX17,AUX18,AUX19]", "device.id": 103, "media.class": "Audio/Source/Internal", "node.description": "RODECaster Pro II 1", "node.name": "alsa_input.hw_II_1"}, "params": {"EnumFormat": [{"mediaType": "audio", "mediaSubtype": "raw", "format": "S32LE", "rate": 48000, "channels": 20, "position": ["AUX0", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6", "AUX7", "AUX8", "AUX9", "AUX10", "AUX11", "AUX12", "AUX13", "AUX14", "AUX15", "AUX16", "AUX17", "AUX18", "AUX19"]}]}}}
]
"#;

const USB2_AND_PRO_AUDIO: &str = r#"[
{"id": 7, "type": "PipeWire:Interface:Device", "info": {"props": {"api.alsa.card": 4, "device.vendor.id": "0x19f7", "device.product.id": "0x0026", "media.class": "Audio/Device"}}},
{"id": 8, "type": "PipeWire:Interface:Node", "info": {"props": {"device.id": 7, "api.alsa.path": "hw:4,0", "audio.channels": 2, "media.class": "Audio/Source", "node.name": "alsa_input.usb2"}}},
{"id": 9, "type": "PipeWire:Interface:Device", "info": {"props": {"api.alsa.card": 2, "device.vendor.id": "0x19f7", "device.product.id": "0x0072", "media.class": "Audio/Device"}}},
{"id": 10, "type": "PipeWire:Interface:Node", "info": {"props": {"device.id": 9, "api.alsa.path": "hw:2,1", "media.class": "Audio/Source", "node.name": "alsa_input.pro-input-1", "node.description": "Pro 1"}, "params": {"EnumFormat": [{"format": "S32LE", "rate": {"default": 48000, "min": 44100, "max": 48000}, "channels": 16, "position": ["AUX0", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6", "AUX7", "AUX8", "AUX9", "AUX10", "AUX11", "AUX12", "AUX13", "AUX14", "AUX15"]}]}}},
{"id": 11, "type": "PipeWire:Interface:Node", "info": {"props": {"device.id": 9, "api.alsa.path": "hw:2,0", "media.class": "Audio/Source", "node.name": "alsa_input.pro-input-0"}, "params": {"EnumFormat": []}}}
]"#;

#[test]
fn finds_the_multitrack_and_chat_nodes_of_a_real_dump() {
    let captures = meters::discover(PW_DUMP).expect("valid dump");
    assert_eq!(captures.len(), 2);

    let multitrack = &captures[0];
    assert_eq!(multitrack.node_name, "alsa_input.hw_II_1");
    assert_eq!(multitrack.kind, CaptureKind::Multitrack);
    assert_eq!(multitrack.product_id, Some(0x0094));
    assert_eq!(multitrack.channels, 20);
    assert_eq!(multitrack.rate, 48_000);
    assert_eq!(multitrack.native_format, Some(SampleFormat::S32));
    assert_eq!(multitrack.positions.first().map(String::as_str), Some("AUX0"));
    assert_eq!(multitrack.positions.last().map(String::as_str), Some("AUX19"));
    let tracks = multitrack.tracks();
    assert_eq!(tracks.len(), 10);
    assert_eq!(tracks[0].source, Source::MainMix);
    assert_eq!(tracks[3].source, Source::Fader(3));
    assert_eq!(tracks[9].source, Source::VirtualFader(3));

    let chat = &captures[1];
    assert_eq!(chat.node_name, "alsa_input.usb-R__DE_RODECaster_Pro_II_GV0000001-00.HiFi__Mic__source");
    assert_eq!(chat.kind, CaptureKind::Chat);
    assert_eq!(chat.channels, 2);
    assert_eq!(chat.description, "RODECaster Pro II Microphone");
    assert_eq!(chat.tracks()[0].source, Source::ChatSend);
}

#[test]
fn identifies_the_console_through_its_device_and_reads_spa_formats() {
    let captures = meters::discover(USB2_AND_PRO_AUDIO).expect("valid dump");
    let names: Vec<_> = captures.iter().map(|c| (c.node_name.as_str(), c.kind)).collect();
    assert_eq!(
        names,
        [("alsa_input.pro-input-1", CaptureKind::Multitrack), ("alsa_input.usb2", CaptureKind::Secondary)]
    );
    let legacy = &captures[0];
    assert_eq!(legacy.product_id, Some(0x0072));
    assert_eq!(legacy.channels, 16);
    assert_eq!(legacy.rate, 48_000);
    assert_eq!(legacy.description, "Pro 1");
    assert_eq!(legacy.tracks()[1].source, Source::Combo(1));
    assert_eq!(captures[1].description, "alsa_input.usb2");
}

#[test]
fn rejects_invalid_json_and_finds_nothing_without_a_console() {
    assert!(meters::discover("{").is_err());
    assert!(meters::discover("[]").expect("valid").is_empty());
    assert!(
        meters::discover(r#"[{"type": "PipeWire:Interface:Node", "info": null}]"#).expect("valid").is_empty()
    );
}

#[cfg(target_os = "linux")]
mod runner {
    use std::process::Command;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use openstentor_app::meters::{self, Ballistics, FLOOR_DB, Meters, SampleFormat, Snapshot};

    const HALF_AND_FULL_SCALE: &str = r"printf '\000\000\000\077\000\000\200\277'";

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    fn wait_for(meters: &Meters, done: impl Fn(&Snapshot) -> bool) -> Snapshot {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let snapshot = meters.snapshot();
            if done(&snapshot) || Instant::now() > deadline {
                return snapshot;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn measures_a_live_stream_and_kills_it_on_drop() {
        let script = format!("while :; do {HALF_AND_FULL_SCALE}; done");
        let meters =
            Meters::from_command(shell(&script), 2, 48_000, SampleFormat::F32, Ballistics::default(), None)
                .expect("spawn");
        let snapshot = wait_for(&meters, |s| s.frames >= 480);
        assert!(snapshot.running);
        assert!((snapshot.levels[0].peak_db + 6.02).abs() < 0.01);
        assert!(!snapshot.levels[0].clip);
        assert_eq!(snapshot.levels[1].peak_db, 0.0);
        assert!(snapshot.levels[1].clip);
        assert!(meters.is_running());
        meters.reset_clips();
        let started = Instant::now();
        drop(meters);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn reports_the_end_of_the_stream_and_falls_to_silence() {
        let script = format!("for i in 1 2 3 4 5 6 7 8; do {HALF_AND_FULL_SCALE}; done");
        let (tx, rx) = mpsc::channel();
        let meters = Meters::from_command(
            shell(&script),
            2,
            48_000,
            SampleFormat::F32,
            Ballistics { peak_release_db_per_s: 1000.0, ..Ballistics::default() },
            Some(Box::new(move |s: &Snapshot| {
                let _ = tx.send(s.clone());
            })),
        )
        .expect("spawn");
        let last = loop {
            let s = rx.recv_timeout(Duration::from_secs(10)).expect("callback");
            if !s.running {
                break s;
            }
        };
        assert_eq!(last.frames, 8);
        assert!(!meters.is_running());
        std::thread::sleep(Duration::from_millis(200));
        let settled = wait_for(&meters, |s| s.levels.iter().all(|l| l.peak_db == FLOOR_DB));
        assert!(settled.levels.iter().all(|l| l.peak_db == FLOOR_DB));
    }

    #[test]
    fn refuses_zero_channels_and_missing_programs() {
        let none =
            Meters::from_command(shell("true"), 0, 48_000, SampleFormat::F32, Ballistics::default(), None);
        assert!(none.is_err());
        let missing = Meters::from_command(
            Command::new("/nonexistent/openstentor-recorder"),
            2,
            48_000,
            SampleFormat::S16,
            Ballistics::default(),
            None,
        );
        assert!(missing.is_err());
    }

    #[test]
    #[ignore = "needs PipeWire and a connected console"]
    fn records_the_connected_console() {
        let captures = meters::find_captures().expect("pw-dump");
        let capture = captures.first().expect("console capture node");
        let meters = Meters::start(capture, Ballistics::default()).expect("pw-record");
        let snapshot = wait_for(&meters, |s| s.frames >= 48_000);
        assert!(snapshot.running, "pw-record stopped early");
        assert_eq!(snapshot.levels.len(), capture.channels);
        for (track, level) in capture.tracks().iter().map(|t| (t, t.level(&snapshot.levels))) {
            println!("{:?}: peak {:.1} dBFS, rms {:.1} dBFS", track.source, level.peak_db, level.rms_db);
        }
    }
}
