use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::Duration;

use openstentor_app::capture::{AudioSource, Demo};
use openstentor_app::meters::{Capture, CaptureKind};
use openstentor_app::pages::pads::record::{self, CHOOSING, CLOSED, Env, RECORDING, REVIEWING};
use openstentor_app::pages::{Editor, pads as page};
use openstentor_app::transfers::{Item, SendItem};
use openstentor_app::worker::Command;
use openstentor_app::{AppWindow, PadsPage};
use openstentor_device::audio;
use openstentor_device::transfer::wav_format;
use openstentor_protocol::{Node, Value};
use slint::{ComponentHandle, Model};

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v);
    }
    n
}

fn tree(with_sound: bool) -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(node("GUI", vec![("selectedBank", Value::Int(0))]));
    let mut list = Node::new("SOUNDPADS");
    if with_sound {
        list.children.push(node(
            "PAD",
            vec![
                ("padIdx", Value::Int(0)),
                ("padType", Value::Int(1)),
                ("padName", Value::String("Applause".into())),
                ("padFilePath", Value::String("/Application/emmc-data/pads/1/Applause.wav".into())),
            ],
        ));
    }
    root.children.push(list);
    root.children.push(node("SYSTEM", vec![("transferModeType", Value::Int(0))]));
    root
}

fn capture(channels: usize) -> Capture {
    Capture {
        sysfs: None,
        node_name: "demo".into(),
        description: "Demo console".into(),
        kind: CaptureKind::Multitrack,
        product_id: Some(0x0094),
        channels,
        positions: Vec::new(),
        rate: 48_000,
        native_format: None,
    }
}

fn setup(channels: usize, folder: &Path, with_sound: bool) -> (AppWindow, Receiver<Command>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 900.0));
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
    page::wire_transfer(&ui, sender.clone(), None);
    let env = Env {
        captures: Arc::new(move || vec![capture(channels)]),
        sources: Arc::new(|c: &Capture| -> std::io::Result<Box<dyn AudioSource>> {
            Ok(Box::new(Demo::new(c.channels, c.rate).after_silence(0.3)))
        }),
        computer: Some(Arc::new(|| -> std::io::Result<Box<dyn AudioSource>> {
            Ok(Box::new(Demo::new(2, 48_000)))
        })),
        folder: folder.join("takes"),
        records: true,
        room: 0,
    };
    record::wire_with(&ui, sender, env);
    page::apply(&ui, &tree(with_sound));
    (ui, rx)
}

#[test]
fn the_panel_lists_the_main_mix_each_channel_and_the_computer() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _rx) = setup(20, dir.path(), false);
    let page = ui.global::<PadsPage>();
    assert_eq!(page.get_record_step(), CLOSED);
    page.invoke_open_record();
    assert!(page.get_record_open());
    assert_eq!(page.get_record_step(), CHOOSING);
    let sources = page.get_record_sources();
    assert_eq!(sources.row_count(), 1 + 9 + 1);
    assert!(sources.iter().all(|s| s.available));
    assert_eq!(sources.row_data(0).map(|s| s.name.to_string()), Some("Everything you hear".into()));
    assert!(page.get_record_can_record());
    page.invoke_record_close();
    assert!(!page.get_record_open());
    assert_eq!(page.get_record_step(), CLOSED);
}

#[test]
fn a_console_that_sends_only_its_main_mix_says_what_to_turn_on() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _rx) = setup(2, dir.path(), false);
    let page = ui.global::<PadsPage>();
    page.invoke_open_record();
    let channels = page.get_record_sources().row_data(1).expect("a second line");
    assert!(!channels.available && channels.why.contains("multitrack"), "{}", channels.why);
    page.invoke_record_choose(1);
    assert_eq!(page.get_record_chosen(), 0, "a source that cannot be recorded is not chosen");
    page.invoke_record_close();
}

#[test]
fn a_take_is_recorded_cut_and_sent_to_the_pad_and_nothing_else_reaches_the_console() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, rx) = setup(20, dir.path(), false);
    let page = ui.global::<PadsPage>();
    page.invoke_open_record();
    page.invoke_record_choose(1);
    page.invoke_record_begin();
    assert_eq!(page.get_record_step(), RECORDING);
    assert!(rx.try_recv().is_err(), "nothing is sent while recording");
    sleep(Duration::from_millis(1400));
    page.invoke_record_stop();
    assert_eq!(page.get_record_step(), REVIEWING);
    assert!(rx.try_recv().is_err(), "nothing is sent before the last key");
    assert!(page.get_record_duration() > 0.8);
    assert!(page.get_record_cut_start() > 0.0, "the silence at the start is proposed for the cut");
    assert!(page.get_record_cut_stop() <= 1.0);
    page.set_record_name("Applause two".into());

    page.invoke_record_send(
        2,
        page.get_record_cut_start(),
        page.get_record_cut_stop(),
        "Applause two".into(),
    );
    assert_eq!(page.get_record_step(), CLOSED);
    let Ok(Command::Batch(request)) = rx.try_recv() else { panic!("the sound is sent in one batch") };
    let [Item::Send(SendItem { pad_index: 2, source, .. })] = request.items.as_slice() else {
        panic!("one sound for pad 3: {:?}", request.items)
    };
    assert_eq!(source.file_name().and_then(|n| n.to_str()), Some("Applause two.wav"));
    let format = wav_format(source).expect("readable").expect("a wav");
    assert!(format.is_console_format(), "{format:?}");
    let info = audio::info(source).expect("info");
    assert!(info.duration() > 0.3 && info.duration() < 1.6, "{}", info.duration());
    assert!(rx.try_recv().is_err());
}

#[test]
fn a_pad_that_does_not_exist_gets_nothing_and_the_take_can_be_made_again() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, rx) = setup(2, dir.path(), true);
    let page = ui.global::<PadsPage>();
    page.invoke_open_record();
    page.invoke_record_begin();
    sleep(Duration::from_millis(600));
    page.invoke_record_stop();
    assert_eq!(page.get_record_step(), REVIEWING);
    page.invoke_record_send(-1, 0.0, 1.0, "x".into());
    assert_eq!(page.get_record_step(), REVIEWING, "a pad that does not exist gets nothing");
    assert!(rx.try_recv().is_err());
    page.invoke_record_again();
    assert_eq!(page.get_record_step(), CHOOSING);
    page.invoke_record_close();
}
