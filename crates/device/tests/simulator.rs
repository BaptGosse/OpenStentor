use std::time::{Duration, Instant};

use openstentor_device::controls::{self, Button, Detach};
use openstentor_device::guard::{Capabilities, Capability, Refusal};
use openstentor_device::layout::{Layout, Model};
use openstentor_device::level::Anchored;
use openstentor_device::mixes::{self, CellState, OutputMode};
use openstentor_device::pads::pads as read_pads;
use openstentor_device::recordings::{self, RecorderState, VolumeKind};
use openstentor_device::{Event, Session, SimulatedConsole, is_sensitive};
use openstentor_protocol::{Change, Node, Value};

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
        if strip.is_virtual {
            assert!((anchor - position).abs() < 1e-5, "strip {}", strip.index);
        } else {
            assert_eq!(position, 0.0, "a physical fader reads 0, whatever its place");
            assert!(anchor > 0.4, "strip {}", strip.index);
        }
        if strip.index != 4 {
            assert!((level - anchor).abs() < 1e-6, "strip {}", strip.index);
        }
    }
    assert!(!controls::cells_apart(&tree, &strips[4]).is_empty());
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
                    || s == "Studio"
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
fn physical_moves_report_the_outputs_of_the_fader_and_not_the_fader() {
    let mut session = connected();
    session.transport_mut().move_fader(0, 0);
    let changes = drain(&mut session);
    assert_eq!(changes.len(), 13);
    let tree = session.tree().expect("tree");
    let strip = &controls::strips(tree)[0];
    assert_eq!(controls::mix_level(tree, strip), Some((0.0, 0.0)));
    session.transport_mut().move_fader(0, 127);
    drain(&mut session);
    let tree = session.tree().expect("tree");
    assert_eq!(controls::mix_level(tree, strip), Some((1.0, 1.0)));
    assert_eq!(tree.at(&strip.fader).and_then(|f| f.prop("faderLevel")), Some(&Value::Int(0)));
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
fn a_hold_pad_stops_on_release() {
    let mut session = connected();
    let (path, _) = session.tree().expect("tree").find("SOUNDPADS").expect("pads");
    let pads = session.tree().expect("tree").at(&path).expect("node").children.len();
    assert!(pads > 0);
    let hold = {
        let tree = session.tree().expect("tree");
        let pad = tree
            .at(&path)
            .expect("node")
            .children
            .iter()
            .position(|p| p.prop("padIdx").and_then(Value::as_i64) == Some(0));
        let mut child = path.clone();
        child.push(pad.expect("pad 0"));
        child
    };
    session.set_property(hold, "padPlayMode", Value::Int(1)).expect("mode");
    drain(&mut session);
    let down = controls::hold_writes(session.tree().expect("tree"), Button::Pad(0), true);
    send(&mut session, down);
    let pad = read_pads(session.tree().expect("tree")).into_iter().find(|p| p.index == 0).expect("pad");
    assert!(pad.active, "it plays while the key is down");
    let up = controls::hold_writes(session.tree().expect("tree"), Button::Pad(0), false);
    send(&mut session, up);
    let pad = read_pads(session.tree().expect("tree")).into_iter().find(|p| p.index == 0).expect("pad");
    assert!(!pad.active, "it stops on release");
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
    let volume = openstentor_device::SimulatedVolume::new(dir.path()).expect("volume");
    let tree = tree();
    let sounds: Vec<_> =
        read_pads(&tree).into_iter().filter(|p| p.kind == openstentor_device::pads::PadType::Sound).collect();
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
        let info = openstentor_device::audio::info(file).expect("wav");
        assert!((1.5..=3.5).contains(&info.duration()), "{}", info.duration());
        assert_eq!(
            openstentor_device::transfer::wav_format(file).expect("read").map(|f| f.is_console_format()),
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
fn im5_pausing_never_stops_whatever_the_record_key_is_set_to_do() {
    for setting in [0, 1] {
        let mut session = connected();
        let (path, _) = session.tree().and_then(|t| t.find("SYSTEM")).expect("system");
        let key = Change::PropertyChanged {
            path,
            name: "systemRecButtonSetting".into(),
            value: Value::Int(setting),
        };
        send(&mut session, vec![key]);
        for expected in [RecorderState::Recording, RecorderState::Paused, RecorderState::Recording] {
            let write = recordings::record_toggle_write(session.tree().expect("tree")).expect("write");
            assert!(matches!(&write, Change::PropertyChanged { name, .. } if name == "requestRecordState"));
            send(&mut session, vec![write]);
            assert_eq!(recordings::recorder(session.tree().expect("tree")).state, expected);
        }
    }
    let mut tree = SimulatedConsole::realistic().tree.expect("tree");
    let (path, _) = tree.find("RECORDER").expect("recorder");
    tree.at_mut(&path).expect("recorder").set("recordState", Value::Int(3));
    assert!(recordings::record_toggle_write(&tree).is_none(), "no storage");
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

#[test]
fn a_slow_computer_does_not_take_the_simulated_time_back() {
    let mut session = connected();
    let press = recordings::record_press_writes(session.tree().expect("tree"));
    send(&mut session, press);
    session.transport_mut().tick(Instant::now() + Duration::from_secs(5));
    std::thread::sleep(Duration::from_millis(250));
    drain(&mut session);
    let elapsed = recordings::recorder(session.tree().expect("tree")).elapsed_ms;
    assert!((5000..6000).contains(&elapsed), "{elapsed}");
}

#[test]
fn the_player_plays_pauses_resumes_seeks_and_stops_like_the_console() {
    use openstentor_device::recordings::PlayerState;
    let mut session = connected();
    let list = recordings::recordings(session.tree().expect("tree"));
    let file = list[1].path.clone().expect("path");
    let writes = recordings::play_writes(session.tree().expect("tree"), &file);
    send(&mut session, writes);
    let player = recordings::player(session.tree().expect("tree"));
    assert_eq!((player.state, player.path.as_deref()), (PlayerState::Playing, Some(file.as_str())));

    let start = Instant::now();
    session.transport_mut().tick(start + Duration::from_secs(5));
    drain(&mut session);
    let at = recordings::player(session.tree().expect("tree")).position_s.expect("position");
    assert!((4.9..6.0).contains(&at), "{at}");

    let pause = recordings::pause_writes(session.tree().expect("tree"));
    send(&mut session, pause);
    let held = recordings::player(session.tree().expect("tree"));
    assert_eq!(held.state, PlayerState::Paused);
    session.transport_mut().tick(start + Duration::from_secs(30));
    drain(&mut session);
    let still = recordings::player(session.tree().expect("tree")).position_s.expect("position");
    assert!((still - held.position_s.expect("position")).abs() < 1e-9, "paused: the position stays");

    let resume = recordings::resume_writes(session.tree().expect("tree"));
    send(&mut session, resume);
    assert_eq!(recordings::player(session.tree().expect("tree")).state, PlayerState::Playing);

    let seek = recordings::seek_write(session.tree().expect("tree"), 100.0).expect("seek");
    send(&mut session, vec![seek]);
    let jumped = recordings::player(session.tree().expect("tree"));
    assert!((jumped.position_s.expect("position") - 100.0).abs() < 1e-9);
    assert!(jumped.progress > 0.05 && jumped.progress < 0.06, "{}", jumped.progress);
    let again = recordings::seek_write(session.tree().expect("tree"), 100.0).expect("seek");
    send(&mut session, vec![again]);
    assert!(
        (recordings::player(session.tree().expect("tree")).position_s.expect("position") - 100.0).abs()
            < 1e-9
    );

    session.transport_mut().tick(Instant::now() + Duration::from_secs(4000));
    drain(&mut session);
    let end = recordings::player(session.tree().expect("tree"));
    assert_eq!((end.state, end.position_s, end.progress), (PlayerState::Stopped, Some(0.0), 0.0));
    assert_eq!(end.path.as_deref(), Some(file.as_str()), "the file stays loaded");

    let stop = recordings::player_stop_writes(session.tree().expect("tree"));
    send(&mut session, stop);
    assert_eq!(recordings::player(session.tree().expect("tree")).path, None);
}

#[test]
fn deleting_recordings_removes_them_one_at_a_time_and_needs_the_permit() {
    use openstentor_device::guard::{Danger, Permit};
    use openstentor_device::recordings::{DeleteQueue, DeleteStep};
    let mut session = connected();
    let ids: Vec<i64> =
        recordings::recordings(session.tree().expect("tree")).iter().filter_map(|r| r.uid).collect();
    let request = recordings::delete_write(session.tree().expect("tree"), ids[0]).expect("request");
    let Change::PropertyChanged { path, name, value } = request.clone() else { panic!("a property") };
    assert!(matches!(
        session.set_property(path, &name, value),
        Err(openstentor_device::SessionError::Refused(Refusal::NeedsPermit { .. }))
    ));

    let _permit = Permit::grant(Danger::DeleteRecording);
    let mut queue = DeleteQueue::new([ids[0], ids[2]]);
    let mut finished = None;
    for _ in 0..6 {
        match queue.next(session.tree().expect("tree"), Instant::now()) {
            DeleteStep::Send(writes) => send(&mut session, writes),
            DeleteStep::Wait => {}
            other => {
                finished = Some(other);
                break;
            }
        }
    }
    assert_eq!(finished, Some(DeleteStep::Done(2)));
    let tree = session.tree().expect("tree");
    let left = recordings::recordings(tree);
    assert_eq!(left.iter().filter_map(|r| r.uid).collect::<Vec<_>>(), [ids[1]]);
    assert_eq!(recordings::totals(tree).count, Some(1));
}

fn physical_level(tree: &Node, strip: &controls::Strip, output: usize) -> Anchored {
    Anchored::from_node(tree.at(&strip.mixes[output]).expect("cell")).expect("level")
}

fn send_changes(session: &mut Session<SimulatedConsole>, writes: Vec<Change>) {
    for change in writes {
        session.send_change(change).expect("write");
    }
    drain(session);
}

#[test]
fn the_duo_variant_has_the_layout_of_a_duo() {
    let console = SimulatedConsole::duo();
    let tree = console.tree.expect("tree");
    let layout = Layout::of(&tree);
    assert_eq!(layout.model, Model::Duo);
    assert_eq!((layout.physical_faders, layout.virtual_faders), (4, 5));
    assert_eq!((layout.headphones, layout.pads_per_bank, layout.combo_inputs), (2, 6, 2));
    assert_eq!((layout.channels, layout.sources, layout.outputs), (10, 30, 13));
    assert_eq!(tree.children_named("HEADPHONE").count(), 4, "the tree keeps the Pro II's 702 root nodes");
    assert_eq!(openstentor_device::mixes::headphones(&tree).len(), 2, "only the model's headphones count");
    let panel = tree.find("PHYSICALINTERFACE").expect("panel").1;
    assert_eq!(panel.children_named("POT").count(), 2);
    assert_eq!(panel.children_named("PADBUTTON").count(), 48);
    assert_eq!(panel.children_named("SOLOMUTEBUTTON").count(), 4);
    let strips = controls::strips(&tree);
    assert_eq!(strips.iter().filter(|s| s.is_virtual).count(), 5);
    for strip in &strips {
        let cell = physical_level(&tree, strip, 0);
        assert!(cell.follows_fader() || strip.index == 4 && !strip.is_virtual, "strip {}", strip.index);
    }
    assert_eq!(mixes::available_outputs(&layout).len(), 11);
}

#[test]
fn a_duo_session_moves_its_virtual_faders() {
    let mut session = Session::new(SimulatedConsole::duo());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let strip = controls::strips(session.tree().expect("tree")).swap_remove(4);
    assert!(strip.is_virtual);
    let writes = controls::level_writes(session.tree().expect("tree"), &strip, 1.0);
    send_changes(&mut session, writes);
    let tree = session.tree().expect("tree");
    assert_eq!(controls::mix_level(tree, &strip), Some((1.0, 1.0)));
}

#[test]
fn the_physical_level_sequence_reaches_the_console_and_hands_the_strip_back() {
    let mut session = connected();
    let tree = session.tree().expect("tree").clone();
    let strip = controls::strips(&tree).swap_remove(0);
    let anchor = physical_level(&tree, &strip, 0).anchor;
    let on = Capabilities::none().with(Capability::PhysicalLevel);

    let (detach, unlink) = Detach::begin(&tree, &strip, &on).expect("begin");
    send_changes(&mut session, unlink);
    let tree = session.tree().expect("tree").clone();
    let mut detached = controls::Detached::default();
    detached.remember(&strip, detach.cells());
    assert!(detached.holds(session.transport_mut().tree.as_ref().expect("console"), 0));
    let level = detach.write(&tree, 0.2);
    send_changes(&mut session, level);
    {
        let console = session.transport_mut().tree.clone().expect("console");
        let cell = physical_level(&console, &strip, 0);
        assert!((cell.level - 0.2).abs() < 1e-6 && (cell.anchor - anchor).abs() < 1e-6);
    }
    let tree = session.tree().expect("tree").clone();
    let back = detach.finish(&tree);
    assert_eq!(back.len(), detached.hand_back(&tree, 0).len());
    send_changes(&mut session, back);
    let console = session.transport_mut().tree.clone().expect("console");
    let cell = physical_level(&console, &strip, 0);
    assert!(cell.follows_fader() && (cell.level - anchor).abs() < 1e-6);
    assert!(!detached.holds(&console, 0));
}

#[test]
fn a_level_written_on_a_cell_that_follows_its_fader_is_refused() {
    let mut session = connected();
    let tree = session.tree().expect("tree").clone();
    let strip = controls::strips(&tree).swap_remove(0);
    let cell = &strip.mixes[0];
    let result = session.set_property(cell.clone(), "mixLevelWithAnchor", Value::String("0.1|0.5".into()));
    assert!(result.is_err());
    let refusal = Refusal::LinkedCell { property: "mixLevelWithAnchor".into() };
    assert!(result.expect_err("refused").to_string().contains(&refusal.to_string()));
    assert!(session.set_property(vec![0], "mixLink", Value::Bool(false)).is_err());
}

#[test]
fn custom_cells_follow_the_three_state_cycle_and_hold_their_own_level() {
    let mut session = connected();
    let output = 5;
    let source = 7;
    let mode =
        mixes::output_mode_write(session.tree().expect("tree"), output, OutputMode::Custom).expect("mode");
    send_changes(&mut session, vec![mode]);
    for expected in [CellState::Unlinked, CellState::Disabled, CellState::Linked] {
        let writes = mixes::cell_cycle_writes(session.tree().expect("tree"), source, output);
        send_changes(&mut session, writes);
        let console = session.transport_mut().tree.clone().expect("console");
        let path = mixes::mix_path(&console, source, output).expect("cell");
        assert_eq!(mixes::cell_state(console.at(&path).expect("cell")), expected);
    }
    let unlink = mixes::cell_state_writes(session.tree().expect("tree"), source, output, CellState::Unlinked);
    send_changes(&mut session, unlink);
    let level = mixes::cell_level_write(session.tree().expect("tree"), source, output, 0.3).expect("level");
    send_changes(&mut session, vec![level]);
    let console = session.transport_mut().tree.clone().expect("console");
    let path = mixes::mix_path(&console, source, output).expect("cell");
    let cell = Anchored::from_node(console.at(&path).expect("cell")).expect("level");
    assert!((cell.level - 0.3).abs() < 1e-6);
}
