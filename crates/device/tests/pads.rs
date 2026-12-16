use std::time::Duration;

use openstentor_device::pads::{
    self, BANKS, Envelope, MidiTrigger, NewPad, PadColour, PadType, PlayMode, default_name,
};
use openstentor_device::{Session, SimulatedConsole, Transport};
use openstentor_protocol::{Change, Node, Value, apply, decode, encode, usb};

const SOUNDPADS: usize = 666;
const PADEFFECTS: usize = 669;
const SYSTEM: usize = 15;
const GUI: usize = 7;

fn int(v: i32) -> Value {
    Value::Int(v)
}

fn dbl(v: f64) -> Value {
    Value::Double(v)
}

fn off() -> Value {
    Value::Bool(false)
}

fn pad_node(idx: i32, kind: i32, colour: i32) -> Node {
    let mut n = Node::new("PAD");
    for (k, v) in pads::new_pad_properties(idx) {
        n.set(k, v);
    }
    n.set("padType", int(kind));
    n.set("padColourIndex", int(colour));
    n.set("padName", Value::String(format!("Pad {idx}")));
    if kind == 1 {
        n.set("padReplay", Value::Bool(true));
        n.set("padEnvFadeOut", dbl(1.0));
        n.set("padEnvStop", dbl(1.0));
        n.set("padFilePath", Value::String(pads::storage_file_path(idx, "clip.wav")));
    }
    n
}

fn effects_node(idx: i32) -> Node {
    let mut n = Node::new("EFFECTS_PARAMETERS");
    for (k, v) in pads::new_effects_properties(idx) {
        n.set(k, v);
    }
    n
}

/// Same layout as the console on 2 November 2026, just before pad 16 was created.
fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    for i in 0..702 {
        root.children.push(Node::new(format!("FILLER{i}")));
    }
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..35 {
        panel.children.push(Node::new("FADER"));
    }
    for i in 0..64 {
        let mut b = Node::new("PADBUTTON");
        b.set("padButtonPressed", Value::Bool(i == 3));
        b.set("padButtonPreview", off());
        panel.children.push(b);
    }
    root.children[0] = panel;
    let mut gui = Node::new("GUI");
    gui.set("selectedBank", int(2));
    root.children[GUI] = gui;
    let mut system = Node::new("SYSTEM");
    system.set("transferModeType", int(0));
    system.set("remountPadStorage", off());
    root.children[SYSTEM] = system;

    let mut list = Node::new("SOUNDPADS");
    let layout = [
        (0, 1, 0),
        (1, 1, 1),
        (2, 1, 2),
        (3, 1, 3),
        (4, 1, 4),
        (5, 1, 5),
        (6, 1, 6),
        (7, 1, 7),
        (8, 2, 8),
        (9, 2, 9),
        (10, 2, 10),
        (12, 2, 0),
        (13, 2, 1),
        (14, 2, 2),
        (11, 3, 11),
        (15, 3, 3),
    ];
    for (idx, kind, colour) in layout {
        list.children.push(pad_node(idx, kind, colour));
    }
    for idx in 56..64 {
        list.children.push(pad_node(idx, 6, -1));
    }
    root.children[SOUNDPADS] = list;

    let mut effects = Node::new("PADEFFECTS");
    for idx in [65, 8, 9, 10, 12, 13, 14, 24] {
        effects.children.push(effects_node(idx));
    }
    root.children[PADEFFECTS] = effects;
    root
}

fn set(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

fn captured_base(at: &[usize]) -> Vec<Change> {
    let props: Vec<(&str, Value)> = vec![
        ("padColourIndex", int(0)),
        ("padActive", off()),
        ("padLoop", off()),
        ("padReplay", off()),
        ("padType", int(0)),
        ("padName", Value::String(String::new())),
        ("padProgress", dbl(0.0)),
        ("padFilePath", Value::String(String::new())),
        ("padPlayMode", int(0)),
        ("padEnvStart", dbl(0.0)),
        ("padEnvFadeIn", dbl(0.0)),
        ("padEnvFadeOut", dbl(0.0)),
        ("padEnvStop", dbl(0.0)),
        ("padMixerMode", int(0)),
        ("padMixerTriggerMode", int(0)),
        ("padMixerCensorCustom", off()),
        ("padMixerCensorFilePath", Value::String(String::new())),
        ("padMixerFadeInSeconds", dbl(0.0)),
        ("padMixerFadeOutSeconds", dbl(0.0)),
        ("padMixerFadeExcludeHost", off()),
        ("padMixerBackChannelMic2", off()),
        ("padMixerBackChannelMic3", off()),
        ("padMixerBackChannelMic4", off()),
        ("padMixerBackChannelUsb1Comms", off()),
        ("padMixerBackChannelUsb2Main", off()),
        ("padMixerBackChannelBluetooth", off()),
        ("padMixerBackChannelCallMe1", off()),
        ("padMixerBackChannelCallMe2", off()),
        ("padMixerBackChannelCallMe3", off()),
        ("padRCVSyncPadType", int(0)),
        ("padEffectInput", int(0)),
        ("padEffectTriggerMode", int(0)),
        ("padSIPPhoneBookEntry", int(0)),
        ("padSIPCallSlot", int(0)),
        ("padSIPFlashState", int(0)),
        ("padSIPQdLock", off()),
        ("padTriggerMode", int(1)),
        ("padTriggerSend", int(2)),
        ("padTriggerType", int(0)),
        ("padTriggerCustom", off()),
        ("padTriggerControl", int(16)),
        ("padTriggerChannel", int(1)),
        ("padTriggerOn", int(127)),
        ("padTriggerOff", int(0)),
        ("padIsInternal", off()),
        ("padGain", dbl(-12.0)),
        ("padIdx", int(16)),
    ];
    let (index, list) = at.split_last().expect("path");
    let mut out = vec![Change::ChildAdded { path: list.to_vec(), index: *index, node: Node::new("PAD") }];
    out.extend(props.into_iter().map(|(k, v)| set(at, k, v)));
    out
}

fn captured_effects(at: &[usize]) -> Vec<Change> {
    let props: Vec<(&str, Value)> = vec![
        ("reverbOn", off()),
        ("reverbMix", dbl(0.5)),
        ("reverbLowCut", dbl(0.6661456227302551)),
        ("reverbHighCut", dbl(0.3333245515823364)),
        ("reverbModel", dbl(0.6000000238418579)),
        ("echoOn", off()),
        ("echoLowCut", dbl(0.5)),
        ("echoHighCut", dbl(0.5)),
        ("echoDelay", dbl(0.16500000655651093)),
        ("echoMix", dbl(0.5)),
        ("echoDecay", dbl(0.5)),
        ("pitchShiftOn", off()),
        ("pitchShiftSemitones", dbl(7.0)),
        ("distortionOn", off()),
        ("distortionIntensity", dbl(0.699999988079071)),
        ("robotOn", off()),
        ("robotMix", dbl(0.0)),
        ("robotLevel", dbl(0.0)),
        ("voiceDisguiseOn", off()),
        ("effectsIdx", int(16)),
    ];
    let (index, list) = at.split_last().expect("path");
    let mut out = vec![Change::ChildAdded {
        path: list.to_vec(),
        index: *index,
        node: Node::new("EFFECTS_PARAMETERS"),
    }];
    out.extend(props.into_iter().map(|(k, v)| set(at, k, v)));
    out
}

fn applied(tree: &Node, changes: &[Change]) -> Node {
    let mut mirror = Some(tree.clone());
    for c in changes {
        assert!(apply(&mut mirror, c), "{c:?}");
    }
    mirror.expect("tree")
}

const PAD: [usize; 2] = [SOUNDPADS, 24];

#[test]
fn creating_a_sound_pad_matches_the_capture() {
    let tree = console();
    let writes = pads::create_pad_writes(
        &tree,
        &NewPad { index: 16, kind: PadType::Sound, name: "Sound17".into(), colour: 4 },
    )
    .expect("writes");

    let mut expected = captured_base(&PAD);
    expected.extend(captured_effects(&[PADEFFECTS, 8]));
    expected.extend([
        set(&PAD, "padType", int(1)),
        set(&PAD, "padName", Value::String("Sound17".into())),
        set(&PAD, "padEnvStop", dbl(1.0)),
        set(&PAD, "padEnvFadeOut", dbl(1.0)),
        set(&PAD, "padColourIndex", int(4)),
    ]);
    assert_eq!(writes, expected);
    assert_eq!(writes.len(), 48 + 21 + 5);
    assert_eq!(encode(&writes[0]), b"\x03\x01\x01\x02\x9a\x02\x01\x18PAD\x00\x00\x00");
    assert_eq!(&encode(&writes[1])[..8], b"\x01\x01\x02\x02\x9a\x02\x01\x18");
}

#[test]
fn every_write_survives_the_wire_encoding() {
    let tree = console();
    let writes = pads::create_pad_writes(&tree, &NewPad::with_defaults(16, PadType::Sound)).expect("writes");
    for w in &writes {
        assert_eq!(&decode(&encode(w)).expect("decode"), w);
    }
}

#[test]
fn effects_parameters_are_not_duplicated() {
    let mut tree = console();
    tree.children[PADEFFECTS].children.push(effects_node(16));
    let writes = pads::create_pad_writes(
        &tree,
        &NewPad { index: 16, kind: PadType::Effect, name: "Effect17".into(), colour: 4 },
    )
    .expect("writes");
    let mut expected = captured_base(&PAD);
    expected.extend([
        set(&PAD, "padEffectTriggerMode", int(1)),
        set(&PAD, "padActive", Value::Bool(true)),
        set(&PAD, "padType", int(2)),
        set(&PAD, "padName", Value::String("Effect17".into())),
        set(&PAD, "padColourIndex", int(4)),
    ]);
    assert_eq!(writes, expected);
}

#[test]
fn other_types_only_set_type_name_and_colour() {
    let mut tree = console();
    tree.children[PADEFFECTS].children.push(effects_node(16));
    for (kind, raw, name) in [
        (PadType::Mixer, 3, "Mixer17"),
        (PadType::Trigger, 4, "Trigger17"),
        (PadType::Video, 6, "RCV Input 1"),
    ] {
        let new = NewPad::with_defaults(16, kind);
        assert_eq!(new.name, name);
        assert_eq!(new.colour, 4);
        let writes = pads::create_pad_writes(&tree, &new).expect("writes");
        assert_eq!(
            writes[48..],
            [
                set(&PAD, "padType", int(raw)),
                set(&PAD, "padName", Value::String(name.into())),
                set(&PAD, "padColourIndex", int(4)),
            ]
        );
    }
}

#[test]
fn a_created_pad_reads_back_in_its_bank() {
    let tree = console();
    let writes = pads::create_pad_writes(&tree, &NewPad::with_defaults(16, PadType::Sound)).expect("writes");
    let after = applied(&tree, &writes);
    let pad = pads::find_pad(&after, 16).expect("pad");
    assert_eq!(pad.path, PAD.to_vec());
    assert_eq!(pad.kind, PadType::Sound);
    assert_eq!(pad.name, "Sound 17");
    assert_eq!(pad.colour(), PadColour::Palette(4));
    assert_eq!(pad.envelope, Envelope { start: 0.0, fade_in: 0.0, fade_out: 1.0, stop: 1.0 });
    assert_eq!(pad.gain, -12.0);
    assert_eq!(pad.trigger.control, 16);
    assert_eq!((pad.bank(), pad.slot()), (Some(2), Some(0)));
    let banks = pads::banks(&after);
    assert_eq!(banks[2].slots[0].as_ref().map(|p| p.index), Some(16));
    assert!(pads::effects_parameters(&after, 16).is_some());
    assert!(pads::create_pad_writes(&after, &NewPad::with_defaults(16, PadType::Mixer)).is_none());
}

#[test]
fn creation_is_refused_when_impossible() {
    let tree = console();
    assert!(pads::create_pad_writes(&tree, &NewPad::with_defaults(3, PadType::Sound)).is_none());
    assert!(pads::create_pad_writes(&tree, &NewPad::with_defaults(64, PadType::Sound)).is_none());
    assert!(pads::create_pad_writes(&tree, &NewPad::with_defaults(-1, PadType::Sound)).is_none());
    assert!(
        pads::create_pad_writes(&Node::new("Rodecaster"), &NewPad::with_defaults(0, PadType::Sound))
            .is_none()
    );
}

#[test]
fn creation_without_padeffects_skips_the_effects_block() {
    let mut tree = console();
    tree.children[PADEFFECTS] = Node::new("OTHER");
    let writes = pads::create_pad_writes(&tree, &NewPad::with_defaults(16, PadType::Sound)).expect("writes");
    assert_eq!(writes.len(), 48 + 5);
}

#[test]
fn clearing_a_sound_pad_matches_the_capture() {
    let tree = console();
    let created = applied(
        &tree,
        &pads::create_pad_writes(&tree, &NewPad::with_defaults(16, PadType::Sound)).expect("writes"),
    );
    let pad = pads::find_pad(&created, 16).expect("pad");
    let writes = pads::clear_pad_writes(&created, &pad).expect("writes");
    assert_eq!(
        writes,
        vec![
            Change::ChildRemoved { path: vec![SOUNDPADS], index: 24 },
            set(&[SYSTEM], "remountPadStorage", Value::Bool(true)),
        ]
    );
    let after = applied(&created, &writes);
    assert!(pads::find_pad(&after, 16).is_none());
    assert_eq!(pads::pads(&after).len(), 24);
}

#[test]
fn clearing_other_pads_only_removes_the_node() {
    let tree = console();
    let pad = pads::find_pad(&tree, 11).expect("mixer pad");
    assert_eq!(pad.path, vec![SOUNDPADS, 14]);
    assert_eq!(
        pads::clear_pad_writes(&tree, &pad),
        Some(vec![Change::ChildRemoved { path: vec![SOUNDPADS], index: 14 }])
    );
}

#[test]
fn clearing_a_stale_pad_is_refused() {
    let tree = console();
    let mut pad = pads::find_pad(&tree, 0).expect("pad");
    pad.path = vec![SOUNDPADS, 99];
    assert!(pads::clear_pad_writes(&tree, &pad).is_none());
    pad.path = vec![GUI, 0];
    assert!(pads::clear_pad_writes(&tree, &pad).is_none());
    pad.path = vec![];
    assert!(pads::clear_pad_writes(&tree, &pad).is_none());
}

#[test]
fn changing_a_sound_pad_into_a_trigger_matches_the_capture() {
    let mut tree = console();
    tree.children[PADEFFECTS].children.push(effects_node(16));
    let created = applied(
        &tree,
        &pads::create_pad_writes(&tree, &NewPad::with_defaults(16, PadType::Sound)).expect("writes"),
    );
    let old = pads::find_pad(&created, 16).expect("pad");
    let writes = pads::replace_pad_writes(
        &created,
        &old,
        &NewPad { index: 16, kind: PadType::Trigger, name: "Trigger17".into(), colour: 4 },
    )
    .expect("writes");

    let mut expected = vec![Change::ChildRemoved { path: vec![SOUNDPADS], index: 24 }];
    expected.extend(captured_base(&PAD));
    expected.extend([
        set(&[SYSTEM], "remountPadStorage", Value::Bool(true)),
        set(&PAD, "padType", int(4)),
        set(&PAD, "padName", Value::String("Trigger17".into())),
        set(&PAD, "padColourIndex", int(4)),
    ]);
    assert_eq!(writes, expected);
    let after = applied(&created, &writes);
    assert_eq!(pads::find_pad(&after, 16).map(|p| p.kind), Some(PadType::Trigger));
    assert_eq!(pads::pads(&after).len(), 25);
}

#[test]
fn replacing_a_pad_in_the_middle_appends_the_new_one() {
    let tree = console();
    let old = pads::find_pad(&tree, 11).expect("pad");
    let writes =
        pads::replace_pad_writes(&tree, &old, &NewPad::with_defaults(11, PadType::Sound)).expect("writes");
    assert_eq!(writes[0], Change::ChildRemoved { path: vec![SOUNDPADS], index: 14 });
    assert_eq!(writes[1], Change::ChildAdded { path: vec![SOUNDPADS], index: 23, node: Node::new("PAD") });
    assert!(
        writes
            .iter()
            .all(|w| !matches!(w, Change::PropertyChanged { name, .. } if name == "remountPadStorage"))
    );
    let after = applied(&tree, &writes);
    let pad = pads::find_pad(&after, 11).expect("pad");
    assert_eq!((pad.kind, pad.path.clone()), (PadType::Sound, vec![SOUNDPADS, 23]));
    assert_eq!(pads::pads(&after).len(), 24);
    assert!(pads::replace_pad_writes(&tree, &old, &NewPad::with_defaults(12, PadType::Sound)).is_none());
}

#[test]
fn banks_follow_pad_indices() {
    let tree = console();
    let all = pads::pads(&tree);
    assert_eq!(all.len(), 24);
    let banks = pads::banks(&tree);
    assert_eq!(banks.len(), BANKS);
    let kinds = |b: usize| banks[b].slots.iter().map(|p| p.as_ref().map(|p| p.kind)).collect::<Vec<_>>();
    assert!(kinds(0).iter().all(|k| *k == Some(PadType::Sound)));
    assert_eq!(kinds(1)[3], Some(PadType::Mixer));
    assert_eq!(kinds(1)[4], Some(PadType::Effect));
    assert!(kinds(2).iter().all(Option::is_none));
    assert!(kinds(7).iter().all(|k| *k == Some(PadType::Video)));
    assert!(banks[7].slots.iter().flatten().all(|p| p.colour() == PadColour::None));
    for bank in &banks {
        for (slot, pad) in bank.slots.iter().enumerate() {
            if let Some(pad) = pad {
                assert_eq!(pads::pad_index(bank.index, slot), Some(pad.index));
            }
        }
    }
    let pad = &banks[0].slots[2].as_ref().expect("pad");
    assert_eq!(pad.storage_slot(), Some(3));
    assert!(pad.replay);
    assert_eq!(pads::selected_bank(&tree), Some(2));
}

#[test]
fn grouping_ignores_duplicates_and_out_of_range_indices() {
    let tree = console();
    let mut all = pads::pads(&tree);
    let mut dup = all[0].clone();
    dup.name = "second".into();
    all.push(dup);
    let mut stray = all[1].clone();
    stray.index = 70;
    all.push(stray);
    let banks = pads::group_by_bank(all);
    assert_eq!(banks[0].slots[0].as_ref().map(|p| p.name.as_str()), Some("Pad 0"));
    assert_eq!(banks.iter().flat_map(|b| b.slots.iter().flatten()).count(), 24);
}

#[test]
fn property_writes_target_the_pad() {
    let tree = console();
    let pad = pads::find_pad(&tree, 4).expect("pad");
    let at = pad.path.clone();
    assert_eq!(pads::rename_write(&pad, "Intro"), set(&at, "padName", Value::String("Intro".into())));
    assert_eq!(pads::colour_write(&pad, 7), set(&at, "padColourIndex", int(7)));
    assert_eq!(pads::play_mode_write(&pad, PlayMode::Hold), set(&at, "padPlayMode", int(1)));
    assert_eq!(pads::play_mode_write(&pad, PlayMode::Other(9)), set(&at, "padPlayMode", int(9)));
    assert_eq!(pads::loop_write(&pad, true), set(&at, "padLoop", Value::Bool(true)));
    assert_eq!(pads::replay_write(&pad, false), set(&at, "padReplay", off()));
    assert_eq!(pads::gain_write(&pad, -3.5), Some(set(&at, "padGain", dbl(-3.5))));
    assert_eq!(pads::gain_write(&pad, f64::NAN), None);
    assert_eq!(pads::gain_write(&pad, f64::INFINITY), None);
}

#[test]
fn envelope_writes_only_changed_points() {
    let tree = console();
    let pad = pads::find_pad(&tree, 0).expect("pad");
    let at = pad.path.clone();
    assert!(pads::envelope_writes(&pad, pad.envelope).is_empty());
    let writes =
        pads::envelope_writes(&pad, Envelope { start: 0.1, fade_in: -1.0, fade_out: 1.0, stop: 2.0 });
    assert_eq!(writes, vec![set(&at, "padEnvStart", dbl(0.1))]);
    let writes =
        pads::envelope_writes(&pad, Envelope { start: f64::NAN, fade_in: 0.2, fade_out: 0.8, stop: 0.9 });
    assert_eq!(
        writes,
        vec![
            set(&at, "padEnvFadeIn", dbl(0.2)),
            set(&at, "padEnvFadeOut", dbl(0.8)),
            set(&at, "padEnvStop", dbl(0.9)),
        ]
    );
}

#[test]
fn trigger_writes_clamp_and_keep_the_console_order() {
    let tree = console();
    let pad = pads::find_pad(&tree, 5).expect("pad");
    let at = pad.path.clone();
    assert!(pads::trigger_writes(&pad, pad.trigger).is_empty());
    let new =
        MidiTrigger { mode: 0, send: 1, kind: 1, custom: true, control: 200, channel: 17, on: -5, off: 64 };
    assert_eq!(
        pads::trigger_writes(&pad, new),
        vec![
            set(&at, "padTriggerMode", int(0)),
            set(&at, "padTriggerSend", int(1)),
            set(&at, "padTriggerType", int(1)),
            set(&at, "padTriggerCustom", Value::Bool(true)),
            set(&at, "padTriggerControl", int(127)),
            set(&at, "padTriggerChannel", int(16)),
            set(&at, "padTriggerOn", int(0)),
            set(&at, "padTriggerOff", int(64)),
        ]
    );
    let only_channel = MidiTrigger { channel: 0, ..pad.trigger };
    assert!(pads::trigger_writes(&pad, only_channel).is_empty());
}

#[test]
fn console_wide_writes() {
    let tree = console();
    assert_eq!(pads::selected_bank_write(&tree, 1), Some(set(&[GUI], "selectedBank", int(1))));
    assert_eq!(pads::selected_bank_write(&tree, 8), None);
    assert_eq!(pads::transfer_mode_write(&tree, 2), Some(set(&[SYSTEM], "transferModeType", int(2))));
    assert_eq!(
        pads::remount_pad_storage_write(&tree),
        Some(set(&[SYSTEM], "remountPadStorage", Value::Bool(true)))
    );
    let bare = Node::new("Rodecaster");
    assert_eq!(pads::selected_bank_write(&bare, 0), None);
    assert_eq!(pads::transfer_mode_write(&bare, 0), None);
    assert_eq!(pads::selected_bank(&bare), None);
    assert!(pads::pads(&bare).is_empty());
    assert_eq!(pads::banks(&bare).len(), BANKS);
}

#[test]
fn pad_buttons_are_listed_in_order() {
    let tree = console();
    let buttons = pads::pad_buttons(&tree);
    assert_eq!(buttons.len(), 64);
    assert_eq!(buttons[0].path, vec![0, 35]);
    assert_eq!(buttons.iter().filter(|b| b.pressed).map(|b| b.index).collect::<Vec<_>>(), vec![3]);
}

#[test]
fn default_names() {
    assert_eq!(default_name(PadType::Sound, 16), "Sound 17");
    assert_eq!(default_name(PadType::Effect, 0), "Effect1");
    assert_eq!(default_name(PadType::Other(8), 0), "");
}

#[test]
fn the_simulator_accepts_a_created_pad() {
    let mut session = Session::new(SimulatedConsole::sample());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let tree = session.tree().cloned().expect("tree");
    assert_eq!(pads::pads(&tree).len(), 2);
    let writes = pads::create_pad_writes(&tree, &NewPad::with_defaults(8, PadType::Mixer)).expect("writes");
    let console = session.transport_mut();
    for w in &writes {
        for report in usb::to_reports(&encode(w)).chunks(usb::REPORT_SIZE) {
            console.write_report(report).expect("write");
        }
    }
    assert_eq!(console.received, writes);
    let console_tree = console.tree.as_ref().expect("tree");
    let pad = pads::find_pad(console_tree, 8).expect("pad");
    assert_eq!((pad.kind, pad.name.as_str(), pad.colour), (PadType::Mixer, "Mixer9", 8));
    assert_eq!(pads::banks(console_tree)[1].slots[0].as_ref().map(|p| p.index), Some(8));
}

#[test]
fn real_console_pads_are_consistent() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_STATE") else { return };
    let message = std::fs::read(path).expect("read state file");
    let Ok(Change::FullSync(tree)) = decode(&message) else { panic!("not a full sync") };
    let all = pads::pads(&tree);
    assert!(!all.is_empty());
    for pad in &all {
        assert!(pad.bank().is_some(), "pad {} outside the banks", pad.index);
        assert!(!matches!(pad.colour(), PadColour::Other(_)), "pad {} colour {}", pad.index, pad.colour);
        if pad.kind == PadType::Sound && !pad.file_path.is_empty() {
            assert_eq!(pad.storage_slot(), Some(pad.index as u32 + 1));
        }
    }
}
