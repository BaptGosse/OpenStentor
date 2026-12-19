use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::board::BoardUpdate;
use openstentor_app::pad_save::{Saved, Target};
use openstentor_app::pages::pads::session;
use openstentor_app::pages::{Editor, pads as page};
use openstentor_app::transfers::{
    BatchReport, BatchRequest, BatchStatus, BatchUpdate, Item, ItemOutput, ItemReport, ItemState, SendItem,
};
use openstentor_app::worker::{
    AssignSound, Command, Source, Stage, TransferKind, TransferUpdate, Update, Worker,
};
use openstentor_app::{AppWindow, PadsPage, Ui};
use openstentor_device::audio_cache;
use openstentor_device::pads::ops::PadOperation;
use openstentor_device::pads::{self, PadType};
use openstentor_device::transfer::{self, WavFormat};
use openstentor_protocol::{Node, Value};
use slint::ComponentHandle;
use slint::Model;

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v);
    }
    n
}

fn tree() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(node("GUI", vec![("selectedBank", Value::Int(0))]));
    let mut list = Node::new("SOUNDPADS");
    list.children.push(node(
        "PAD",
        vec![
            ("padIdx", Value::Int(0)),
            ("padType", Value::Int(1)),
            ("padName", Value::String("Applause".into())),
            ("padFilePath", Value::String("/Application/emmc-data/pads/1/Applause.wav".into())),
        ],
    ));
    root.children.push(list);
    root.children.push(node("SYSTEM", vec![("transferModeType", Value::Int(0))]));
    root
}

fn setup() -> (AppWindow, Receiver<Command>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 1800.0));
    ui.set_page(4);
    let editor: Editor = Rc::new(|_| {});
    page::wire(&ui, editor);
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let sender: page::Sender = Arc::new(move |command| {
        if let Ok(t) = tx.lock() {
            let _ = t.send(command);
        }
    });
    page::wire_transfer(&ui, sender, None);
    page::apply(&ui, &tree());
    (ui, rx)
}

fn control(ui: &AppWindow, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(&**ui, label).find(|e| {
        matches!(
            e.accessible_role(),
            Some(AccessibleRole::Button | AccessibleRole::TextInput | AccessibleRole::Text)
        )
    })
}

fn click(ui: &AppWindow, label: &str) {
    control(ui, label)
        .unwrap_or_else(|| panic!("no control labelled {label}"))
        .invoke_accessible_default_action();
}

fn batch(rx: &Receiver<Command>) -> BatchRequest {
    match rx.try_recv() {
        Ok(Command::Batch(request)) => request,
        Ok(_) => panic!("unexpected command"),
        Err(e) => panic!("no command: {e}"),
    }
}

#[test]
fn a_path_is_sent_in_one_batch_to_an_empty_slot_or_a_sound_pad() {
    let (ui, rx) = setup();
    let page = ui.global::<PadsPage>();
    page.invoke_assign_path(1, "".into(), "/music/drum roll.flac".into());
    let request = batch(&rx);
    assert!(matches!(
        request.items.as_slice(),
        [Item::Send(SendItem { pad_index: 1, source, .. })] if source == Path::new("/music/drum roll.flac")
    ));
    assert!(page.get_session_active() && page.get_session_open());
    assert_eq!(page.get_session_items().row_count(), 1);
    page.invoke_assign_path(0, "".into(), "/music/a.wav".into());
    assert!(rx.try_recv().is_err(), "a second transfer waits for the first");
}

#[test]
fn eight_sounds_go_to_a_bank_in_one_session() {
    let (ui, rx) = setup();
    let page = ui.global::<PadsPage>();
    let dir = tempfile::tempdir().expect("temp dir");
    let files: Vec<PathBuf> = (1..=8)
        .map(|i| {
            let path = dir.path().join(format!("{i}.wav"));
            std::fs::write(&path, [0u8; 64]).expect("write");
            path
        })
        .collect();
    openstentor_app::pages::pads::session::add_waiting(&ui, files.clone());
    assert_eq!(page.get_waiting().row_count(), 8);
    page.invoke_send_waiting(1);
    let request = batch(&rx);
    let targets: Vec<i32> = request
        .items
        .iter()
        .map(|i| match i {
            Item::Send(s) => s.pad_index,
            other => panic!("unexpected item {other:?}"),
        })
        .collect();
    assert_eq!(targets, (8..16).collect::<Vec<_>>(), "they fill bank 2 in order");
    assert_eq!(page.get_waiting().row_count(), 0);
    assert_eq!(page.get_session_items().row_count(), 8);
}

#[test]
fn progress_is_shown_per_sound_and_a_failure_comes_with_a_remedy() {
    let (ui, rx) = setup();
    let page = ui.global::<PadsPage>();
    page.invoke_assign_path(1, "".into(), "/music/a.wav".into());
    let id = batch(&rx).id;
    session::on_batch(&ui, BatchUpdate::Stage { id, stage: Stage::Copying });
    session::on_batch(&ui, BatchUpdate::Progress { id, index: 0, done: 50, total: 100 });
    let row = page.get_session_items().row_data(0).expect("a row");
    assert_eq!((row.state, row.progress), (2, 0.5));
    assert!(page.get_session_stage().contains("Copying"));
    click(&ui, "Cancel transfer");
    assert!(matches!(rx.try_recv(), Ok(Command::CancelTransfer)));

    let failed = |why: &str| BatchReport {
        id,
        status: BatchStatus::Failed(why.into()),
        items: vec![ItemReport { state: ItemState::Failed(why.into()), output: ItemOutput::None }],
        warning: None,
        applied: Vec::new(),
        skipped: vec![1],
        inverse: None,
    };
    session::on_batch(
        &ui,
        BatchUpdate::Finished(failed("the console's storage is too full: 90 MB needed, 10 MB free")),
    );
    assert!(!page.get_session_active() && page.get_session_failed());
    let row = page.get_session_items().row_data(0).expect("a row");
    assert_eq!(row.state, 5);
    assert!(row.remedy.contains("Delete unused files"), "{}", row.remedy);
    assert_eq!(page.get_waiting().row_count(), 1, "the sound that failed is waiting again");
}

#[test]
fn a_finished_move_can_be_undone() {
    let (ui, rx) = setup();
    let page = ui.global::<PadsPage>();
    page.invoke_clear(0);
    let Ok(Command::PadOperation { id, operation: PadOperation::Clear { index: 0 } }) = rx.try_recv() else {
        panic!("a clear operation");
    };
    let inverse = PadOperation::Restore { placements: Vec::new() };
    session::on_batch(
        &ui,
        BatchUpdate::Finished(BatchReport {
            id,
            status: BatchStatus::Done,
            items: Vec::new(),
            warning: None,
            applied: vec![0],
            skipped: Vec::new(),
            inverse: Some(inverse.clone()),
        }),
    );
    assert_eq!(page.get_undo_label(), "Undo clear");
    page.invoke_undo();
    assert!(matches!(rx.try_recv(), Ok(Command::PadOperation { operation, .. }) if operation == inverse));
    assert_eq!(page.get_undo_label(), "");
}

#[test]
fn the_save_keys_ask_the_session_for_the_pad_the_bank_or_the_board() {
    let (ui, rx) = setup();
    let page = ui.global::<PadsPage>();
    let asked = |rx: &Receiver<Command>| match rx.try_recv() {
        Ok(Command::SavePadSounds(request)) => request,
        Ok(_) => panic!("unexpected command"),
        Err(e) => panic!("no command: {e}"),
    };
    page.invoke_save_sound(0, true);
    let request = asked(&rx);
    assert_eq!((request.target, request.cut), (Target::Pad(0), true));
    assert!(request.folder.ends_with("Pad sounds"), "{:?}", request.folder);
    assert!(page.get_session_active());

    page.invoke_save_sound(0, false);
    assert!(rx.try_recv().is_err(), "a second save waits for the first");
    assert!(ui.global::<Ui>().get_toast_text().contains("Another transfer is running"));

    let saved = Saved {
        folder: PathBuf::from("/music/Pad sounds"),
        files: vec![PathBuf::from("/music/Pad sounds/Applause (cut).wav")],
        skipped: Vec::new(),
    };
    page::boards::on_board(&ui, BoardUpdate::PadsSaved { id: request.id, result: Ok(saved) });
    assert!(!page.get_session_active());
    let messages = ui.global::<Ui>();
    assert_eq!(messages.get_toast_text(), "Saved Applause (cut).wav in Pad sounds.");
    assert_eq!(messages.get_toast_action(), "Open folder");

    page.invoke_save_bank(false);
    let request = asked(&rx);
    assert_eq!((request.target, request.cut), (Target::Bank(0), false));
    page::boards::on_board(
        &ui,
        BoardUpdate::PadsSaved { id: request.id, result: Err("the console is recording".into()) },
    );
    assert!(messages.get_toast_text().starts_with("Not saved: the console is recording"));
    assert_eq!(messages.get_toast_action(), "");

    page.invoke_save_board(true);
    let request = asked(&rx);
    assert_eq!((request.target, request.cut), (Target::All, true));
}

#[test]
fn a_sound_pad_offers_to_be_saved_whole_or_cut() {
    let (ui, _rx) = setup();
    ui.global::<PadsPage>().set_selected_slot(0);
    assert!(control(&ui, "Save to this computer").is_some(), "the key is on the page of a sound pad");
}

fn console_wav(path: &Path, frames: u32) {
    let data = vec![1u8; (frames * 6) as usize];
    let mut bytes = transfer::wav_header(data.len() as u32).to_vec();
    bytes.extend_from_slice(&data);
    std::fs::write(path, bytes).expect("write wav");
}

struct Demo {
    worker: Worker,
    updates: Receiver<Update>,
    _shows: tempfile::TempDir,
    cache: tempfile::TempDir,
    tree: Node,
}

impl Demo {
    fn start() -> Demo {
        let shows = tempfile::tempdir().expect("temp dir");
        let cache = tempfile::tempdir().expect("temp dir");
        let (tx, updates) = mpsc::channel();
        let tx = Mutex::new(tx);
        let worker = Worker::spawn_with(
            Source::Demo,
            shows.path().to_path_buf(),
            cache.path().to_path_buf(),
            move |u| {
                if let Ok(t) = tx.lock() {
                    let _ = t.send(u);
                }
            },
        );
        let mut demo = Demo { worker, updates, _shows: shows, cache, tree: Node::new("") };
        demo.tree = demo.next_tree(|_| true);
        demo
    }

    fn next(&self) -> Update {
        self.updates.recv_timeout(Duration::from_secs(10)).expect("update")
    }

    fn next_tree(&self, until: impl Fn(&Node) -> bool) -> Node {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Update::State(state) = self.next()
                && let Some(tree) = state.tree
                && until(&tree)
            {
                return (*tree).clone();
            }
        }
        panic!("the console state never matched");
    }

    fn transfer(&self, request: AssignSound) -> Vec<TransferUpdate> {
        self.run(Command::AssignSound(request))
    }

    fn run(&self, command: Command) -> Vec<TransferUpdate> {
        self.worker.sender().send(command).expect("send");
        let mut seen = Vec::new();
        loop {
            if let Update::Transfer(t) = self.next() {
                let last = t.stage.is_final();
                seen.push(t);
                if last {
                    return seen;
                }
            }
        }
    }
}

#[test]
fn the_demo_console_receives_a_file_end_to_end() {
    let demo = Demo::start();
    let index = (0..64).find(|i| pads::find_pad(&demo.tree, *i).is_none()).expect("an empty slot");
    let source = demo.cache.path().join("Drum_Roll.wav");
    console_wav(&source, 2400);
    let seen =
        demo.transfer(AssignSound { pad_index: index, source: source.clone(), typed_name: String::new() });
    let mut stages: Vec<Stage> = seen.iter().map(|t| t.stage).collect();
    stages.dedup();
    assert_eq!(
        stages,
        vec![Stage::Preparing, Stage::Entering, Stage::Waiting, Stage::Copying, Stage::Leaving, Stage::Done],
        "{seen:?}"
    );
    assert!(seen.iter().all(|t| t.pad_index == index));

    let tree = demo.next_tree(|t| {
        pads::find_pad(t, index).is_some_and(|p| !p.file_path.is_empty())
            && transfer::transfer_mode(t) == Some(0)
    });
    let pad = pads::find_pad(&tree, index).expect("pad");
    assert_eq!(pad.kind, PadType::Sound);
    assert_eq!(pad.name, "Drum Roll");
    assert_eq!(pad.file_path, pads::storage_file_path(index, "Drum_Roll.wav"));
    let copied = transfer::volume_file(&demo.cache.path().join("demo-volume"), &pad.file_path).expect("path");
    assert_eq!(transfer::wav_format(&copied).expect("read"), Some(WavFormat::CONSOLE));
    assert_eq!(std::fs::read(&copied).expect("read"), std::fs::read(&source).expect("read"));
    let converted = demo.cache.path().join("converted");
    assert_eq!(audio_cache::find(&converted, index, &pad.file_path), Some(source.clone()));
    assert_eq!(audio_cache::lookup(&converted, index).map(|e| e.source_name), Some("Drum_Roll.wav".into()));
    demo.worker.stop();
}

fn volume_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("list").map(|e| e.expect("entry")) {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                out.push((path.clone(), std::fs::read(&path).expect("read")));
            }
        }
    }
    out.sort();
    out
}

fn without_progress(tree: &Node) -> Vec<pads::Pad> {
    pads::pads(tree).into_iter().map(|p| pads::Pad { progress: 0.0, active: false, ..p }).collect()
}

#[test]
fn a_pad_sound_is_read_from_the_demo_console_without_changing_it() {
    let demo = Demo::start();
    let pad = pads::find_pad(&demo.tree, 0).expect("pad 0");
    assert_eq!(pad.kind, PadType::Sound);
    let volume = demo.cache.path().join("demo-volume");
    let before = volume_files(&volume);
    assert!(!before.is_empty(), "the demo console has sounds");

    let seen = demo.run(Command::FetchSound { pad_index: 0 });
    let mut stages: Vec<Stage> = seen.iter().map(|t| t.stage).collect();
    stages.dedup();
    assert_eq!(
        stages,
        vec![Stage::Preparing, Stage::Entering, Stage::Waiting, Stage::Copying, Stage::Leaving, Stage::Done],
        "{seen:?}"
    );
    assert!(seen.iter().all(|t| t.pad_index == 0 && t.kind == TransferKind::Fetch));

    let converted = demo.cache.path().join("converted");
    let local = audio_cache::find(&converted, 0, &pad.file_path).expect("indexed copy");
    assert_eq!(local, audio_cache::pad_file(&converted, 0));
    let original = transfer::volume_file(&volume, &pad.file_path).expect("path");
    assert_eq!(std::fs::read(&local).expect("read"), std::fs::read(&original).expect("read"));
    assert_eq!(audio_cache::lookup(&converted, 0).map(|e| e.source_name), Some("sound.wav".into()));
    let waveform = openstentor_device::audio::peaks(&local, 1000).expect("peaks");
    assert!(waveform.duration() >= 1.5 && waveform.columns.len() == 1000);

    assert_eq!(volume_files(&volume), before, "nothing on the console's storage changed");
    let tree = demo.next_tree(|t| transfer::transfer_mode(t) == Some(0));
    assert_eq!(without_progress(&tree), without_progress(&demo.tree), "no pad was changed");
    demo.worker.stop();
}

#[test]
fn only_sound_pads_with_a_file_can_be_read() {
    let demo = Demo::start();
    let empty = (0..64).find(|i| pads::find_pad(&demo.tree, *i).is_none()).expect("an empty slot");
    let effect =
        pads::pads(&demo.tree).into_iter().find(|p| p.kind == PadType::Effect).expect("an effect pad");
    for index in [empty, effect.index] {
        let seen = demo.run(Command::FetchSound { pad_index: index });
        assert_eq!(seen.len(), 1, "{seen:?}");
        assert_eq!((seen[0].stage, seen[0].kind), (Stage::Failed, TransferKind::Fetch));
    }
    demo.worker.stop();
}

#[test]
fn failures_before_the_copy_leave_the_console_usable() {
    let demo = Demo::start();
    let index = (0..64).find(|i| pads::find_pad(&demo.tree, *i).is_none()).expect("an empty slot");
    let seen = demo.transfer(AssignSound {
        pad_index: index,
        source: demo.cache.path().join("missing.wav"),
        typed_name: String::new(),
    });
    let last = seen.last().expect("an update");
    assert_eq!(last.stage, Stage::Failed);
    assert!(last.detail.contains("missing.wav"), "{}", last.detail);
    assert!(!seen.iter().any(|t| t.stage == Stage::Entering), "transfer mode is never entered");

    if let Some(other) =
        pads::pads(&demo.tree).into_iter().find(|p| !matches!(p.kind, PadType::Sound | PadType::Empty))
    {
        let source = demo.cache.path().join("a.wav");
        console_wav(&source, 10);
        let seen = demo.transfer(AssignSound { pad_index: other.index, source, typed_name: String::new() });
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].stage, Stage::Failed);
    }
    demo.worker.sender().send(Command::StepBank(1)).expect("send");
    let tree = demo.next_tree(|_| true);
    assert_eq!(transfer::transfer_mode(&tree), Some(0));
    demo.worker.stop();
}
