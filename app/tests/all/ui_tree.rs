//! The accessibility tree and the Tab order of every page, in simple and advanced mode, written as
//! text. Used to prove that a change of the interface code that must change nothing changes nothing.
//!
//! - Without a variable, the dump is compared to `snapshots/ui_tree.txt` when that file exists.
//! - `OPENSTENTOR_UI_TREE_OUT=file` writes the dump to `file` and compares nothing: run it on the base
//!   commit to make the reference (`.github/workflows/ui-identity.yml` does it).
//! - `OPENSTENTOR_UI_TREE_BASE=file` compares the dump to the reference made that way.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use i_slint_core::accessibility::AccessibleStringProperty;
use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
use i_slint_core::window::WindowInner;
use openstentor_app::backend::Backend;
use openstentor_app::worker::{Link, Update};
use openstentor_app::{AppWindow, BroadcastPage, MixesPage, SettingsPage, Ui, bridge, gui};
use openstentor_device::{Capabilities, SimulatedConsole};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize};

const PAGES: [(&str, i32); 13] = [
    ("console", 0),
    ("shows", 1),
    ("about", 2),
    ("channels", 3),
    ("pads", 4),
    ("mixes", 5),
    ("settings", 6),
    ("recordings", 7),
    ("computer", 8),
    ("broadcast", 9),
    ("obs", 10),
    ("gallery", 100),
    ("guide", 101),
];

fn settle(ui: &AppWindow) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1500));
    ui.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1500));
}

fn tidy(text: Option<impl ToString>) -> String {
    text.map(|t| t.to_string()).unwrap_or_default().replace(['\n', '\t'], " ")
}

fn tree(ui: &AppWindow) -> String {
    let mut out = String::new();
    let elements = ElementQuery::from_root(&**ui)
        .match_predicate(|e| matches!(e.accessible_role(), Some(role) if role != AccessibleRole::None))
        .find_all();
    for e in elements {
        let (at, size) = (e.absolute_position(), e.size());
        let _ = writeln!(
            out,
            "{:?}\t{}\t{}\t{}\tenabled={:?}\tchecked={:?}\t@{:.0},{:.0} {:.0}x{:.0}",
            e.accessible_role().unwrap_or(AccessibleRole::None),
            tidy(e.accessible_label()),
            tidy(e.accessible_description()),
            tidy(e.accessible_value()),
            e.accessible_enabled(),
            e.accessible_checked(),
            at.x,
            at.y,
            size.width,
            size.height,
        );
    }
    out
}

fn named(item: &ItemRc) -> String {
    let mut at = Some(item.clone());
    while let Some(candidate) = at {
        let role = candidate.accessible_role();
        if role != AccessibleRole::None {
            let text = |what| tidy(candidate.accessible_string_property(what));
            return format!(
                "{role:?} | {} | {}",
                text(AccessibleStringProperty::Label),
                text(AccessibleStringProperty::Description)
            );
        }
        at = candidate.parent_item(ParentItemTraversalMode::FindAllParents);
    }
    "no accessible ancestor".into()
}

fn tab_order(ui: &AppWindow) -> String {
    let inner = WindowInner::from_pub(ui.window());
    let mut out = String::new();
    let mut first: Option<String> = None;
    for step in 0..400 {
        inner.focus_next_item();
        let Some(item) = inner.focus_item.borrow().upgrade() else {
            let _ = writeln!(out, "{step}: nothing focused");
            break;
        };
        let place = item.geometry();
        let origin = item.map_to_window(place.origin);
        let line = format!(
            "{} @{:.0},{:.0} {:.0}x{:.0}",
            named(&item),
            origin.x,
            origin.y,
            place.size.width,
            place.size.height
        );
        if first.as_deref() == Some(line.as_str()) {
            let _ = writeln!(out, "loops after {step} stops");
            break;
        }
        let _ = writeln!(out, "{step}: {line}");
        first.get_or_insert(line);
    }
    out
}

fn window() -> (AppWindow, tempfile::TempDir) {
    i_slint_backend_testing::init_no_event_loop();
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = temp.path().to_path_buf();
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, &dir);
    ui.window().set_size(LogicalSize::new(1280.0, 800.0));
    let backend =
        Backend::connect(SimulatedConsole::realistic(), Some("1.7.7".into()), Duration::from_secs(1))
            .expect("connect");
    let backend = Rc::new(RefCell::new(backend));
    backend.borrow_mut().set_capabilities(Capabilities::none());
    bridge::apply(&ui, Update::Link { link: Link::Demo, detail: String::new() }, &dir);
    let state = {
        let mut backend = backend.borrow_mut();
        let _ = backend.pump(Duration::from_millis(5));
        backend.state()
    };
    bridge::apply(&ui, Update::State(state), &dir);
    (ui, temp)
}

fn dump() -> String {
    let (ui, _temp) = window();
    let mut out = String::new();
    let mut view = |ui: &AppWindow, title: &str, advanced: bool| {
        ui.global::<Ui>().invoke_set_advanced(advanced);
        settle(ui);
        let _ = writeln!(out, "=== {title} / {}", if advanced { "advanced" } else { "simple" });
        let _ = writeln!(out, "--- tree");
        out.push_str(&tree(ui));
        let _ = writeln!(out, "--- tab order");
        out.push_str(&tab_order(ui));
    };
    for advanced in [false, true] {
        for (name, page) in PAGES {
            ui.set_page(page);
            view(&ui, name, advanced);
        }
        ui.set_page(6);
        for section in 0..16 {
            ui.global::<SettingsPage>().set_section(section);
            view(&ui, &format!("settings section {section}"), advanced);
        }
        ui.global::<SettingsPage>().set_section(0);
        ui.set_page(9);
        for tab in 0..5 {
            ui.global::<BroadcastPage>().set_tab(tab);
            view(&ui, &format!("broadcast tab {tab}"), advanced);
        }
        ui.set_page(5);
        for tab in 0..4 {
            ui.global::<MixesPage>().set_tab(tab);
            view(&ui, &format!("mixes tab {tab}"), advanced);
        }
        ui.global::<MixesPage>().set_tab(0);
        ui.global::<BroadcastPage>().set_tab(0);
    }
    out
}

fn first_difference(expected: &str, actual: &str) -> String {
    let mut section = String::new();
    for (n, (a, b)) in expected.lines().zip(actual.lines()).enumerate() {
        if a.starts_with("=== ") {
            section = a.to_string();
        }
        if a != b {
            return format!("line {}: in {section}\n  base:   {a}\n  actual: {b}", n + 1);
        }
    }
    format!("the dumps have {} and {} lines", expected.lines().count(), actual.lines().count())
}

#[test]
fn the_accessibility_tree_and_the_tab_order_do_not_change() {
    let actual = dump();
    assert!(actual.lines().count() > 1000, "the dump is nearly empty: the test needs the test-ids feature");
    if let Some(out) = std::env::var_os("OPENSTENTOR_UI_TREE_OUT") {
        std::fs::write(PathBuf::from(out), &actual).expect("the dump must be written");
        return;
    }
    let reference = std::env::var_os("OPENSTENTOR_UI_TREE_BASE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/ui_tree.txt"));
    match std::fs::read_to_string(&reference) {
        Ok(expected) => {
            assert!(expected == actual, "the interface changed:\n{}", first_difference(&expected, &actual));
        }
        Err(_) if std::env::var_os("OPENSTENTOR_UI_TREE_BASE").is_none() => {
            eprintln!("no snapshot at {}: nothing compared", reference.display());
        }
        Err(why) => panic!("the reference {} cannot be read: {why}", reference.display()),
    }
}

#[test]
fn the_dump_can_find_an_element_by_label() {
    let (ui, _temp) = window();
    ui.set_page(0);
    settle(&ui);
    assert!(ElementHandle::find_by_accessible_label(&*ui, "Settings").next().is_some());
}
