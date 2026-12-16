use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use opencaster_app::pages::{Editor, pads as page};
use opencaster_app::worker::{
    AssignSound, Command, Source, Stage, TransferKind, TransferUpdate, Update, Worker,
};
use opencaster_app::{AppWindow, PadsPage};
use opencaster_device::audio_cache;
use opencaster_device::pads::{self, PadType};
use opencaster_device::transfer::{self, WavFormat};
use opencaster_protocol::{Node, Value};
use slint::ComponentHandle;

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
    ElementHandle::find_by_accessible_label(ui, label).find(|e| {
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

fn assigned(rx: &Receiver<Command>) -> AssignSound {
    match rx.try_recv() {
        Ok(Command::AssignSound(request)) => request,
        Ok(_) => panic!("unexpected command"),
        Err(e) => panic!("no command: {e}"),
    }
}

#[test]
fn a_path_is_assigned_to_an_empty_slot_or_a_sound_pad() {
    let (ui, rx) = setup();
    assert!(!ui.global::<PadsPage>().get_can_browse());
    click(&ui, "Pad 2");
    let field = control(&ui, "Sound file path").expect("path field");
    field.set_accessible_value("/music/drum roll.flac");
    click(&ui, "Assign sound file");
    assert_eq!(
        assigned(&rx),
        AssignSound {
            pad_index: 1,
            source: PathBuf::from("/music/drum roll.flac"),
            typed_name: String::new()
        }
    );

    click(&ui, "Pad 1");
    control(&ui, "Sound file path").expect("path field").set_accessible_value("  /music/a.wav ");
    click(&ui, "Assign sound file");
    assert_eq!(
        assigned(&rx),
        AssignSound { pad_index: 0, source: PathBuf::from("/music/a.wav"), typed_name: "Applause".into() }
    );
}

#[test]
fn progress_is_shown_and_the_transfer_can_be_cancelled() {
    let (ui, rx) = setup();
    click(&ui, "Pad 1");
    let update = |stage, detail: &str| {
        page::show_transfer(
            &ui,
            &TransferUpdate { pad_index: 0, kind: TransferKind::Assign, stage, detail: detail.into() },
        )
    };
    update(Stage::Waiting, "");
    let page = ui.global::<PadsPage>();
    assert!(page.get_transfer_busy());
    assert!(control(&ui, "Transfer status").is_some());
    click(&ui, "Cancel transfer");
    assert!(matches!(rx.try_recv(), Ok(Command::CancelTransfer)));

    update(Stage::Copying, "");
    assert!(control(&ui, "Cancel transfer").is_none(), "a running copy is not interrupted");
    update(Stage::Failed, "the console's storage did not appear");
    assert!(!page.get_transfer_busy());
    assert_eq!(page.get_transfer_stage(), 7);
    assert!(control(&ui, "Cancel transfer").is_none());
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
    let stages: Vec<Stage> = seen.iter().map(|t| t.stage).collect();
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
    let stages: Vec<Stage> = seen.iter().map(|t| t.stage).collect();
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
    let waveform = opencaster_device::audio::peaks(&local, 1000).expect("peaks");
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
