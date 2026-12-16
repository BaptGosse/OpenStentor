use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use opencaster_app::backend::Backend;
use opencaster_app::worker::{Command, Link, Update};
use opencaster_app::{AppWindow, ShowRestore, bridge, gui};
use opencaster_device::SimulatedConsole;
use opencaster_protocol::{Change, Value};
use slint::{ComponentHandle, Model};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

struct Fixture {
    ui: AppWindow,
    backend: Console,
    _dir: tempfile::TempDir,
    shows_dir: PathBuf,
}

fn buttons(ui: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(ui, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
}

fn click(ui: &AppWindow, label: &str) {
    let button = buttons(ui, label).into_iter().next();
    button.unwrap_or_else(|| panic!("no button labelled {label}")).invoke_accessible_default_action();
}

fn sent(backend: &Console) -> Vec<Change> {
    std::mem::take(&mut backend.borrow_mut().transport_mut().received)
}

fn channel_prop(backend: &Console, nth: usize, key: &str) -> Option<Value> {
    let b = backend.borrow();
    let tree = b.tree()?;
    tree.children_named("CHANNEL").nth(nth).and_then(|(_, c)| c.prop(key).cloned())
}

fn channel_path(backend: &Console, nth: usize) -> Vec<usize> {
    let b = backend.borrow();
    let tree = b.tree().expect("tree");
    vec![tree.children_named("CHANNEL").nth(nth).map(|(i, _)| i).expect("channel")]
}

fn setup() -> Fixture {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let shows_dir = dir.path().to_path_buf();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    gui::prepare(&ui, &shows_dir);
    ui.set_page(1);
    let console = SimulatedConsole::realistic();
    let backend = Backend::connect(console, Some("1.7.7".into()), Duration::from_secs(1)).expect("connect");
    let backend: Console = Rc::new(RefCell::new(backend));
    bridge::apply(&ui, Update::Link { link: Link::Demo, detail: String::new() }, &shows_dir);
    bridge::apply(&ui, Update::State(backend.borrow().state()), &shows_dir);

    let (weak, b, d) = (ui.as_weak(), backend.clone(), shows_dir.clone());
    gui::wire_restore(&ui, move |command| {
        let update = match command {
            Command::CompareShow { path, purpose } => {
                let result = b.borrow().compare(&path).map(Box::new);
                Some(Update::Compared { path, purpose, result })
            }
            Command::Edit(edit) => {
                b.borrow_mut().edit(edit).expect("edit");
                Some(Update::State(b.borrow().state()))
            }
            _ => None,
        };
        if let (Some(update), Some(ui)) = (update, weak.upgrade()) {
            bridge::apply(&ui, update, &d);
        }
    });
    Fixture { ui, backend, _dir: dir, shows_dir }
}

fn save_and_change(f: &Fixture) {
    let path = f.backend.borrow().export(&f.shows_dir, false).expect("export");
    bridge::apply(&f.ui, Update::Saved(Ok(path)), &f.shows_dir);
    assert_eq!(f.ui.get_shows().row_count(), 1);

    let path = channel_path(&f.backend, 0);
    let mut b = f.backend.borrow_mut();
    let console = b.transport_mut();
    console.change(Change::PropertyChanged { path, name: "eqOn".into(), value: Value::Bool(false) });
    console.move_fader(2, 10);
    b.pump(Duration::from_millis(5)).expect("pump");
    drop(b);
    bridge::apply(&f.ui, Update::State(f.backend.borrow().state()), &f.shows_dir);
    assert!(sent(&f.backend).is_empty());
}

#[test]
fn restore_needs_confirmation_and_then_matches_the_show() {
    let f = setup();
    save_and_change(&f);
    assert_eq!(buttons(&f.ui, "Save show").len(), 1);
    let panel = f.ui.global::<ShowRestore>();
    assert!(!panel.get_open());

    click(&f.ui, "Restore…");
    assert!(panel.get_open() && panel.get_can_apply());
    assert_eq!(panel.get_error(), "");
    assert_eq!(panel.get_show_name(), "Studio");
    assert_eq!(panel.get_change_count(), 1);
    let groups = panel.get_groups();
    assert_eq!(groups.row_count(), 1);
    let group = groups.row_data(0).expect("group");
    assert_eq!((group.category, group.count), (0, 1));
    assert_eq!(group.lines.row_data(0).expect("line"), "Channel 1: eqOn off → on");
    let faders = panel.get_faders();
    assert_eq!(faders.row_count(), 1);
    let fader = faders.row_data(0).expect("fader");
    assert_eq!((fader.label.as_str(), fader.target, fader.current), ("Fader 3", 61, 8));
    assert_eq!(panel.get_not_restorable().row_count(), 0);
    assert!(panel.get_redacted() > 0);
    assert!(sent(&f.backend).is_empty(), "opening the preview sends nothing");

    click(&f.ui, "Restore 1 change");
    let written = sent(&f.backend);
    assert_eq!(
        written,
        vec![Change::PropertyChanged {
            path: channel_path(&f.backend, 0),
            name: "eqOn".into(),
            value: Value::Bool(true)
        }]
    );
    assert_eq!(channel_prop(&f.backend, 0, "eqOn"), Some(Value::Bool(true)));
    assert!(panel.get_verified() && !panel.get_pending());
    assert_eq!(panel.get_change_count(), 0);
    assert_eq!(panel.get_faders().row_count(), 1, "the hand-moved fader is still reported");
    assert!(buttons(&f.ui, "Restore 1 change").is_empty());

    click(&f.ui, "Close");
    assert!(!panel.get_open());
    assert_eq!(buttons(&f.ui, "Save show").len(), 1);
}

#[test]
fn compare_only_shows_the_differences() {
    let f = setup();
    save_and_change(&f);
    let panel = f.ui.global::<ShowRestore>();
    click(&f.ui, "Compare with console");
    assert!(panel.get_open() && !panel.get_can_apply());
    assert_eq!(panel.get_change_count(), 1);
    assert!(buttons(&f.ui, "Restore 1 change").is_empty());
    assert!(sent(&f.backend).is_empty());
    assert_eq!(channel_prop(&f.backend, 0, "eqOn"), Some(Value::Bool(false)));
    click(&f.ui, "Close");
    assert!(!panel.get_open());
}

#[test]
fn a_missing_show_file_is_reported() {
    let f = setup();
    let panel = f.ui.global::<ShowRestore>();
    panel.invoke_compare("/nonexistent/show.json".into(), true);
    assert!(panel.get_open());
    assert!(panel.get_error().starts_with("Could not compare the show"));
    assert!(buttons(&f.ui, "Restore 0 changes").is_empty());
    panel.invoke_confirm("/nonexistent/show.json".into());
    assert!(panel.get_error().starts_with("Could not read the show"));
    assert!(sent(&f.backend).is_empty());
}
