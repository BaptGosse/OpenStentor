use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use openstentor_device::SimulatedConsole;
use openstentor_device::pads::ops::{self, FileCopy, FileSource, OpError, PadOperation, Plan};
use openstentor_device::pads::options::{
    self, EffectsEdit, MixerAction, MixerEdit, PadOptions, SoundEdit, SyncAction, TriggerEdit, TriggerMode,
};
use openstentor_device::pads::{self, PadType};
use openstentor_device::transfer::{self, ConsoleFile, Error, Loudness, VolumeKind};
use openstentor_protocol::{Change, Node, Value, apply};

fn tree() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn applied(tree: &Node, changes: &[Change]) -> Node {
    let mut root = Some(tree.clone());
    for change in changes {
        assert!(apply(&mut root, change), "{change:?}");
    }
    root.expect("tree")
}

fn run(tree: &Node, plan: &Plan, placed: &BTreeMap<FileCopy, String>) -> Node {
    let writes = plan.writes(tree, placed).expect("writes");
    applied(tree, &writes.changes)
}

type PadCore = (Vec<(String, Value)>, Vec<(String, FileSource)>);

fn core(tree: &Node, index: i32) -> Option<PadCore> {
    ops::capture(tree, index).map(|c| (c.properties, c.files))
}

fn own_copy(plan: &Plan, to_pad: i32) -> BTreeMap<FileCopy, String> {
    plan.file_copies()
        .into_iter()
        .map(|c| {
            let name = match &c.source {
                FileSource::Console(p) => p.rsplit('/').next().unwrap_or("x.wav").to_string(),
                FileSource::Local(p) => {
                    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                }
            };
            let path = pads::storage_file_path(to_pad, &name);
            (c, path)
        })
        .collect()
}

#[test]
fn copying_an_effect_pad_needs_no_file_and_copies_its_parameters() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Copy { from: 9, to: 40 }).expect("plan");
    assert!(plan.file_copies().is_empty());
    let after = run(&tree, &plan, &BTreeMap::new());
    let copy = pads::find_pad(&after, 40).expect("copy");
    let source = pads::find_pad(&tree, 9).expect("source");
    assert_eq!((copy.kind, &copy.name, copy.colour), (PadType::Effect, &source.name, source.colour));
    let (_, from) = pads::effects_parameters(&tree, 9).expect("source effects");
    let (_, to) = pads::effects_parameters(&after, 40).expect("copied effects");
    for name in ["reverbOn", "echoMix", "pitchShiftSemitones", "distortionIntensity"] {
        assert_eq!(from.prop(name), to.prop(name), "{name}");
    }
    assert_eq!(copy.trigger.control, 40, "a default MIDI control follows the slot");
    assert!(!copy.active);
}

#[test]
fn every_operation_has_an_inverse_that_restores_the_slots() {
    let tree = tree();
    for op in [
        PadOperation::Copy { from: 9, to: 40 },
        PadOperation::Move { from: 9, to: 41 },
        PadOperation::Swap { a: 9, b: 11 },
        PadOperation::Clear { index: 9 },
        PadOperation::Duplicate { from: 9, to: None },
    ] {
        let plan = ops::plan(&tree, &op).expect("plan");
        let after = run(&tree, &plan, &own_copy(&plan, 0));
        let back = ops::plan(&after, &plan.inverse).expect("inverse plan");
        assert!(back.file_copies().is_empty(), "{op:?}: files stay in their own folders");
        let restored = run(&after, &back, &BTreeMap::new());
        assert_eq!(core(&restored, 9), core(&tree, 9), "{op:?}");
        for slot in plan.slots() {
            assert_eq!(core(&restored, slot), core(&tree, slot), "{op:?} slot {slot}");
        }
    }
}

#[test]
fn a_moved_sound_gets_its_own_copy_in_the_new_folder() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Move { from: 0, to: 20 }).expect("plan");
    let copies = plan.file_copies();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].to_pad, 20);
    assert_eq!(copies[0].source, FileSource::Console("/Application/emmc-data/pads/1/sound.wav".into()));

    let missing = plan.writes(&tree, &BTreeMap::new()).expect("writes");
    assert!(missing.changes.is_empty() && missing.applied.is_empty());
    assert_eq!(missing.skipped, vec![20, 0], "the pad is not emptied when its file did not move");

    let placed = own_copy(&plan, 20);
    let after = run(&tree, &plan, &placed);
    let moved = pads::find_pad(&after, 20).expect("moved");
    assert_eq!(moved.file_path, "/Application/emmc-data/pads/21/sound.wav");
    assert_eq!(moved.name, "Applause");
    assert!(pads::find_pad(&after, 0).is_none());
}

#[test]
fn a_pad_whose_file_is_in_its_own_folder_needs_no_copy() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Clear { index: 3 }).expect("plan");
    let after = run(&tree, &plan, &BTreeMap::new());
    assert!(pads::find_pad(&after, 3).is_none());
    let back = ops::plan(&after, &plan.inverse).expect("inverse");
    assert!(back.file_copies().is_empty());
    let restored = run(&after, &back, &BTreeMap::new());
    assert_eq!(
        pads::find_pad(&restored, 3).map(|p| p.file_path),
        pads::find_pad(&tree, 3).map(|p| p.file_path)
    );
}

#[test]
fn replacing_a_pad_of_the_same_type_edits_it_in_place() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Copy { from: 0, to: 1 }).expect("plan");
    let writes = plan.writes(&tree, &own_copy(&plan, 1)).expect("writes");
    assert!(
        !writes.changes.iter().any(|c| matches!(c, Change::ChildRemoved { .. } | Change::ChildAdded { .. }))
    );
    let after = applied(&tree, &writes.changes);
    assert_eq!(pads::find_pad(&after, 1).map(|p| p.name), Some("Applause".into()));
}

#[test]
fn a_swap_exchanges_types_and_files() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Swap { a: 0, b: 9 }).expect("plan");
    let after = run(&tree, &plan, &own_copy(&plan, 9));
    assert_eq!(pads::find_pad(&after, 0).map(|p| p.kind), Some(PadType::Effect));
    let sound = pads::find_pad(&after, 9).expect("sound");
    assert_eq!((sound.kind, sound.name.as_str()), (PadType::Sound, "Applause"));
    assert_eq!(sound.storage_slot(), Some(10));
    assert!(pads::effects_parameters(&after, 0).is_some());
}

#[test]
fn im12_an_effect_pad_gives_way_first_only_when_effects_are_written_after_it() {
    let tree = tree();
    let nothing = BTreeMap::new();
    let swap = ops::plan(&tree, &PadOperation::Swap { a: 9, b: 0 }).expect("plan");
    assert_eq!(swap.effect_giving_way(&tree, &nothing), None, "the file of the sound is not in place yet");
    let placed = own_copy(&swap, 9);
    let (index, removal) = swap.effect_giving_way(&tree, &placed).expect("pad 9 goes first");
    assert_eq!(index, 9);
    let mut after = applied(&tree, &[removal]);
    assert!(pads::find_pad(&after, 9).is_none() && swap.effect_giving_way(&after, &placed).is_none());

    let (path, _) = pads::effects_parameters(&after, 9).expect("effects");
    let (child, list) = path.split_last().expect("path");
    after.at_mut(list).expect("list").children.remove(*child);
    let wanted = ops::capture(&tree, 9).expect("effect pad").effects;
    let end = run(&after, &swap, &placed);
    let moved = ops::capture(&end, 0).expect("effect pad in the other slot");
    assert_eq!((moved.kind(), moved.effects), (PadType::Effect, wanted));
    assert_eq!(pads::find_pad(&end, 9).map(|p| p.kind), Some(PadType::Sound));

    let reverse = ops::plan(&tree, &PadOperation::Swap { a: 0, b: 9 }).expect("plan");
    assert_eq!(reverse.effect_giving_way(&tree, &own_copy(&reverse, 9)), None, "its effects come last");
    let clear = ops::plan(&tree, &PadOperation::Clear { index: 9 }).expect("plan");
    assert_eq!(clear.effect_giving_way(&tree, &nothing), None);
}

#[test]
fn im14_the_sounds_a_plan_takes_away_are_named_and_their_undo_uses_the_copies() {
    let tree = tree();
    let path = pads::find_pad(&tree, 0).expect("pad 0").file_path;
    let left = |operation: PadOperation| ops::plan(&tree, &operation).expect("plan").files_left(&tree);
    let gone = vec![(0, path.clone())];
    assert_eq!(left(PadOperation::Clear { index: 0 }), gone);
    assert_eq!(left(PadOperation::Move { from: 0, to: 20 }), gone);
    assert_eq!(left(PadOperation::Copy { from: 9, to: 0 }), gone);
    let new = pads::NewPad::with_defaults(0, PadType::Effect);
    assert_eq!(left(PadOperation::Make(new)), gone);
    assert!(left(PadOperation::Clear { index: 9 }).is_empty(), "an effect pad has no sound");
    assert!(left(PadOperation::Copy { from: 0, to: 20 }).is_empty(), "the sound stays on its pad");

    let copy = std::path::PathBuf::from("/cache/kept/1/applause.wav");
    let kept = BTreeMap::from([(path, copy.clone())]);
    let plan = ops::plan(&tree, &PadOperation::Clear { index: 0 }).expect("plan").keeping(&kept);
    let after = run(&tree, &plan, &BTreeMap::new());
    let undo = ops::plan(&after, &plan.inverse).expect("undo");
    assert_eq!(undo.file_copies(), [FileCopy { source: FileSource::Local(copy), to_pad: 0 }]);
}

#[test]
fn im14_a_new_pad_made_by_an_operation_is_the_one_of_the_official_application() {
    let tree = tree();
    for kind in [PadType::Effect, PadType::Mixer, PadType::Trigger, PadType::Sound] {
        for index in [0, 9, 40] {
            let new = pads::NewPad::with_defaults(index, kind);
            let old = pads::find_pad(&tree, index);
            if old.as_ref().is_some_and(|p| p.kind == kind) {
                continue;
            }
            let official = match &old {
                Some(old) => pads::replace_pad_writes(&tree, old, &new),
                None => pads::create_pad_writes(&tree, &new),
            };
            let official = applied(&tree, &official.expect("writes"));
            let plan = ops::plan(&tree, &PadOperation::Make(new)).expect("plan");
            let made = run(&tree, &plan, &BTreeMap::new());
            assert_eq!(core(&made, index), core(&official, index), "{kind:?} {index}");
            assert_eq!(
                pads::effects_parameters(&made, index).is_some(),
                kind == PadType::Effect || pads::effects_parameters(&tree, index).is_some(),
            );
        }
    }
}

#[test]
fn duplicate_picks_the_first_free_slot_after_the_source() {
    let tree = tree();
    let plan = ops::plan(&tree, &PadOperation::Duplicate { from: 0, to: None }).expect("plan");
    assert_eq!(plan.slots(), vec![17]);
    assert_eq!(
        ops::plan(&tree, &PadOperation::Duplicate { from: 0, to: Some(1) }).err(),
        Some(OpError::Occupied(1))
    );
    assert_eq!(ops::first_free_in_bank(&tree, 2), Some(17));
}

#[test]
fn operation_errors_are_typed() {
    let tree = tree();
    assert_eq!(ops::plan(&tree, &PadOperation::Copy { from: 0, to: 0 }).err(), Some(OpError::SameSlot));
    assert_eq!(
        ops::plan(&tree, &PadOperation::Copy { from: 64, to: 0 }).err(),
        Some(OpError::OutOfRange(64))
    );
    assert_eq!(ops::plan(&tree, &PadOperation::Clear { index: 30 }).err(), Some(OpError::Empty(30)));
    assert_eq!(ops::plan(&tree, &PadOperation::Swap { a: 30, b: 31 }).err(), Some(OpError::Empty(30)));
}

#[test]
fn typed_options_expose_known_values_and_list_the_rest() {
    let tree = tree();
    let Some(PadOptions::Sound(sound)) = options::options(&tree, 4) else { panic!("sound pad") };
    assert_eq!(sound.play_mode, pads::PlayMode::OneShot);
    let Some(PadOptions::Mixer(mixer)) = options::options(&tree, 11) else { panic!("mixer pad") };
    assert_eq!(mixer.action, MixerAction::Censor);
    assert_eq!(mixer.trigger_mode, TriggerMode::Momentary);
    let Some(PadOptions::Sync(sync)) = options::options(&tree, 58) else { panic!("sync pad") };
    assert_eq!(sync.action, SyncAction::Scene(1));
    let Some(PadOptions::Sync(first)) = options::options(&tree, 57) else { panic!("sync pad") };
    assert_eq!(first.action, SyncAction::Input(3));
    let Some(PadOptions::Effects(fx)) = options::options(&tree, 8) else { panic!("effect pad") };
    assert!(
        fx.unknown.iter().all(|u| u.name != "reverbModel" && u.name != "robotMix" && u.name != "robotLevel")
    );
    assert!(fx.reverb.size < options::REVERB_SIZES && fx.robot_voice < options::ROBOT_VOICES);
    assert!((0.0..=1.0).contains(&fx.robot_level));
    assert!(options::options(&tree, 30).is_none());
    for raw in 0..32 {
        assert_eq!(SyncAction::from_raw(raw).raw(), raw);
    }
}

#[test]
fn typed_writes_change_only_what_was_asked_and_refuse_the_wrong_type() {
    let tree = tree();
    let sound = pads::find_pad(&tree, 0).expect("sound");
    let writes = options::sound_writes(&sound, &SoundEdit { looped: Some(true), ..SoundEdit::default() })
        .expect("writes");
    assert_eq!(writes.len(), 1);
    assert!(options::sound_writes(&sound, &SoundEdit::default()).expect("no change").is_empty());
    let mixer = pads::find_pad(&tree, 11).expect("mixer");
    assert!(options::sound_writes(&mixer, &SoundEdit::default()).is_err());
    let edit = MixerEdit { fade_in_seconds: Some(99.0), gain_db: Some(-40.0), ..MixerEdit::default() };
    let writes = options::mixer_writes(&mixer, &edit).expect("writes");
    let values: Vec<(String, Value)> = writes
        .iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { name, value, .. } => Some((name.clone(), value.clone())),
            _ => None,
        })
        .collect();
    assert!(values.contains(&("padMixerFadeInSeconds".into(), Value::Double(5.0))));
    assert!(values.contains(&("padGain".into(), Value::Double(-24.0))));

    let fx = options::effects_writes(
        &tree,
        9,
        &EffectsEdit { echo_mix: Some(7.0), pitch_shift_semitones: Some(-40.0), ..EffectsEdit::default() },
    )
    .expect("effects");
    assert!(fx.iter().all(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "echoMix" || name == "pitchShiftSemitones")));
    assert!(options::effects_writes(&tree, 0, &EffectsEdit::default()).is_err());

    let trigger_pad = pads::pads(&tree).into_iter().find(|p| p.kind == PadType::Trigger);
    if let Some(pad) = trigger_pad {
        let w =
            options::trigger_edit_writes(&pad, &TriggerEdit { channel: Some(99), ..TriggerEdit::default() })
                .expect("writes");
        assert!(w.iter().any(|c| matches!(c, Change::PropertyChanged { value: Value::Int(16), .. })));
    }
}

#[test]
fn the_reverb_size_and_the_robot_voice_are_written_as_the_console_reports_them() {
    let tree = tree();
    let Some(PadOptions::Effects(fx)) = options::options(&tree, 8) else { panic!("effect pad") };
    let same = EffectsEdit {
        reverb_size: Some(fx.reverb.size),
        robot_voice: Some(fx.robot_voice),
        ..EffectsEdit::default()
    };
    assert!(
        options::effects_writes(&tree, 8, &same).expect("effects").is_empty(),
        "no write when nothing changes"
    );

    let other_size = (fx.reverb.size + 1) % options::REVERB_SIZES;
    let other_voice = (fx.robot_voice + 1) % options::ROBOT_VOICES;
    let edit = EffectsEdit {
        reverb_size: Some(other_size),
        robot_voice: Some(other_voice),
        ..EffectsEdit::default()
    };
    let writes = options::effects_writes(&tree, 8, &edit).expect("effects");
    let named: Vec<(&str, &Value)> = writes
        .iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { name, value, .. } => Some((name.as_str(), value)),
            _ => None,
        })
        .collect();
    assert_eq!(named.len(), 2, "{named:?}");
    assert!(named.contains(&("reverbModel", &Value::Double(options::reverb_model(other_size)))));
    assert!(named.contains(&("robotMix", &Value::Double(options::robot_mix(other_voice)))));

    let beyond = EffectsEdit { reverb_size: Some(40), robot_voice: Some(40), ..EffectsEdit::default() };
    let values: Vec<f64> = options::effects_writes(&tree, 8, &beyond)
        .expect("effects")
        .iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { value, .. } => value.as_f64(),
            _ => None,
        })
        .collect();
    assert!(values.iter().all(|v| *v <= 0.81), "positions are clamped to the last one: {values:?}");
}

#[test]
fn reverb_sizes_and_robot_voices_keep_the_console_positions() {
    for size in 0..options::REVERB_SIZES {
        assert_eq!(options::reverb_size(options::reverb_model(size)), size);
    }
    for voice in 0..options::ROBOT_VOICES {
        assert_eq!(options::robot_voice(options::robot_mix(voice)), voice);
    }
    assert!(
        (options::reverb_model(3) - 0.6).abs() < 1e-6 && (options::robot_mix(2) - 2.0 / 3.0).abs() < 1e-6
    );
    assert_eq!((options::reverb_size(-1.0), options::reverb_size(7.0)), (0, options::REVERB_SIZES - 1));
    assert_eq!((options::robot_voice(-1.0), options::robot_voice(7.0)), (0, options::ROBOT_VOICES - 1));
}

fn write_wav(path: &Path, frames: usize, seed: u8) {
    let mut bytes = transfer::wav_header((frames * 6) as u32).to_vec();
    bytes.extend((0..frames * 6).map(|i| (i as u8).wrapping_mul(seed)));
    fs::write(path, bytes).expect("write wav");
}

fn volume(dir: &Path) -> std::path::PathBuf {
    let root = dir.join("volume");
    for n in ["1", "2", "9"] {
        fs::create_dir_all(root.join("pads").join(n)).expect("folder");
    }
    fs::create_dir_all(root.join("pads").join("notapad")).expect("folder");
    root
}

#[test]
fn listing_unused_files_and_guarded_deletion() {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = volume(dir.path());
    write_wav(&root.join("pads/1/used.wav"), 10, 3);
    write_wav(&root.join("pads/1/old.wav"), 10, 5);
    write_wav(&root.join("pads/2/other.wav"), 10, 7);
    write_wav(&root.join("pads/notapad/x.wav"), 10, 7);
    fs::write(root.join("secret.txt"), "x").expect("file");

    let files = transfer::list_volume_files(&root).expect("list");
    let paths: Vec<&str> = files.iter().map(|f| f.console_path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "/Application/emmc-data/pads/1/old.wav",
            "/Application/emmc-data/pads/1/used.wav",
            "/Application/emmc-data/pads/2/other.wav"
        ]
    );
    let referenced: BTreeSet<String> = ["/Application/emmc-data/pads/1/USED.wav".to_string()].into();
    let unused: Vec<String> = transfer::unused_files(&files, &referenced)
        .into_iter()
        .map(|f: ConsoleFile| f.console_path)
        .collect();
    assert_eq!(unused, ["/Application/emmc-data/pads/1/old.wav", "/Application/emmc-data/pads/2/other.wav"]);

    for refused in [
        "/Application/emmc-data/pads/1/used.wav",
        "/Application/emmc-data/pads/1/../2/other.wav",
        "/Application/emmc-data/pads/0/x.wav",
        "/Application/emmc-data/pads/65/x.wav",
        "/Application/emmc-data/pads/1",
        "/Application/emmc-data/pads/1/",
        "/Application/emmc-data/other.wav",
        "/etc/passwd",
        "pads/1/old.wav",
    ] {
        assert!(
            matches!(transfer::delete_volume_file(&root, refused, &referenced), Err(Error::Refused(_))),
            "{refused}"
        );
    }
    assert!(root.join("pads/1/old.wav").exists() && root.join("secret.txt").exists());

    let freed = transfer::delete_volume_file(&root, "/Application/emmc-data/pads/1/old.wav", &referenced)
        .expect("delete");
    assert_eq!(freed, 44 + 60);
    assert!(!root.join("pads/1/old.wav").exists());
    assert!(root.join("pads/1/used.wav").exists());
    assert!(
        transfer::delete_volume_file(&root, "/Application/emmc-data/pads/1/old.wav", &referenced).is_err()
    );
}

#[test]
fn identical_files_are_reused_and_copies_are_verified() {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = volume(dir.path());
    let source = dir.path().join("a.wav");
    write_wav(&source, 100, 3);
    let (first, reused) = transfer::place_file(&root, 1, &source, "Jingle", true).expect("place");
    assert!(!reused);
    let (second, reused) = transfer::place_file(&root, 1, &source, "Jingle", true).expect("place again");
    assert!(reused);
    assert_eq!(first.console_path, second.console_path);
    let (third, reused) = transfer::place_file(&root, 1, &source, "Jingle", false).expect("forced copy");
    assert!(!reused);
    assert_ne!(third.file_name, first.file_name);
    assert_eq!(
        transfer::identical_file(&root, 1, &source).expect("search").as_deref(),
        Some(first.file_name.as_str())
    );
    assert_eq!(transfer::identical_file(&root, 0, &source).expect("search"), None);

    transfer::verify_copy(&source, &first.volume_path).expect("same content");
    let other = dir.path().join("b.wav");
    write_wav(&other, 100, 5);
    assert!(matches!(transfer::verify_copy(&source, &other), Err(Error::Verify(_))));
    write_wav(&other, 101, 3);
    assert!(matches!(transfer::verify_copy(&source, &other), Err(Error::Verify(_))));
    transfer::discard_own_file(&root, &third).expect("discard");
    assert!(!third.volume_path.exists() && first.volume_path.exists());
}

#[test]
fn copying_out_resumes_a_partial_file_and_never_writes_the_source() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("recording.wav");
    write_wav(&source, 600_000, 11);
    let original = fs::read(&source).expect("read");
    let destination = dir.path().join("out/recording.wav");
    let sha = transfer::sha256_hex(&source).expect("hash");

    let stop = AtomicBool::new(false);
    let mut calls = 0;
    let cancelled = || stop.load(Ordering::SeqCst);
    let result = transfer::copy_out(&source, &destination, true, None, &cancelled, &mut |done, _| {
        calls += 1;
        if done >= 1 << 20 {
            stop.store(true, Ordering::SeqCst);
        }
    });
    assert_eq!(result, Err(Error::Cancelled));
    let partial = transfer::partial_path(&destination);
    let kept = fs::metadata(&partial).expect("partial kept").len();
    assert!(kept >= 1 << 20 && kept < original.len() as u64 && calls > 0);
    assert!(!destination.exists());

    let copied = transfer::copy_out(&source, &destination, true, Some(&sha), &|| false, &mut |_, _| {})
        .expect("resume");
    assert_eq!(copied.resumed_from, kept);
    assert_eq!(copied.sha256, sha);
    assert_eq!(fs::read(&destination).expect("read"), original);
    assert!(!partial.exists());
    assert_eq!(fs::read(&source).expect("read"), original);

    let wrong = transfer::copy_out(
        &source,
        &dir.path().join("w.wav"),
        false,
        Some(&"0".repeat(64)),
        &|| false,
        &mut |_, _| {},
    );
    assert!(matches!(wrong, Err(Error::Verify(_))));
    assert!(!dir.path().join("w.wav").exists());
}

#[test]
fn a_damaged_partial_file_is_started_over() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("a.wav");
    write_wav(&source, 50_000, 13);
    let destination = dir.path().join("a-copy.wav");
    fs::write(transfer::partial_path(&destination), vec![0xAAu8; 5000]).expect("partial");
    let copied =
        transfer::copy_out(&source, &destination, true, None, &|| false, &mut |_, _| {}).expect("copy");
    assert_eq!(copied.resumed_from, 0);
    assert_eq!(fs::read(&destination).expect("read"), fs::read(&source).expect("read"));
}

#[test]
fn volume_paths_stay_inside_the_volume() {
    let root = Path::new("/mnt/x");
    assert_eq!(
        transfer::volume_relative(root, "RODECaster/1 - 2026/a.wav").expect("path"),
        root.join("RODECaster/1 - 2026/a.wav")
    );
    for bad in ["", "/a", "a//b", "../a", "a/../b", "a/./b", "a\\b"] {
        assert!(transfer::volume_relative(root, bad).is_err(), "{bad:?}");
    }
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir(dir.path().join("sub")).expect("dir");
    fs::write(dir.path().join("sub/a.wav"), [1, 2, 3]).expect("file");
    let entries = transfer::list_dir(dir.path(), "").expect("list");
    assert_eq!(entries.len(), 1);
    assert!(entries[0].is_dir);
    assert_eq!(transfer::list_dir(dir.path(), "sub").expect("list")[0].size, 3);
}

#[test]
fn the_sd_card_is_entered_with_mode_one_and_left_without_a_remount() {
    let tree = tree();
    let on = transfer::enter_volume_writes(&tree, VolumeKind::SdCard).expect("enter");
    assert_eq!(on.len(), 1);
    assert!(
        matches!(&on[0], Change::PropertyChanged { name, value: Value::Int(1), .. } if name == "transferModeType")
    );
    let off = transfer::leave_volume_writes(&tree, VolumeKind::SdCard);
    assert_eq!(off.len(), 1);
    assert!(!VolumeKind::SdCard.writable() && VolumeKind::PadStorage.writable());
    let pad_off = transfer::leave_volume_writes(&tree, VolumeKind::PadStorage);
    assert!(
        pad_off
            .iter()
            .any(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "remountPadStorage"))
    );
}

#[test]
fn a_batch_creates_each_new_sound_pad_once() {
    let tree = tree();
    let writes =
        transfer::enter_batch_writes(&tree, &[(30, "One".into()), (31, "Two".into())]).expect("enter");
    let after = applied(&tree, &writes);
    assert_eq!(pads::find_pad(&after, 30).map(|p| p.name), Some("One".into()));
    assert_eq!(pads::find_pad(&after, 31).map(|p| p.name), Some("Two".into()));
    assert!(transfer::enter_batch_writes(&tree, &[(9, "Effect".into())]).is_err());
}

#[test]
fn loudness_is_measured_then_applied_linearly() {
    let stderr = "[Parsed_loudnorm_0 @ 0x1] \n{\n\t\"input_i\" : \"-27.61\",\n\t\"input_tp\" : \"-4.47\",\n\t\"input_lra\" : \"18.06\",\n\t\"input_thresh\" : \"-39.20\",\n\t\"output_i\" : \"-16.58\",\n\t\"target_offset\" : \"0.58\"\n}\n";
    let m = transfer::parse_loudnorm(stderr).expect("measure");
    assert_eq!((m.input_i, m.input_tp, m.target_offset), (-27.61, -4.47, 0.58));
    assert!(transfer::parse_loudnorm("{\"input_i\":\"-inf\",\"input_tp\":\"-inf\",\"input_lra\":\"0\",\"input_thresh\":\"-70\",\"target_offset\":\"0\"}").is_none());
    assert!(transfer::parse_loudnorm("no json here").is_none());
    let target = Loudness::DEFAULT;
    assert_eq!((target.target_lufs, target.true_peak_db), (-16.0, -1.5));
    assert_eq!(transfer::loudness_measure_filter(target), "loudnorm=I=-16:TP=-1.5:LRA=11:print_format=json");
    let filter = transfer::loudness_filter(target, &m);
    assert!(
        filter.contains("measured_I=-27.61")
            && filter.contains("offset=0.58")
            && filter.ends_with("linear=true")
    );
    assert_eq!(Loudness::new(-99.0, 5.0), Loudness { target_lufs: -40.0, true_peak_db: 0.0 });
    assert_eq!(Loudness::new(f64::NAN, f64::NAN), Loudness::DEFAULT);
    assert!(transfer::RenderSettings::NONE.is_identity());
}

#[test]
fn ffmpeg_normalises_to_the_target_when_installed() {
    if transfer::find_program("ffmpeg").is_none() {
        eprintln!("ffmpeg is not installed: skipped");
        return;
    }
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("quiet.wav");
    let mut data = Vec::new();
    for i in 0..96_000 {
        let v = ((i as f64 * 0.07).sin() * 80_000.0) as i32;
        let b = v.to_le_bytes();
        data.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
    }
    let mut bytes = transfer::wav_header(data.len() as u32).to_vec();
    bytes.extend_from_slice(&data);
    fs::write(&source, bytes).expect("write");
    let output = dir.path().join("loud.wav");
    let settings =
        transfer::RenderSettings { speed: transfer::Speed::NORMAL, loudness: Some(Loudness::DEFAULT) };
    transfer::render_with(&source, &output, &settings).expect("render");
    let ffmpeg = transfer::find_program("ffmpeg").expect("ffmpeg");
    let measured = transfer::measure_loudness(&ffmpeg, &output, None, Loudness::DEFAULT).expect("measure");
    assert!((measured.input_i + 16.0).abs() < 1.5, "{} LUFS", measured.input_i);
    assert!(measured.input_tp <= -1.0, "{} dBTP", measured.input_tp);
}
