//! Boards and the application's logic against the simulated RØDECaster Duo and Pro II.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use openstentor_app::board::{self, ImportOptions, Scope, SlotAction};
use openstentor_app::meters::{self, CaptureKind, Source};
use openstentor_app::view;
use openstentor_app::worker::{self, MeterFrame};
use openstentor_device::SimulatedConsole;
use openstentor_device::audio_cache;
use openstentor_device::pads;
use openstentor_device::transfer;
use openstentor_protocol::Node;

fn duo() -> Node {
    SimulatedConsole::duo().tree.expect("tree")
}

fn pro_ii() -> Node {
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

/// A board of bank 1 of `tree`, whose sounds are all in the cache.
fn bank_board(tree: &Node, dir: &Path, name: &str) -> PathBuf {
    let cache = dir.join("cache");
    fs::create_dir_all(&cache).expect("cache");
    let grid = pads::Grid::of(tree);
    for index in grid.bank_indices(0) {
        let Some(pad) = pads::find_pad(tree, index) else { continue };
        let local = audio_cache::pad_file(&cache, pad.index);
        wav(&local, 1500, 3 + pad.index as u8);
        audio_cache::record(&cache, pad.index, &local, "source.wav", &pad.file_path).expect("record");
    }
    let plan = board::plan_export(tree, Scope::Bank { bank: 0 }, &cache, &dir.join("staging")).expect("plan");
    assert!(plan.fetch_items().is_empty(), "every sound of the bank is in the cache");
    let destination = dir.join(name);
    plan.write(&destination).expect("write");
    destination
}

fn manifest_text(path: &Path) -> String {
    let mut zip = zip::ZipArchive::new(File::open(path).expect("open")).expect("zip");
    let mut text = String::new();
    zip.by_name("manifest.json").expect("manifest").read_to_string(&mut text).expect("read");
    text
}

#[test]
fn a_board_made_on_a_duo_says_so_and_holds_six_pads() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = bank_board(&duo(), dir.path(), "duo.osboard");
    let text = manifest_text(&path);
    assert!(text.contains("\"pads_per_bank\": 6"), "{text}");
    assert!(text.contains("\"version\": 2"), "an older version must not read it as a Pro II board");
    let board = board::read(&path).expect("read");
    assert_eq!((board.pads().len(), board.pads_per_bank()), (6, 6));
}

#[test]
fn a_board_made_on_a_pro_ii_is_still_written_as_the_first_format() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = bank_board(&pro_ii(), dir.path(), "pro.osboard");
    let text = manifest_text(&path);
    assert!(text.contains("\"pads_per_bank\": 8") && text.contains("\"version\": 1"), "{text}");
}

#[test]
fn a_pro_ii_board_on_a_duo_names_the_pads_that_do_not_fit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let board = board::read(&bank_board(&pro_ii(), dir.path(), "pro.osboard")).expect("read");
    let duo = duo();
    let preview = board.preview(&duo, &ImportOptions::default()).expect("preview");
    assert_eq!((preview.board_pads_per_bank, preview.console_pads_per_bank), (8, 6));
    assert_eq!(preview.slots.len(), 6);
    assert!(preview.slots.iter().all(|s| s.action == SlotAction::Replace && s.index < 6));
    let lost: Vec<(i32, usize, usize)> =
        preview.not_fitting.iter().map(|p| (p.index, p.bank, p.slot)).collect();
    assert_eq!(lost, vec![(6, 0, 6), (7, 0, 7)]);
    assert!(preview.not_fitting.iter().all(|p| !p.name.is_empty()));

    let elsewhere = board
        .preview(&duo, &ImportOptions { target_bank: Some(2), ..ImportOptions::default() })
        .expect("preview");
    assert_eq!(elsewhere.slots.iter().map(|s| s.index).collect::<Vec<_>>(), (12..18).collect::<Vec<_>>());
    assert_eq!(elsewhere.not_fitting.len(), 2);

    let only_lost = board
        .preview(&duo, &ImportOptions { only: Some(vec![6, 7]), ..ImportOptions::default() })
        .expect("preview");
    assert!(only_lost.slots.is_empty() && only_lost.not_fitting.len() == 2);
}

#[test]
fn a_duo_board_on_a_pro_ii_fits_and_leaves_the_last_two_slots_alone() {
    let dir = tempfile::tempdir().expect("temp dir");
    let board = board::read(&bank_board(&duo(), dir.path(), "duo.osboard")).expect("read");
    let pro = pro_ii();
    let preview = board.preview(&pro, &ImportOptions::default()).expect("preview");
    assert_eq!((preview.board_pads_per_bank, preview.console_pads_per_bank), (6, 8));
    assert!(preview.not_fitting.is_empty());
    assert_eq!(preview.slots.len(), 6);
    assert!(
        preview.slots.iter().all(|s| s.index < 6),
        "pads 7 and 8 of the bank are not in the board, so they are not cleared: {:?}",
        preview.slots
    );
    let elsewhere = board
        .preview(&pro, &ImportOptions { target_bank: Some(4), ..ImportOptions::default() })
        .expect("preview");
    assert_eq!(elsewhere.slots.first().map(|s| s.index), Some(32));
}

#[test]
fn importing_a_board_that_partly_fits_sends_only_the_sounds_that_fit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let board = board::read(&bank_board(&pro_ii(), dir.path(), "pro.osboard")).expect("read");
    let plan = board.import(&duo(), &ImportOptions::default(), &dir.path().join("import")).expect("import");
    assert_eq!(plan.items.len(), 6);
    assert_eq!(plan.preview.not_fitting.len(), 2);
    assert_eq!(plan.plan.slots().len(), 6);
    assert!(plan.plan.slots().iter().all(|i| (0..6).contains(i)));
}

#[test]
fn a_board_with_an_impossible_pad_count_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = bank_board(&duo(), dir.path(), "duo.osboard");
    let text = manifest_text(&path);
    let broken = text.replace("\"pads_per_bank\": 6", "\"pads_per_bank\": 12");
    let mut zip = zip::ZipWriter::new(File::create(dir.path().join("broken.osboard")).expect("create"));
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("manifest.json", options).expect("start");
    std::io::Write::write_all(&mut zip, broken.as_bytes()).expect("write");
    zip.finish().expect("finish");
    assert!(board::read(&dir.path().join("broken.osboard")).is_err());
}

#[test]
fn the_view_of_the_selected_bank_has_the_pads_of_the_console() {
    let (_, duo_pads) = view::pads(&duo());
    let (_, pro_pads) = view::pads(&pro_ii());
    assert_eq!((duo_pads.len(), pro_pads.len()), (6, 8));
}

#[test]
fn the_strips_of_a_duo_are_four_physical_and_five_virtual() {
    let strips = view::strips(&duo());
    assert_eq!(strips.len(), 9);
    assert_eq!(strips.iter().filter(|s| !s.is_virtual).count(), 4);
    assert_eq!(strips[4].label, "V1");
    assert_eq!(strips[8].label, "V5");
}

#[test]
fn the_meters_of_a_duo_land_on_its_own_strips() {
    use openstentor_app::meters::Level;
    let loud = Level { peak_db: -6.0, rms_db: -12.0, hold_db: -6.0, clip: false };
    let mut levels = vec![Level::SILENT; 20];
    levels[8] = loud;
    levels[18] = loud;
    let tracks = meters::tracks_for(CaptureKind::Multitrack, 20, Some(0x0095));
    assert_eq!(tracks[4].source, Source::Fader(4));
    let frame: MeterFrame = worker::meter_frame_for((4, 5), &tracks, &levels);
    assert_eq!((frame.strips.len(), frame.physical), (9, 4));
    assert_eq!(frame.strips[3], loud, "fader 4");
    assert_eq!(frame.strips[8], loud, "virtual fader 5");
    assert_eq!(frame.physical_strips().len(), 4);
    assert_eq!(frame.virtual_strips().len(), 5);
    let pro = worker::meter_frame_for((6, 3), &meters::tracks(CaptureKind::Multitrack, 20), &levels);
    assert_eq!(pro.strips.len(), 9);
    assert_eq!(pro.strips.iter().filter(|l| **l == loud).count(), 2);
}
