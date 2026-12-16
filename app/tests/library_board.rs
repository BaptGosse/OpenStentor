use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use openstentor_app::board::{self, BoardError, ImportOptions, Scope, SlotAction};
use openstentor_app::library::{Library, LibraryConfig, PreviewSettings, Query, Sort};
use openstentor_device::SimulatedConsole;
use openstentor_device::audio_cache;
use openstentor_device::pads;
use openstentor_device::transfer::{self, Loudness, Speed};
use openstentor_protocol::Node;

fn tree() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn wav(path: &Path, frames: usize, seed: u8) {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).expect("folder");
    }
    let mut bytes = transfer::wav_header((frames * 6) as u32).to_vec();
    for i in 0..frames {
        let v = (((i as f64 * 0.01 * f64::from(seed)).sin()) * 2_000_000.0) as i32;
        let b = v.to_le_bytes();
        bytes.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
    }
    fs::write(path, bytes).expect("write wav");
}

fn exported(dir: &Path) -> PathBuf {
    let tree = tree();
    let cache = dir.join("cache");
    for pad in pads::pads(&tree).into_iter().filter(|p| p.index < 3) {
        let local = audio_cache::pad_file(&cache, pad.index);
        fs::create_dir_all(&cache).expect("cache");
        wav(&local, 2000 + pad.index as usize * 100, 3 + pad.index as u8);
        audio_cache::record(&cache, pad.index, &local, "source.mp3", &pad.file_path).expect("record");
    }
    let plan =
        board::plan_export(&tree, Scope::Bank { bank: 0 }, &cache, &dir.join("staging")).expect("plan");
    assert_eq!(plan.pad_count(), 8);
    assert!(!plan.fetch_items().is_empty(), "pads 3 to 7 are not in the cache");
    let destination = dir.join("bank.osboard");
    let partial =
        board::plan_export(&tree, Scope::Bank { bank: 3 }, &cache, &dir.join("staging")).expect("empty bank");
    assert_eq!(partial.pad_count(), 0);
    for pad in pads::pads(&tree).into_iter().filter(|p| (3..8).contains(&p.index)) {
        let local = audio_cache::pad_file(&cache, pad.index);
        wav(&local, 1500, 9 + pad.index as u8);
        audio_cache::record(&cache, pad.index, &local, "x.wav", &pad.file_path).expect("record");
    }
    let plan =
        board::plan_export(&tree, Scope::Bank { bank: 0 }, &cache, &dir.join("staging")).expect("plan");
    assert!(plan.fetch_items().is_empty());
    let summary = plan.write(&destination).expect("write");
    assert_eq!((summary.pads, summary.sounds), (8, 8));
    destination
}

fn manifest_text(path: &Path) -> String {
    let mut zip = zip::ZipArchive::new(File::open(path).expect("open")).expect("zip");
    let mut text = String::new();
    zip.by_name("manifest.json").expect("manifest").read_to_string(&mut text).expect("read");
    text
}

fn board_zip(path: &Path, manifest: &str, members: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(File::create(path).expect("create"));
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("manifest.json", options).expect("start");
    zip.write_all(manifest.as_bytes()).expect("write");
    for (name, bytes) in members {
        zip.start_file(*name, options).expect("start");
        zip.write_all(bytes).expect("write");
    }
    zip.finish().expect("finish");
}

#[test]
fn an_exported_board_reads_back_and_holds_no_personal_data() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = exported(dir.path());
    let text = manifest_text(&path);
    for forbidden in ["/home", "serial", "ssid", "password", "Application", "source.mp3", "emmc"] {
        assert!(
            !text.to_lowercase().contains(&forbidden.to_lowercase()),
            "the manifest mentions {forbidden}"
        );
    }
    assert!(text.contains("\"format\": \"openstentor-board\"") && text.contains("\"version\": 1"));
    assert!(text.contains("Applause"));
    let board = board::read(&path).expect("read");
    assert_eq!(board.scope(), Scope::Bank { bank: 0 });
    assert_eq!(board.pads().len(), 8);
    assert!(board.pads().iter().any(|(i, name, _)| *i == 0 && name == "Applause"));
}

#[test]
fn the_preview_says_what_would_be_replaced_and_touches_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let board = board::read(&exported(dir.path())).expect("read");
    let tree = tree();
    let same = board.preview(&tree, &ImportOptions::default()).expect("preview");
    assert_eq!(same.slots.len(), 8);
    assert!(same.slots.iter().all(|s| s.action == SlotAction::Replace));
    assert_eq!(same.sounds, 8);
    assert!(same.bytes > 0);
    let elsewhere = board
        .preview(&tree, &ImportOptions { target_bank: Some(4), ..ImportOptions::default() })
        .expect("preview");
    assert!(elsewhere.slots.iter().all(|s| s.action == SlotAction::Add));
    assert_eq!(elsewhere.slots.first().map(|s| s.index), Some(32));
    let some = board
        .preview(&tree, &ImportOptions { only: Some(vec![1, 2]), ..ImportOptions::default() })
        .expect("preview");
    assert_eq!(some.slots.len(), 2);
    assert!(
        board.preview(&tree, &ImportOptions { target_bank: Some(9), ..ImportOptions::default() }).is_err()
    );
}

#[test]
fn importing_plans_the_sounds_to_send_and_an_inverse() {
    let dir = tempfile::tempdir().expect("temp dir");
    let board = board::read(&exported(dir.path())).expect("read");
    let tree = tree();
    let plan = board
        .import(
            &tree,
            &ImportOptions { target_bank: Some(5), ..ImportOptions::default() },
            &dir.path().join("import"),
        )
        .expect("import");
    assert_eq!(plan.items.len(), 8);
    assert_eq!(plan.plan.slots().len(), 8);
    for item in &plan.items {
        let openstentor_app::transfers::Item::Place(copy) = item else { panic!("a placement") };
        assert!(matches!(&copy.source, openstentor_device::pads::ops::FileSource::Local(p) if p.is_file()));
        assert!((40..48).contains(&copy.to_pad));
    }
}

#[test]
fn files_that_are_not_valid_boards_are_refused_with_a_reason() {
    let dir = tempfile::tempdir().expect("temp dir");
    let plain = dir.path().join("plain.osboard");
    fs::write(&plain, "not a zip").expect("write");
    assert!(matches!(board::read(&plain), Err(BoardError::Format(_))));

    let no_manifest = dir.path().join("none.osboard");
    let mut zip = zip::ZipWriter::new(File::create(&no_manifest).expect("create"));
    zip.start_file("other.txt", zip::write::SimpleFileOptions::default()).expect("start");
    zip.finish().expect("finish");
    assert!(matches!(board::read(&no_manifest), Err(BoardError::Format(_))));

    let wrong = dir.path().join("wrong.osboard");
    board_zip(
        &wrong,
        r#"{"format":"something-else","version":1,"generator":"x","scope":{"kind":"all"},"pads":[],"files":[]}"#,
        &[],
    );
    assert!(matches!(board::read(&wrong), Err(BoardError::Format(_))));

    let newer = dir.path().join("newer.osboard");
    board_zip(
        &newer,
        r#"{"format":"openstentor-board","version":99,"generator":"x","scope":{"kind":"all"},"pads":[],"files":[]}"#,
        &[],
    );
    assert_eq!(board::read(&newer).err(), Some(BoardError::TooNew { found: 99 }));

    let bad_pad = dir.path().join("badpad.osboard");
    board_zip(
        &bad_pad,
        r#"{"format":"openstentor-board","version":1,"generator":"x","scope":{"kind":"all"},"pads":[{"index":99,"properties":{}}],"files":[]}"#,
        &[],
    );
    assert!(matches!(board::read(&bad_pad), Err(BoardError::Format(_))));

    let dangling = dir.path().join("dangling.osboard");
    board_zip(
        &dangling,
        r#"{"format":"openstentor-board","version":1,"generator":"x","scope":{"kind":"all"},"pads":[{"index":0,"properties":{},"files":{"padFilePath":"audio/nothing.wav"}}],"files":[]}"#,
        &[],
    );
    assert!(matches!(board::read(&dangling), Err(BoardError::Format(_))));
}

#[test]
fn a_sound_that_does_not_match_its_hash_is_never_sent() {
    let dir = tempfile::tempdir().expect("temp dir");
    let sound = dir.path().join("s.wav");
    wav(&sound, 500, 3);
    let bytes = fs::read(&sound).expect("read");
    let claimed = "a".repeat(64);
    let manifest = format!(
        r#"{{"format":"openstentor-board","version":1,"generator":"x","scope":{{"kind":"bank","bank":0}},
        "pads":[{{"index":0,"properties":{{"padType":1,"padName":"X"}},"files":{{"padFilePath":"audio/{claimed}.wav"}}}}],
        "files":[{{"member":"audio/{claimed}.wav","sha256":"{claimed}","size":{},"name":"s.wav"}}]}}"#,
        bytes.len()
    );
    let path = dir.path().join("tampered.osboard");
    board_zip(&path, &manifest, &[(&format!("audio/{claimed}.wav"), &bytes)]);
    let board = board::read(&path).expect("manifest is fine");
    let error =
        board.import(&tree(), &ImportOptions::default(), &dir.path().join("staging")).err().expect("refused");
    assert!(error.to_string().contains("damaged"), "{error}");
}

fn library(dir: &Path) -> Library {
    Library::open(LibraryConfig {
        folders: vec![dir.join("sounds")],
        index_file: dir.join("cache/library.json"),
        meta_file: dir.join("data/library-meta.json"),
    })
}

#[test]
fn the_library_indexes_folders_and_keeps_tags_in_a_separate_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    wav(&dir.path().join("sounds/Applause big.wav"), 96_000, 3);
    wav(&dir.path().join("sounds/fx/Airhorn.wav"), 24_000, 5);
    fs::write(dir.path().join("sounds/notes.txt"), "x").expect("file");
    fs::write(dir.path().join("sounds/broken.mp3"), "not audio").expect("file");

    let mut lib = library(dir.path());
    let report = lib.scan(&|| false, &mut |_, _| {}).expect("scan");
    assert_eq!(report.added, 3, "{report:?}");
    let applause = lib.sounds().iter().find(|s| s.name == "Applause big").expect("applause");
    assert!((applause.duration - 2.0).abs() < 1e-6);
    assert_eq!(applause.format, "WAV 48 kHz 24-bit stereo");
    assert_eq!(applause.peaks.len(), openstentor_app::library::PEAK_COLUMNS);
    assert!(applause.peaks.iter().any(|(lo, hi)| *lo < -0.1 && *hi > 0.1));

    let again = lib.scan(&|| false, &mut |_, _| {}).expect("rescan");
    assert_eq!((again.added, again.updated, again.removed), (0, 0, 0));
    assert!(dir.path().join("cache/library.json").is_file());

    let airhorn = dir.path().join("sounds/fx/Airhorn.wav");
    lib.set_favourite(&airhorn, true).expect("favourite");
    lib.add_tag(&airhorn, "  Loud ").expect("tag");
    lib.add_tag(&airhorn, "fx").expect("tag");
    let names = |lib: &Library, q: &Query| lib.search(q).iter().map(|s| s.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&lib, &Query { text: "horn".into(), ..Query::default() }), ["Airhorn"]);
    assert_eq!(names(&lib, &Query { text: "applause BIG".into(), ..Query::default() }), ["Applause big"]);
    assert_eq!(names(&lib, &Query { text: "tag:loud".into(), ..Query::default() }), ["Airhorn"]);
    assert_eq!(names(&lib, &Query { favourites_only: true, ..Query::default() }), ["Airhorn"]);
    assert_eq!(names(&lib, &Query { tag: Some("FX".into()), ..Query::default() }), ["Airhorn"]);
    assert_eq!(names(&lib, &Query { min_seconds: Some(1.5), ..Query::default() }), ["Applause big"]);
    assert_eq!(
        names(&lib, &Query { sort: Sort::Duration, min_seconds: Some(0.1), ..Query::default() }),
        ["Airhorn", "Applause big"]
    );
    assert_eq!(lib.all_tags(), ["fx", "loud"]);

    let mut reopened = library(dir.path());
    assert_eq!(reopened.sounds().len(), 3);
    assert!(reopened.is_favourite(&airhorn));
    assert_eq!(reopened.tags_of(&airhorn), ["fx", "loud"]);
    reopened.remove_tag(&airhorn, "fx").expect("remove");
    reopened.set_favourite(&airhorn, false).expect("unfavourite");
    assert_eq!(library(dir.path()).tags_of(&airhorn), ["loud"]);

    fs::remove_file(&airhorn).expect("remove");
    let gone = reopened.scan(&|| false, &mut |_, _| {}).expect("scan");
    assert_eq!(gone.removed, 1);
    assert_eq!(library(dir.path()).tags_of(&airhorn), ["loud"], "a rescan never touches the user's tags");
}

#[test]
fn a_scan_can_be_cancelled_and_keeps_what_it_had() {
    let dir = tempfile::tempdir().expect("temp dir");
    wav(&dir.path().join("sounds/a.wav"), 1000, 3);
    let mut lib = library(dir.path());
    lib.scan(&|| false, &mut |_, _| {}).expect("scan");
    let result = lib.scan(&|| true, &mut |_, _| {});
    assert_eq!(result.err(), Some(openstentor_app::library::LibraryError::Cancelled));
    assert_eq!(lib.sounds().len(), 1);
}

#[test]
fn the_preview_uses_the_same_pipeline_as_the_pad_sound() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("sounds/a.wav");
    wav(&source, 48_000, 3);
    let work = dir.path().join("preview");
    let settings = PreviewSettings { points: [0.0, 0.0, 0.5, 0.5], ..PreviewSettings::default() };
    let file = openstentor_app::library::prepare_preview(&source, &settings, &work).expect("preview");
    let frames = openstentor_device::audio::info(&file).expect("info").frames();
    assert_eq!(frames, 24_000, "only the part before the stop point is played");
    let nothing = PreviewSettings { points: [0.5, 0.5, 0.5, 0.5], ..PreviewSettings::default() };
    assert!(openstentor_app::library::prepare_preview(&source, &nothing, &work).is_err());

    if transfer::find_program("ffmpeg").is_none() {
        return;
    }
    let fast = PreviewSettings {
        speed: Speed::new(2.0, true),
        loudness: Some(Loudness::DEFAULT),
        ..PreviewSettings::default()
    };
    let file = openstentor_app::library::prepare_preview(&source, &fast, &work).expect("processed preview");
    let frames = openstentor_device::audio::info(&file).expect("info").frames();
    assert!((22_000..=26_000).contains(&frames), "{frames} frames at double speed");
}

#[test]
fn sending_from_the_library_can_add_the_loudness_step() {
    let dir = tempfile::tempdir().expect("temp dir");
    wav(&dir.path().join("sounds/a.wav"), 1000, 3);
    let mut lib = library(dir.path());
    lib.scan(&|| false, &mut |_, _| {}).expect("scan");
    let sound = lib.sounds()[0].clone();
    let plain = lib.send_item(&sound, 20, None);
    assert!(plain.render.is_none() && !plain.rerender);
    let loud = lib.send_item(&sound, 20, Some(Loudness::DEFAULT));
    assert_eq!(loud.render.and_then(|r| r.loudness), Some(Loudness::DEFAULT));
}
