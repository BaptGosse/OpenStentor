use std::time::{Duration, Instant};

use opencaster_device::controls::{self, Button};
use opencaster_device::pads::pads as read_pads;
use opencaster_device::recordings::{self, RecorderState, VolumeKind};
use opencaster_device::{Event, Session, SimulatedConsole, is_sensitive};
use opencaster_protocol::{Change, Node, Value};

const WAIT: Duration = Duration::from_millis(10);

fn connected() -> Session<SimulatedConsole> {
    let mut session = Session::new(SimulatedConsole::realistic());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn drain(session: &mut Session<SimulatedConsole>) -> Vec<Change> {
    let mut changes = Vec::new();
    while let Some(event) = session.poll(WAIT).expect("poll") {
        if let Event::Changed(change) = event {
            changes.push(change);
        }
    }
    changes
}

fn groups(node: &Node) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for child in &node.children {
        match out.last_mut() {
            Some((name, count)) if *name == child.name => *count += 1,
            _ => out.push((child.name.clone(), 1)),
        }
    }
    out
}

fn tree() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

#[test]
fn root_matches_the_console_layout() {
    let tree = tree();
    assert_eq!(tree.name, "Rodecaster");
    let expected = [
        ("PHYSICALINTERFACE", 1),
        ("DUCKER", 1),
        ("RECBUTTON", 1),
        ("RECORDER", 1),
        ("PLAYER", 1),
        ("EMERGENCYMUTE", 1),
        ("ENCODER", 1),
        ("GUI", 1),
        ("APP", 1),
        ("HEADPHONE", 4),
        ("OUTPUT", 1),
        ("MASTERCHANNEL", 1),
        ("SYSTEM", 1),
        ("NETWORK", 1),
        ("AUDIO", 1),
        ("STREAMERXMIXPRESET", 10),
        ("CHANNEL", 10),
        ("EFFECTS_PARAMETERS", 11),
        ("MIXMINUSES", 13),
        ("RCSYNCMIXMINUES", 14),
        ("MIX", 390),
        ("RCSYNCMIX", 126),
        ("STREAMERXSTREAMMIX", 30),
        ("INPUTSOURCE", 30),
        ("SHOWS", 1),
        ("CURRENTSHOW", 1),
        ("SHOWCONTROL", 1),
        ("RECORDINGS", 1),
        ("TEST", 1),
        ("BUILD", 1),
        ("THEME", 1),
        ("SIPCALLSLOTS", 3),
        ("RADIO", 1),
        ("RADIORX", 1),
        ("SIPCALLING", 1),
        ("SIPADVANCED", 1),
        ("SOUNDPADS", 1),
        ("PADRECORDER", 1),
        ("SIPPHONEBOOKARRAY", 1),
        ("PADEFFECTS", 1),
        ("FXPRESETS", 1),
        ("RCSYNCMIXMINUES", 3),
        ("RCSYNCMIX", 27),
        ("OAUTH", 1),
    ];
    let expected: Vec<(String, usize)> = expected.iter().map(|(n, c)| (n.to_string(), *c)).collect();
    assert_eq!(groups(&tree), expected);
    assert_eq!(tree.count(), (871, 7078));

    let panel = &tree.children[0];
    let panel_groups: Vec<(String, usize)> =
        [("POT", 4), ("FADER", 9), ("METER", 22), ("PADBUTTON", 64), ("SOLOMUTEBUTTON", 6)]
            .iter()
            .map(|(n, c)| (n.to_string(), *c))
            .collect();
    assert_eq!(groups(panel), panel_groups);
    let system = tree.find("SYSTEM").expect("system").1;
    assert_eq!(system.children_named("STORAGEVOLUME").count(), 3);
}

#[test]
fn every_channel_and_input_carries_its_properties() {
    let tree = tree();
    for (_, channel) in tree.children_named("CHANNEL") {
        assert_eq!(channel.props.len(), 59);
        assert!(matches!(channel.prop("compressorThreshold"), Some(Value::Double(_))));
        assert!(matches!(channel.prop("channelInputSource"), Some(Value::Int(_))));
    }
    let ids: Vec<i64> = tree
        .children_named("INPUTSOURCE")
        .map(|(_, s)| {
            assert_eq!(s.props.len(), 12);
            s.prop("inputId").and_then(Value::as_i64).expect("id")
        })
        .collect();
    assert_eq!(ids, (0..30).collect::<Vec<_>>());
    for (_, mix) in tree.children_named("MIX") {
        assert_eq!(mix.props.len(), 7);
    }
}

#[test]
fn mix_blocks_follow_the_faders() {
    let tree = tree();
    let strips = controls::strips(&tree);
    assert_eq!(strips.len(), 9);
    assert_eq!(strips[0].fader, vec![0, 4]);
    assert!(strips[6].is_virtual);
    for strip in &strips {
        assert_eq!(strip.mixes.len(), 13);
        let fader = tree.at(&strip.fader).expect("fader");
        let position = fader.prop("faderLevel").and_then(Value::as_i64).expect("level") as f32 / 127.0;
        let (level, anchor) = controls::mix_level(&tree, strip).expect("mix");
        assert!((anchor - position).abs() < 1e-5, "strip {}", strip.index);
        if strip.index != 4 {
            assert!((level - anchor).abs() < 1e-6, "strip {}", strip.index);
        }
    }
    assert!(!controls::realign_writes(&tree, &strips[4]).is_empty());
}

#[test]
fn pads_cover_several_banks() {
    let tree = tree();
    let pads = read_pads(&tree);
    assert_eq!(pads.len(), 25);
    let mut banks: Vec<i32> = pads.iter().map(|p| p.index / 8).collect();
    banks.dedup();
    assert_eq!(banks.first(), Some(&0));
    assert!(banks.len() >= 3);
    assert!(pads.iter().all(|p| !p.name.is_empty()));
    let applause = pads.iter().find(|p| p.index == 0).expect("pad 0");
    assert_eq!(applause.name, "Applause");
}

#[test]
fn strings_are_invented() {
    let tree = tree();
    let show = tree.find("CURRENTSHOW").expect("show").1;
    assert_eq!(show.prop("currentShowName").and_then(Value::as_str), Some("Studio"));
    let system = tree.find("SYSTEM").expect("system").1;
    assert_eq!(system.prop("systemSerialNumber").and_then(Value::as_str), Some("XX0000000"));
    let network = tree.find("NETWORK").expect("network").1;
    assert_eq!(network.prop("wifiSSID").and_then(Value::as_str), Some("home-network"));
    assert_eq!(network.prop("wifiPSK").and_then(Value::as_str), Some("not-a-real-key"));

    fn check(node: &Node) {
        for (k, v) in &node.props {
            if let Value::String(s) = v
                && is_sensitive(k)
                && !s.is_empty()
            {
                let fake = s.contains("not-a-real")
                    || s.contains("example.invalid")
                    || s.starts_with("XX0")
                    || s.starts_with("192.0.2.")
                    || s.starts_with("home-network")
                    || s.starts_with("network-")
                    || s == "demo-user"
                    || s.chars().all(|c| c == '0' || c == '1');
                assert!(fake, "{}.{k} does not look invented", node.name);
            }
        }
        node.children.iter().for_each(check);
    }
    check(&tree);
}

#[test]
fn virtual_fader_writes_update_the_mix_block_without_echo() {
    let mut session = connected();
    let strip = controls::strips(session.tree().expect("tree")).swap_remove(6);
    session.set_property(strip.fader.clone(), "faderLevel", Value::Int(127)).expect("write");
    let changes = drain(&mut session);
    assert_eq!(changes.len(), 13);
    assert!(
        changes
            .iter()
            .all(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "mixLevelWithAnchor"))
    );
    let tree = session.tree().expect("tree");
    assert_eq!(controls::mix_level(tree, &strip), Some((1.0, 1.0)));
}

#[test]
fn physical_moves_report_the_fader_and_its_outputs() {
    let mut session = connected();
    session.transport_mut().move_fader(0, 0);
    let changes = drain(&mut session);
    assert_eq!(changes.len(), 14);
    let tree = session.tree().expect("tree");
    let strip = &controls::strips(tree)[0];
    assert_eq!(controls::mix_level(tree, strip), Some((0.0, 0.0)));
}

#[test]
fn pad_presses_play_the_pad() {
    let mut session = connected();
    let tree = session.tree().expect("tree");
    for change in controls::press_writes(tree, Button::Pad(0)) {
        let Change::PropertyChanged { path, name, value } = change else { panic!() };
        session.set_property(path, &name, value).expect("press");
    }
    drain(&mut session);
    let pad = read_pads(session.tree().expect("tree")).into_iter().find(|p| p.index == 0).expect("pad");
    assert!(pad.active);

    let started = Instant::now();
    session.transport_mut().tick(started + Duration::from_secs(1));
    drain(&mut session);
    let pad = read_pads(session.tree().expect("tree")).into_iter().find(|p| p.index == 0).expect("pad");
    assert!(pad.active && pad.progress > 0.2 && pad.progress < 0.5, "{}", pad.progress);

    session.transport_mut().tick(started + Duration::from_secs(10));
    drain(&mut session);
    let pad = read_pads(session.tree().expect("tree")).into_iter().find(|p| p.index == 0).expect("pad");
    assert!(!pad.active);
}

#[test]
fn listen_presses_toggle_the_cue() {
    let mut session = connected();
    let cue = |s: &Session<SimulatedConsole>| {
        let tree = s.tree().expect("tree");
        let (_, channel) = tree.children_named("CHANNEL").nth(2).expect("channel");
        channel.prop("channelCueEnable").and_then(Value::as_bool)
    };
    let before = cue(&session).expect("cue");
    for _ in 0..2 {
        let writes = controls::press_writes(session.tree().expect("tree"), Button::Listen(2));
        for change in writes {
            let Change::PropertyChanged { path, name, value } = change else { panic!() };
            session.set_property(path, &name, value).expect("press");
        }
        drain(&mut session);
        assert_ne!(cue(&session), Some(before));
        let writes = controls::press_writes(session.tree().expect("tree"), Button::Listen(2));
        for change in writes {
            let Change::PropertyChanged { path, name, value } = change else { panic!() };
            session.set_property(path, &name, value).expect("press");
        }
        drain(&mut session);
        assert_eq!(cue(&session), Some(before));
    }
}

#[test]
fn the_demo_volume_gets_readable_sounds_once() {
    let dir = tempfile::tempdir().expect("temp dir");
    let volume = opencaster_device::SimulatedVolume::new(dir.path()).expect("volume");
    let tree = tree();
    let sounds: Vec<_> =
        read_pads(&tree).into_iter().filter(|p| p.kind == opencaster_device::pads::PadType::Sound).collect();
    assert!(!sounds.is_empty());
    let kept = volume.file(&sounds[0].file_path).expect("path");
    std::fs::create_dir_all(kept.parent().expect("parent")).expect("mkdir");
    std::fs::write(&kept, b"mine").expect("write");
    let mut files: Vec<_> = sounds.iter().filter_map(|p| volume.file(&p.file_path)).collect();
    files.sort();
    files.dedup();
    assert_eq!(volume.seed_sounds(&tree).expect("seed"), files.len() - 1);
    assert_eq!(std::fs::read(&kept).expect("read"), b"mine");
    for file in files.iter().filter(|f| **f != kept) {
        let info = opencaster_device::audio::info(file).expect("wav");
        assert!((1.5..=3.5).contains(&info.duration()), "{}", info.duration());
        assert_eq!(
            opencaster_device::transfer::wav_format(file).expect("read").map(|f| f.is_console_format()),
            Some(true)
        );
    }
    assert_eq!(volume.seed_sounds(&tree).expect("seed again"), 0);
}

fn send(session: &mut Session<SimulatedConsole>, writes: Vec<Change>) {
    for change in writes {
        let Change::PropertyChanged { path, name, value } = change else { panic!() };
        session.set_property(path, &name, value).expect("write");
    }
    drain(session);
}

#[test]
fn the_demo_has_an_sd_card_with_recordings() {
    let tree = tree();
    let volumes = recordings::volumes(&tree);
    assert_eq!(
        volumes.iter().map(|v| (v.kind, v.present)).collect::<Vec<_>>(),
        [(VolumeKind::Sd, true), (VolumeKind::Usb, false), (VolumeKind::Internal, true)]
    );
    let list = recordings::recordings(&tree);
    assert_eq!(list.len(), 3);
    assert!(list.iter().all(|r| r.created_ms.is_some() && r.duration_s.is_some() && r.folder.is_some()));
    assert_eq!(list[2].folder.as_deref(), Some("3 - 4 Nov 2026"));
    assert_eq!(recordings::totals(&tree).count, Some(3));
    assert_eq!(recordings::recorder(&tree).state, RecorderState::Idle);
}

#[test]
fn record_presses_start_and_stop_a_recording() {
    let mut session = connected();
    let free_before = recordings::volumes(session.tree().expect("tree"))[0].free;
    let press = recordings::record_press_writes(session.tree().expect("tree"));
    send(&mut session, press);
    let recorder = recordings::recorder(session.tree().expect("tree"));
    assert_eq!(recorder.state, RecorderState::Recording);
    assert!(!recorder.button_pressed, "the button is released");

    session.transport_mut().tick(Instant::now() + Duration::from_secs(5));
    drain(&mut session);
    let elapsed = recordings::recorder(session.tree().expect("tree")).elapsed_ms;
    assert!((5000..6000).contains(&elapsed), "{elapsed}");

    let marker = recordings::marker_write(session.tree().expect("tree")).expect("marker while recording");
    send(&mut session, vec![marker]);
    assert_eq!(session.transport_mut().markers(), 1);

    let press = recordings::record_press_writes(session.tree().expect("tree"));
    send(&mut session, press);
    assert_eq!(recordings::recorder(session.tree().expect("tree")).state, RecorderState::Paused);
    let press = recordings::record_press_writes(session.tree().expect("tree"));
    send(&mut session, press);
    assert_eq!(recordings::recorder(session.tree().expect("tree")).state, RecorderState::Recording);

    let stop = recordings::stop_write(session.tree().expect("tree")).expect("stop while recording");
    send(&mut session, vec![stop]);
    let tree = session.tree().expect("tree");
    assert!(recordings::stop_write(tree).is_none());
    let recorder = recordings::recorder(tree);
    assert_eq!((recorder.state, recorder.elapsed_ms), (RecorderState::Idle, 0));
    let list = recordings::recordings(tree);
    assert_eq!(list.len(), 4);
    let last = list.last().expect("new recording");
    assert_eq!((last.uid, last.name.as_str()), (Some(4), "Recording 4"));
    assert!((last.duration_s.expect("duration") - 5.0).abs() < 1.0);
    assert_eq!(recordings::totals(tree).count, Some(4));
    assert!(recordings::volumes(tree)[0].free < free_before);
    assert_eq!(recordings::marker_write(tree), None);
}
