use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use openstentor_device::pads::{self, PadType};
use openstentor_device::transfer::{self, Error, Gadget, Storage, WavFormat};
use openstentor_device::{Session, SimulatedConsole, SimulatedVolume};
use openstentor_protocol::{Change, Node, Value};

fn connect(console: SimulatedConsole) -> Session<SimulatedConsole> {
    let mut session = Session::new(console);
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn send(session: &mut Session<SimulatedConsole>, changes: Vec<Change>) {
    for change in changes {
        session.send_change(change).expect("send");
    }
    session.drain(Duration::from_millis(5)).expect("drain");
}

fn tree(session: &Session<SimulatedConsole>) -> Node {
    session.tree().expect("tree").clone()
}

fn system_prop(tree: &Node, name: &str) -> Option<Value> {
    tree.find("SYSTEM").and_then(|(_, n)| n.prop(name).cloned())
}

fn system_path(tree: &Node) -> Vec<usize> {
    tree.find("SYSTEM").expect("SYSTEM").0
}

fn console_wav(path: &Path, frames: u32) {
    let data = vec![7u8; (frames * 6) as usize];
    let mut bytes = transfer::wav_header(data.len() as u32).to_vec();
    bytes.extend_from_slice(&data);
    fs::write(path, bytes).expect("write wav");
}

fn pcm16_mono_wav(path: &Path, rate: u32, frames: u32) {
    let data_len = frames * 2;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..frames {
        let v = ((i as f32 * 0.05).sin() * 8000.0) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(path, b).expect("write wav");
}

#[test]
fn pad_names_come_from_the_file_unless_typed() {
    let file = Path::new("/music/Big_Applause.mp3");
    assert_eq!(transfer::pad_name(16, "", file), "Big Applause");
    assert_eq!(transfer::pad_name(16, "Sound 17", file), "Big Applause");
    assert_eq!(transfer::pad_name(16, "Sound17", file), "Big Applause");
    assert_eq!(transfer::pad_name(16, "  Intro ", file), "Intro");
    assert_eq!(transfer::pad_name(3, "", Path::new("/x/.wav")), ".wav");
    assert_eq!(transfer::pad_name(3, "", Path::new("/")), "Sound 4");
    assert_eq!(transfer::pad_name(0, &"x".repeat(50), file).chars().count(), 32);
}

#[test]
fn file_names_never_reuse_an_existing_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    assert_eq!(transfer::free_file_name(&dir.path().join("missing"), "Jingle").expect("name"), "Jingle.wav");
    fs::write(dir.path().join("JINGLE.WAV"), b"old").expect("write");
    fs::write(dir.path().join("Jingle_2.wav"), b"old").expect("write");
    assert_eq!(transfer::free_file_name(dir.path(), "Jingle").expect("name"), "Jingle_3.wav");
}

#[test]
fn entering_creates_a_sound_pad_in_an_empty_slot() {
    let session = connect(SimulatedConsole::realistic());
    let tree = tree(&session);
    let empty = (0..64).find(|i| pads::find_pad(&tree, *i).is_none()).expect("an empty slot");
    let writes = transfer::enter_writes(&tree, empty, "Jingle").expect("writes");
    assert_eq!(
        writes[0],
        Change::PropertyChanged {
            path: system_path(&tree),
            name: "transferModeType".into(),
            value: Value::Int(2)
        }
    );
    assert!(matches!(writes[1], Change::ChildAdded { .. }));
    let mut after = Some(tree.clone());
    for w in &writes {
        openstentor_protocol::apply(&mut after, w);
    }
    let pad = pads::find_pad(after.as_ref().expect("tree"), empty).expect("created");
    assert_eq!((pad.kind, pad.name.as_str()), (PadType::Sound, "Jingle"));
    assert_eq!(pad.envelope.stop, 1.0);
}

#[test]
fn entering_keeps_sound_pads_and_refuses_other_types() {
    let session = connect(SimulatedConsole::realistic());
    let tree = tree(&session);
    let all = pads::pads(&tree);
    let sound = all.iter().find(|p| p.kind == PadType::Sound).expect("a sound pad");
    assert_eq!(transfer::enter_writes(&tree, sound.index, "x").expect("writes").len(), 1);
    if let Some(other) = all.iter().find(|p| !matches!(p.kind, PadType::Sound | PadType::Empty)) {
        assert!(matches!(transfer::enter_writes(&tree, other.index, "x"), Err(Error::InvalidPad(_))));
    }
    assert!(matches!(transfer::enter_writes(&tree, 64, "x"), Err(Error::InvalidPad(_))));
    assert!(matches!(transfer::enter_writes(&tree, -1, "x"), Err(Error::InvalidPad(_))));
}

#[test]
fn finishing_points_the_pad_at_the_file_then_leaves() {
    let session = connect(SimulatedConsole::realistic());
    let tree = tree(&session);
    let sound = pads::pads(&tree).into_iter().find(|p| p.kind == PadType::Sound).expect("a sound pad");
    let path = pads::storage_file_path(sound.index, "Jingle.wav");
    let writes = transfer::finish_writes(&tree, sound.index, Some((&path, "Jingle")));
    let system = system_path(&tree);
    let prop = |p: &[usize], name: &str, value: Value| Change::PropertyChanged {
        path: p.to_vec(),
        name: name.into(),
        value,
    };
    assert_eq!(
        writes,
        vec![
            prop(&sound.path, "padFilePath", Value::String(path.clone())),
            prop(&sound.path, "padName", Value::String("Jingle".into())),
            prop(&system, "remountPadStorage", Value::Bool(true)),
            prop(&system, "transferModeType", Value::Int(0)),
        ]
    );
    assert_eq!(transfer::finish_writes(&tree, sound.index, None), transfer::leave_writes(&tree));
    assert_eq!(transfer::leave_writes(&tree).len(), 2);
}

#[test]
fn a_file_reaches_the_simulated_console_end_to_end() {
    let dir = tempfile::tempdir().expect("temp dir");
    let volume = SimulatedVolume::new(dir.path().join("volume")).expect("volume");
    let mut session = connect(SimulatedConsole::realistic().with_volume(volume.clone()));
    let mut storage = volume.clone();
    assert_eq!(storage.attach(Duration::from_millis(30), &|| false).err(), Some(Error::VolumeNotFound));

    let source = dir.path().join("jingle.wav");
    console_wav(&source, 4800);
    let t = tree(&session);
    let index = (0..64).find(|i| pads::find_pad(&t, *i).is_none()).expect("an empty slot");
    send(&mut session, transfer::enter_writes(&t, index, "Jingle").expect("enter"));
    assert!(volume.is_exposed());
    assert_eq!(transfer::transfer_mode(&tree(&session)), Some(2));

    let mounted = storage.attach(Duration::from_secs(1), &|| false).expect("attach");
    let root = mounted.root().expect("root");
    assert!(volume.is_mounted());
    let placed = transfer::copy_to_volume(root, index, &source, "Jingle").expect("copy");
    let again = transfer::copy_to_volume(root, index, &source, "Jingle").expect("copy");
    assert_eq!(placed.file_name, "Jingle.wav");
    assert_eq!(again.file_name, "Jingle_2.wav");
    assert_eq!(placed.console_path, pads::storage_file_path(index, "Jingle.wav"));
    storage.detach().expect("detach");

    let t = tree(&session);
    send(&mut session, transfer::finish_writes(&t, index, Some((&placed.console_path, "Jingle"))));
    assert!(!volume.is_exposed());
    assert_eq!(volume.ejected_while_mounted(), 0);
    assert_eq!(volume.remounts(), 1);
    let t = tree(&session);
    assert_eq!(transfer::transfer_mode(&t), Some(0));
    assert_eq!(system_prop(&t, "remountPadStorage"), Some(Value::Bool(false)));
    let pad = pads::find_pad(&t, index).expect("pad");
    assert_eq!(pad.file_path, placed.console_path);
    let file = volume.file(&pad.file_path).expect("file");
    assert_eq!(fs::read(&file).expect("read"), fs::read(&source).expect("read"));
    assert_eq!(
        transfer::wav_format(&file).expect("read"),
        Some(WavFormat::CONSOLE),
        "the copied file keeps the console format"
    );
}

#[test]
fn leaving_while_mounted_is_detected() {
    let dir = tempfile::tempdir().expect("temp dir");
    let volume = SimulatedVolume::new(dir.path()).expect("volume");
    let mut session = connect(SimulatedConsole::realistic().with_volume(volume.clone()));
    let t = tree(&session);
    let sound = pads::pads(&t).into_iter().find(|p| p.kind == PadType::Sound).expect("a sound pad");
    send(&mut session, transfer::enter_writes(&t, sound.index, "x").expect("enter"));
    let mut storage = volume.clone();
    storage.attach(Duration::from_secs(1), &|| false).expect("attach");
    let mounted = storage.attach(Duration::from_secs(1), &|| false).expect("attach again");
    send(&mut session, transfer::leave_writes(&t));
    assert_eq!(volume.ejected_while_mounted(), 1);
    assert!(!volume.is_mounted());
    assert!(matches!(mounted.root(), Err(Error::Replaced(_))), "what was mounted is no longer trusted");
}

#[test]
fn attaching_can_be_cancelled() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut volume = SimulatedVolume::new(dir.path()).expect("volume");
    assert_eq!(volume.attach(Duration::from_secs(5), &|| true).err(), Some(Error::Cancelled));
}

#[test]
fn copies_go_only_to_pad_storage() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("a.wav");
    console_wav(&source, 10);
    let elsewhere = dir.path().join("stick");
    fs::create_dir_all(elsewhere.join("music")).expect("dir");
    assert!(matches!(transfer::copy_to_volume(&elsewhere, 0, &source, "a"), Err(Error::NotPadStorage(_))));
    fs::create_dir_all(elsewhere.join("pads/notes")).expect("dir");
    assert!(!transfer::looks_like_pad_storage(&elsewhere));
    fs::create_dir_all(elsewhere.join("pads/3")).expect("dir");
    assert!(transfer::looks_like_pad_storage(&elsewhere));
    let placed = transfer::copy_to_volume(&elsewhere, 63, &source, "My sound!").expect("copy");
    assert_eq!(placed.volume_path, elsewhere.join("pads/64/My_sound.wav"));
    assert!(matches!(transfer::copy_to_volume(&elsewhere, 64, &source, "a"), Err(Error::InvalidPad(_))));
}

#[test]
fn the_console_volume_is_found_in_lsblk_output() {
    let unmounted = r#"{"blockdevices":[
        {"path":"/dev/nvme0n1","type":"disk","model":"Some SSD","vendor":null,"fstype":null,"mountpoint":null,
         "children":[{"path":"/dev/nvme0n1p1","type":"part","model":null,"vendor":null,"fstype":"vfat","mountpoint":"/boot/efi"}]},
        {"path":"/dev/sdb","type":"disk","model":"File-Stor Gadget","vendor":"Linux   ","fstype":"vfat","mountpoint":null}
    ]}"#;
    assert_eq!(
        transfer::find_gadgets(unmounted).expect("parse"),
        [Gadget { device: "/dev/sdb".into(), mountpoint: None }]
    );
    let partitioned = r#"{"blockdevices":[
        {"path":"/dev/sdc","type":"disk","model":"File-Stor Gadget","vendor":"Linux","fstype":null,"mountpoint":null,
         "children":[{"path":"/dev/sdc1","type":"part","model":null,"vendor":null,"fstype":"vfat","mountpoint":"/run/media/u/RODE"}]}
    ]}"#;
    assert_eq!(
        transfer::find_gadgets(partitioned).expect("parse"),
        [Gadget { device: "/dev/sdc1".into(), mountpoint: Some(PathBuf::from("/run/media/u/RODE")) }]
    );
    let not_ready = r#"{"blockdevices":[{"path":"/dev/sdb","type":"disk","model":"File-Stor Gadget","vendor":"Linux","fstype":null,"mountpoint":null}]}"#;
    assert!(transfer::find_gadgets(not_ready).expect("parse").is_empty());
    let other_vendor = r#"{"blockdevices":[{"path":"/dev/sdb","type":"disk","model":"File-Stor Gadget","vendor":"Acme","fstype":"vfat","mountpoint":"/x"}]}"#;
    assert!(transfer::find_gadgets(other_vendor).expect("parse").is_empty());
    let two = r#"{"blockdevices":[
        {"path":"/dev/sdb","type":"disk","model":"File-Stor Gadget","vendor":"Linux","fstype":"vfat","mountpoint":null},
        {"path":"/dev/sdd","type":"disk","model":"File-Stor Gadget","vendor":"Linux","fstype":"vfat","mountpoint":null}
    ]}"#;
    assert_eq!(transfer::find_gadgets(two).expect("parse").len(), 2, "one for each console");
    assert!(transfer::find_gadgets("not json").is_err());
}

#[test]
fn console_format_files_are_copied_as_they_are() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("ready.wav");
    console_wav(&source, 100);
    assert_eq!(transfer::wav_format(&source).expect("read"), Some(WavFormat::CONSOLE));
    let cache = dir.path().join("cache");
    assert_eq!(transfer::prepare_audio(&source, &cache, 0).expect("prepare"), source);
    assert!(!cache.exists());
    let text = dir.path().join("notes.txt");
    fs::write(&text, b"hello").expect("write");
    assert_eq!(transfer::wav_format(&text).expect("read"), None);
    assert!(transfer::prepare_audio(&dir.path().join("missing.wav"), &cache, 0).is_err());
}

#[test]
fn other_files_are_converted_with_ffmpeg() {
    if transfer::find_program("ffmpeg").is_none() {
        let dir = tempfile::tempdir().expect("temp dir");
        let source = dir.path().join("mono.wav");
        pcm16_mono_wav(&source, 44_100, 100);
        let err = transfer::prepare_audio(&source, dir.path(), 0).expect_err("ffmpeg is missing");
        assert!(err.to_string().contains("ffmpeg"));
        return;
    }
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("mono.wav");
    pcm16_mono_wav(&source, 44_100, 44_100);
    let cache = dir.path().join("cache");
    let out = transfer::prepare_audio(&source, &cache, 4).expect("convert");
    assert_eq!(out, cache.join("pad-5.wav"));
    assert_eq!(transfer::wav_format(&out).expect("read"), Some(WavFormat::CONSOLE));
    let len = fs::metadata(&out).expect("meta").len();
    let frames = (len - 44) / 6;
    assert!((47_900..=48_100).contains(&frames), "{frames} frames for one second");
    let again = transfer::prepare_audio(&source, &cache, 4).expect("convert");
    assert_eq!(fs::metadata(&again).expect("meta").len(), len, "the previous conversion is overwritten");

    let broken = dir.path().join("broken.mp3");
    fs::write(&broken, b"definitely not audio").expect("write");
    assert!(matches!(transfer::prepare_audio(&broken, &cache, 4), Err(Error::Conversion(_))));
}
