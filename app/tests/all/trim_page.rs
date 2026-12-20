use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::backend::Backend;
use openstentor_app::pages::{Editor, pads as page, trim};
use openstentor_app::transfers::Item;
use openstentor_app::worker::{Command, Stage, TransferKind, TransferUpdate};
use openstentor_app::{AppWindow, PadsPage, Ui};
use openstentor_device::SimulatedConsole;
use openstentor_device::transfer::Speed;
use openstentor_device::{audio, audio_cache, transfer};
use openstentor_protocol::{Change, Node, Value};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

const FILE: &str = "/Application/emmc-data/pads/1/applause.wav";
const PAD: [usize; 2] = [2, 0];
/// The room kept on each side of the waveform for its markers.
const MARGIN: f32 = 24.0;

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v);
    }
    n
}

fn tree() -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..8 {
        panel.children.push(node("PADBUTTON", vec![("padButtonPressed", Value::Bool(false))]));
    }
    root.children.push(panel);
    root.children.push(node("GUI", vec![("selectedBank", Value::Int(0))]));
    let mut pads = Node::new("SOUNDPADS");
    pads.children.push(node(
        "PAD",
        vec![
            ("padIdx", Value::Int(0)),
            ("padType", Value::Int(1)),
            ("padName", Value::String("Applause".into())),
            ("padFilePath", Value::String(FILE.into())),
            ("padEnvStart", Value::Double(0.0)),
            ("padEnvFadeIn", Value::Double(0.0)),
            ("padEnvFadeOut", Value::Double(1.0)),
            ("padEnvStop", Value::Double(1.0)),
        ],
    ));
    root.children.push(pads);
    root.children.push(node("SYSTEM", vec![("transferModeType", Value::Int(0))]));
    root
}

struct Bench {
    ui: AppWindow,
    backend: Console,
    commands: Receiver<Command>,
    dir: tempfile::TempDir,
}

fn console_wav(path: &Path, seconds: f64) {
    let frames = (seconds * 48_000.0) as usize;
    let mut data = Vec::with_capacity(frames * 6);
    for i in 0..frames {
        let v = if i % 480 < 240 { 4_000_000i32 } else { -4_000_000 };
        let b = v.to_le_bytes();
        data.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
    }
    let mut bytes = transfer::wav_header(data.len() as u32).to_vec();
    bytes.extend_from_slice(&data);
    std::fs::write(path, bytes).expect("write wav");
}

impl Bench {
    fn new(cached: bool, player: Option<&str>) -> Bench {
        i_slint_backend_testing::init_no_event_loop();
        let dir = tempfile::tempdir().expect("temp dir");
        if cached {
            let audio = audio_cache::pad_file(dir.path(), 0);
            console_wav(&audio, 2.0);
            audio_cache::record(dir.path(), 0, &audio, "applause.mp3", FILE).expect("record");
        }
        let ui = AppWindow::new().expect("window");
        ui.window().set_size(slint::LogicalSize::new(1280.0, 1800.0));
        ui.set_page(4);
        ui.global::<Ui>().invoke_set_advanced(true);
        let console = SimulatedConsole::new("Test", tree());
        let backend = Backend::connect(console, None, Duration::from_secs(1)).expect("connect");
        let backend: Console = Rc::new(RefCell::new(backend));
        let b = backend.clone();
        let editor: Editor = Rc::new(move |edit| b.borrow_mut().edit(edit).expect("edit"));
        page::wire(&ui, editor);
        let (tx, commands) = mpsc::channel();
        let tx = Mutex::new(tx);
        let sender: page::Sender = Arc::new(move |command| {
            if let Ok(t) = tx.lock() {
                let _ = t.send(command);
            }
        });
        let options = trim::Options {
            dir: dir.path().to_path_buf(),
            player: player.and_then(transfer::find_program),
            background: false,
        };
        page::wire_transfer(&ui, sender.clone(), None);
        trim::wire(&ui, sender, options);
        let bench = Bench { ui, backend, commands, dir };
        bench.refresh();
        bench
    }

    fn refresh(&self) {
        page::apply(&self.ui, self.backend.borrow().tree().expect("tree"));
        self.settle();
    }

    fn sent(&self) -> Vec<Change> {
        std::mem::take(&mut self.backend.borrow_mut().transport_mut().received)
    }

    /// Selects the first pad as a click does, and gives what that sent: the key of the pad pressed.
    fn select(&self) -> Vec<Change> {
        self.click("Pad 1");
        self.sent()
    }

    fn element(&self, label: &str) -> ElementHandle {
        ElementHandle::find_by_accessible_label(&*self.ui, label)
            .next()
            .unwrap_or_else(|| panic!("no element labelled {label}"))
    }

    fn control(&self, label: &str, role: AccessibleRole) -> ElementHandle {
        ElementHandle::find_by_accessible_label(&*self.ui, label)
            .find(|e| e.accessible_role() == Some(role))
            .unwrap_or_else(|| panic!("no {role:?} labelled {label}"))
    }

    fn set_speed(&self, value: &str) {
        self.control("Speed", AccessibleRole::Slider).set_accessible_value(value);
        self.settle();
    }

    fn can_apply(&self) -> bool {
        ElementHandle::find_by_accessible_label(&*self.ui, "Apply speed")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .is_some_and(|e| e.accessible_enabled() == Some(true))
    }

    fn value(&self, label: &str) -> String {
        self.element(label).accessible_value().map(|v| v.to_string()).unwrap_or_default()
    }

    fn click(&self, label: &str) {
        self.element(label).invoke_accessible_default_action();
        self.settle();
    }

    /// Builds the elements shown and runs their change handlers, as a frame would.
    fn settle(&self) {
        let _ = ElementHandle::find_by_accessible_label(&*self.ui, "Waveform").next();
        slint::platform::update_timers_and_animations();
    }

    fn page(&self) -> PadsPage<'_> {
        self.ui.global::<PadsPage>()
    }

    /// Point of the waveform at fraction `x` of its drawing, 12 px inside each edge of the glass,
    /// and `y` of its height.
    fn at(&self, x: f32, y: f32) -> LogicalPosition {
        let wave = self.element("Waveform");
        let (pos, size) = (wave.absolute_position(), wave.size());
        LogicalPosition::new(pos.x + MARGIN + x * (size.width - 2.0 * MARGIN), pos.y + y * size.height)
    }

    fn pointer(&self, event: WindowEvent) {
        self.ui.window().dispatch_event(event);
    }

    fn drag(&self, from: (f32, f32), to: &[f32]) {
        let left = PointerEventButton::Left;
        self.pointer(WindowEvent::PointerMoved { position: self.at(from.0, from.1) });
        self.pointer(WindowEvent::PointerPressed { position: self.at(from.0, from.1), button: left });
        for x in to {
            self.pointer(WindowEvent::PointerMoved { position: self.at(*x, from.1) });
            assert!(self.sent().is_empty(), "nothing is sent while dragging");
        }
        let end = to.last().copied().unwrap_or(from.0);
        self.pointer(WindowEvent::PointerReleased { position: self.at(end, from.1), button: left });
    }
}

fn prop(name: &str, value: f64) -> Change {
    Change::PropertyChanged { path: PAD.to_vec(), name: name.into(), value: Value::Double(value) }
}

fn close(changes: &[Change], expected: &[(&str, f64)]) {
    assert_eq!(changes.len(), expected.len(), "{changes:?}");
    for (change, (name, value)) in changes.iter().zip(expected) {
        let Change::PropertyChanged { path, name: n, value: Value::Double(v) } = change else {
            panic!("unexpected change {change:?}");
        };
        assert_eq!((path.as_slice(), n.as_str()), (PAD.as_slice(), *name));
        assert!((v - value).abs() < 2e-3, "{name}: {v} instead of {value}");
    }
}

#[test]
fn im4_selecting_a_pad_never_asks_the_console_for_its_sound_by_itself() {
    let bench = Bench::new(false, None);
    let pressed = bench.select();
    bench.refresh();
    let page = bench.page();
    assert_eq!((page.get_wave_pad(), page.get_wave_state()), (0, trim::WAVE_UNKNOWN));
    assert!(
        pressed
            .iter()
            .all(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "padButtonPressed")),
        "{pressed:?}"
    );
    assert!(bench.commands.try_recv().is_err() && bench.sent().is_empty());
    bench.click("Load waveform from console");
    assert!(matches!(bench.commands.try_recv(), Ok(Command::FetchSound { pad_index: 0 })));
}

#[test]
fn a_cached_sound_shows_its_waveform_and_times() {
    let bench = Bench::new(true, None);
    bench.select();
    let page = bench.page();
    assert_eq!((page.get_wave_pad(), page.get_wave_state()), (0, trim::WAVE_READY));
    assert!((page.get_wave_duration() - 2.0).abs() < 1e-4);
    assert_eq!(page.get_wave_columns(), 1000.0);
    assert_eq!(page.get_wave_bars().row_count(), 4);
    assert!(page.get_wave_path().starts_with("M0.5 "));
    assert_eq!(bench.value("Start position"), "0:00.00");
    assert_eq!(bench.value("Stop position"), "0:02.00");
    assert!(
        ElementHandle::find_by_accessible_label(&*bench.ui, "Load waveform from console").next().is_none()
    );
}

#[test]
fn markers_are_sent_once_the_drag_ends() {
    let bench = Bench::new(true, None);
    bench.select();
    bench.drag((0.0, 0.95), &[0.1, 0.2, 0.25]);
    close(&bench.sent(), &[("padEnvStart", 0.25), ("padEnvFadeIn", 0.25)]);
    bench.refresh();
    assert_eq!(bench.value("Start position"), "0:00.50");

    bench.drag((0.999, 0.05), &[0.9, 0.8, 0.75]);
    close(&bench.sent(), &[("padEnvFadeOut", 0.75)]);
    bench.refresh();
    assert_eq!(bench.value("Fade-out start"), "0:01.50");

    bench.drag((0.75, 0.95), &[0.6, 0.5]);
    close(&bench.sent(), &[("padEnvFadeOut", 0.5), ("padEnvStop", 0.5)]);
    bench.refresh();
    assert_eq!(bench.value("Stop position"), "0:01.00");

    bench.pointer(WindowEvent::PointerPressed {
        position: bench.at(0.4, 0.95),
        button: PointerEventButton::Left,
    });
    bench.pointer(WindowEvent::PointerReleased {
        position: bench.at(0.4, 0.95),
        button: PointerEventButton::Left,
    });
    assert!(bench.sent().is_empty(), "a click without a drag sends nothing");
}

#[test]
fn exact_times_can_be_typed() {
    let bench = Bench::new(true, None);
    bench.select();
    bench.page().invoke_commit_position(0, 1, "0:00.50".into(), 2.0);
    assert_eq!(bench.sent(), vec![prop("padEnvFadeIn", 0.25)]);
    bench.page().invoke_commit_position(0, 3, "1,5".into(), 2.0);
    assert_eq!(bench.sent(), vec![prop("padEnvFadeOut", 0.75), prop("padEnvStop", 0.75)]);
    bench.page().invoke_commit_position(0, 0, "soon".into(), 2.0);
    assert!(bench.sent().is_empty());
    bench.refresh();
    assert_eq!(bench.value("Fade-in end"), "0:00.50");
    assert_eq!(bench.value("Stop position"), "0:01.50");
}

#[test]
fn without_a_copy_the_editor_works_in_percent_and_offers_a_download() {
    let bench = Bench::new(false, None);
    bench.select();
    assert_eq!(bench.page().get_wave_state(), trim::WAVE_UNKNOWN);
    assert_eq!(bench.value("Start position"), "0.0 %");
    assert_eq!(bench.value("Stop position"), "100.0 %");
    bench.drag((0.0, 0.95), &[0.3]);
    close(&bench.sent(), &[("padEnvStart", 0.3), ("padEnvFadeIn", 0.3)]);

    bench.click("Load waveform from console");
    assert!(matches!(bench.commands.try_recv(), Ok(Command::FetchSound { pad_index: 0 })));
    let update =
        |stage| TransferUpdate { pad_index: 0, kind: TransferKind::Fetch, stage, detail: String::new() };
    page::show_transfer(&bench.ui, &update(Stage::Waiting));
    bench.settle();
    assert!(bench.page().get_transfer_busy());
    assert_eq!(bench.page().get_transfer_stage(), 0, "an upload is not reported");
    bench.click("Cancel waveform download");
    assert!(matches!(bench.commands.try_recv(), Ok(Command::CancelTransfer)));

    let audio = audio_cache::pad_file(bench.dir.path(), 0);
    console_wav(&audio, 4.0);
    audio_cache::record(bench.dir.path(), 0, &audio, "applause.wav", FILE).expect("record");
    page::show_transfer(&bench.ui, &update(Stage::Done));
    bench.settle();
    assert_eq!(bench.page().get_wave_state(), trim::WAVE_READY);
    assert!((bench.page().get_wave_duration() - 4.0).abs() < 1e-4);
    bench.refresh();
    assert_eq!(bench.value("Start position"), "0:01.20");
}

#[test]
fn the_preview_plays_the_trimmed_section_locally() {
    let bench = Bench::new(true, Some("true"));
    bench.select();
    bench.page().invoke_commit_position(0, 0, "0:00.50".into(), 2.0);
    bench.page().invoke_commit_position(0, 3, "0:01.50".into(), 2.0);
    bench.refresh();
    bench.sent();
    bench.click("Preview on this computer");
    assert_eq!(bench.page().get_preview_error(), "");
    assert_eq!(bench.page().get_preview_pad(), 0);
    let preview = audio::info(&bench.dir.path().join(trim::PREVIEW_FILE)).expect("preview file");
    assert_eq!(preview.frames(), 48_000);
    assert_eq!(preview.encoding, audio::Encoding::Float);
    bench.click("Preview on this computer");
    assert_eq!(bench.page().get_preview_pad(), -1);
    assert!(bench.sent().is_empty(), "the preview sends nothing to the console");

    let pressed = bench.select();
    let down = |c: &Change| match c {
        Change::PropertyChanged { name, value, .. } => {
            name == "padButtonPressed" && *value == Value::Bool(true)
        }
        _ => false,
    };
    assert!(pressed.iter().any(down), "the pad is pressed on the console again: {pressed:?}");
}

#[test]
fn the_preview_explains_what_is_missing() {
    let bench = Bench::new(true, None);
    bench.select();
    bench.click("Preview on this computer");
    let named = if cfg!(target_os = "linux") { "pw-play" } else { "plays sounds" };
    assert!(bench.page().get_preview_error().contains(named));
    assert_eq!(bench.page().get_preview_pad(), -1);
}

#[test]
fn the_preview_needs_a_waveform() {
    let bench = Bench::new(false, Some("true"));
    bench.select();
    bench.page().invoke_preview(0, 0.0, 0.0, 1.0, 1.0, 1.0, true, 0.0);
    assert!(bench.page().get_preview_error().contains("waveform"));
}

#[test]
fn the_speed_control_shows_the_new_length_and_asks_for_a_new_rendering() {
    let bench = Bench::new(true, None);
    bench.select();
    assert_eq!(bench.value("Length"), "of 0:02.00");
    assert!(!bench.can_apply(), "nothing to apply at the current speed");
    assert_eq!(bench.control("Keep pitch", AccessibleRole::Switch).accessible_checked(), Some(true));

    bench.set_speed("1.25");
    assert!(bench.value("Speed result").starts_with("Plays 0:01.60 at 1.25× once applied."));
    assert!(bench.can_apply());
    bench.set_speed("1.33");
    assert!(bench.value("Speed result").contains("at 1.35×"), "speeds snap to steps of 0.05");
    bench.set_speed("5");
    assert!(bench.value("Speed result").contains("0:01.00 at 2.00×"));

    bench.page().invoke_commit_position(0, 3, "0:01.00".into(), 2.0);
    bench.refresh();
    bench.set_speed("0.5");
    assert!(bench.value("Speed result").starts_with("Plays 0:02.00 at 0.50×"), "only the trimmed part plays");

    bench.click("Keep pitch");
    assert_eq!(bench.control("Keep pitch", AccessibleRole::Switch).accessible_checked(), Some(false));
    bench.sent();
    bench.click("Apply speed");
    match bench.commands.try_recv() {
        Ok(Command::Batch(request)) => match request.items.as_slice() {
            [Item::Send(send)] => {
                assert_eq!(send.pad_index, 0);
                assert!(send.rerender);
                assert_eq!(send.render.map(|r| r.speed), Some(Speed::new(0.5, false)));
                assert_eq!(send.render.and_then(|r| r.loudness), None);
            }
            other => panic!("expected one sound to send, got {other:?}"),
        },
        _ => panic!("expected a speed change"),
    }
    assert!(bench.sent().is_empty(), "the console is only changed by the transfer");
}

#[test]
fn without_a_copy_the_speed_cannot_be_applied() {
    let bench = Bench::new(false, None);
    bench.select();
    bench.element("Load waveform from console");
    assert!(!bench.can_apply());
    bench.set_speed("1.5");
    assert!(!bench.can_apply());
    assert!(bench.commands.try_recv().is_err());
}

#[test]
fn an_applied_speed_shows_the_new_sound() {
    let bench = Bench::new(true, None);
    bench.select();
    bench.set_speed("1.25");
    let dir = bench.dir.path();
    let original = audio_cache::original_file(dir, 0);
    std::fs::copy(audio_cache::pad_file(dir, 0), &original).expect("copy");
    let rendered = audio_cache::speed_file(dir, 0, &audio_cache::pad_file(dir, 0));
    console_wav(&rendered, 1.6);
    let new_file = "/Application/emmc-data/pads/1/Applause.wav";
    let rendering = audio_cache::Rendering { original, speed: Speed::new(1.25, true) };
    audio_cache::record_rendered(dir, 0, &rendered, "applause.mp3", new_file, Some(&rendering))
        .expect("record");
    bench
        .backend
        .borrow_mut()
        .edit(Box::new(move |_| {
            vec![Change::PropertyChanged {
                path: PAD.to_vec(),
                name: "padFilePath".into(),
                value: Value::String(new_file.into()),
            }]
        }))
        .expect("edit");
    let update = TransferUpdate {
        pad_index: 0,
        kind: TransferKind::Assign,
        stage: Stage::Done,
        detail: String::new(),
    };
    page::show_transfer(&bench.ui, &update);
    bench.refresh();
    let page = bench.page();
    assert_eq!(page.get_wave_state(), trim::WAVE_READY);
    assert!((page.get_wave_duration() - 1.6).abs() < 1e-4);
    assert!((page.get_wave_speed() - 1.25).abs() < 1e-6);
    assert_eq!(bench.value("Length"), "of 0:01.60");
    assert!(!bench.can_apply());
    bench.set_speed("1");
    assert!(bench.value("Speed result").starts_with("Plays 0:02.00 at 1.00× once applied."));
    assert!(bench.can_apply(), "the original speed can be restored");
}

#[test]
fn the_preview_can_play_at_the_chosen_speed() {
    if transfer::find_program("ffmpeg").is_none() {
        eprintln!("ffmpeg is not installed: skipped");
        return;
    }
    let bench = Bench::new(true, Some("true"));
    bench.select();
    bench.page().invoke_commit_position(0, 0, "0:00.50".into(), 2.0);
    bench.page().invoke_commit_position(0, 3, "0:01.50".into(), 2.0);
    bench.refresh();
    bench.set_speed("2");
    bench.click("Preview on this computer");
    assert_eq!(bench.page().get_preview_error(), "");
    assert_eq!(bench.page().get_preview_pad(), 0);
    let preview = audio::info(&bench.dir.path().join(trim::PREVIEW_FILE)).expect("preview file");
    assert!((22_800..=25_200).contains(&preview.frames()), "{} frames", preview.frames());
    bench.click("Preview on this computer");
    assert_eq!(bench.page().get_preview_pad(), -1);
    assert!(bench.commands.try_recv().is_err(), "the preview sends nothing");
}
