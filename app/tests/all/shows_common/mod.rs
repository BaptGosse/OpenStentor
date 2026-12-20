//! The Shows page wired to a simulated console, without the connection thread.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::backend::Backend;
use openstentor_app::backups::Vault;
use openstentor_app::pages::shows::{Setup, wire};
use openstentor_app::shows::{self, FolderTrash, RestoreEvent, ShowsEvent};
use openstentor_app::worker::{Command, Link, Purpose, Update};
use openstentor_app::{AppWindow, ShowRestore, ShowsPage, UnderTest, bridge, gui};
use openstentor_device::SimulatedConsole;
use openstentor_device::restore::execute::Pace;
use openstentor_protocol::{Change, Value};
use slint::{ComponentHandle, Model};

pub type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

pub struct Fixture {
    pub ui: AppWindow,
    pub backend: Console,
    _dir: tempfile::TempDir,
    pub shows_dir: PathBuf,
    pub sounds_dir: PathBuf,
    pub trash_dir: PathBuf,
    /// The restore is asked but nothing answers yet.
    pub hold: Rc<Cell<bool>>,
    /// Selection of the last restore asked.
    pub asked: Rc<RefCell<Option<openstentor_device::restore::Selection>>>,
}

pub fn buttons(ui: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
}

pub fn click(ui: &AppWindow, label: &str) {
    let button = buttons(ui, label).into_iter().next();
    button.unwrap_or_else(|| panic!("no button labelled {label}")).invoke_accessible_default_action();
}

/// Presses Close of the restore page, which ignores presses for its first 400 ms.
pub fn close(ui: &AppWindow) {
    let _ = buttons(ui, "Close");
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    click(ui, "Close");
}

pub fn element(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .next()
        .unwrap_or_else(|| panic!("no element labelled {label}"))
}

/// A box or a switch to tick: channels have the same names in the meter bridge.
pub fn checkbox(ui: &AppWindow, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| matches!(e.accessible_role(), Some(AccessibleRole::Checkbox | AccessibleRole::Switch)))
}

pub fn tick(ui: &AppWindow, label: &str) {
    let found = checkbox(ui, label);
    found.unwrap_or_else(|| panic!("no box labelled {label}")).invoke_accessible_default_action();
}

pub fn lines(model: slint::ModelRc<slint::SharedString>) -> Vec<String> {
    model.iter().map(|l| l.to_string()).collect()
}

impl Fixture {
    pub fn new() -> Fixture {
        i_slint_backend_testing::init_no_event_loop();
        let dir = tempfile::tempdir().expect("temp dir");
        let shows_dir = dir.path().join("shows");
        let sounds_dir = dir.path().join("sounds");
        let trash_dir = dir.path().join("trash");
        std::fs::create_dir_all(&shows_dir).expect("shows");
        std::fs::create_dir_all(&sounds_dir).expect("sounds");
        let ui = AppWindow::new().expect("window");
        ui.window().set_size(slint::LogicalSize::new(1280.0, 900.0));
        gui::prepare(&ui, &shows_dir);
        ui.global::<UnderTest>().set_restore(true);
        ui.set_page(1);
        let console = SimulatedConsole::realistic();
        let backend =
            Backend::connect(console, Some("1.7.7".into()), Duration::from_secs(1)).expect("connect");
        let backend: Console = Rc::new(RefCell::new(backend));
        let (hold, asked) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(None)));
        let setup = Setup {
            shows_dir: shows_dir.clone(),
            sounds_dir: sounds_dir.clone(),
            trash: Rc::new(FolderTrash(trash_dir.clone())),
            picker: None,
            background: false,
        };
        let (weak, b, d) = (ui.as_weak(), backend.clone(), shows_dir.clone());
        let (held, selection) = (hold.clone(), asked.clone());
        wire(&ui, setup, move |command| {
            let ui = weak.upgrade().expect("window");
            let finish = |events: Vec<RestoreEvent>| {
                for event in events {
                    bridge::apply(&ui, Update::Shows(ShowsEvent::Restore(event)), &d);
                }
            };
            let events = RefCell::new(Vec::new());
            let notify = |e| events.borrow_mut().push(e);
            match command {
                Command::SaveShowWith(request) => {
                    let mut show = b.borrow().snapshot(request.include_sensitive).expect("snapshot");
                    show.name = request.name.unwrap_or(show.name);
                    let saved = shows::write_new(&mut show, &d, None, false).map_err(|e| e.to_string());
                    bridge::apply(&ui, Update::Saved(saved), &d);
                }
                Command::CompareShow { path, purpose } => {
                    let result = match purpose {
                        Purpose::Restore => b.borrow().compare(&path),
                        Purpose::Compare => b.borrow().changes_since(&path),
                    };
                    let result = result.map(Box::new);
                    bridge::apply(&ui, Update::Compared { path, purpose, result }, &d);
                }
                Command::Restore(job) if held.get() => *selection.borrow_mut() = Some(job.selection),
                Command::Restore(mut job) => {
                    job.pace = Pace::INSTANT;
                    *selection.borrow_mut() = Some(job.selection.clone());
                    shows::restore_show(&mut b.borrow_mut(), *job, &Vault::below(&d), &notify, &mut |_| {
                        Vec::new()
                    });
                    finish(events.take());
                }
                Command::UndoRestore(controls) => {
                    let mut console = b.borrow_mut();
                    let pace = Pace::INSTANT;
                    shows::undo_restore(
                        &mut console,
                        pace,
                        &controls,
                        &Vault::below(&d),
                        &notify,
                        &mut |_| Vec::new(),
                    );
                    drop(console);
                    finish(events.take());
                }
                _ => panic!("the Shows page sends nothing else"),
            }
        });
        let f = Fixture { ui, backend, _dir: dir, shows_dir, sounds_dir, trash_dir, hold, asked };
        f.apply(Update::Link { link: Link::Demo, detail: String::new() });
        f.follow();
        f
    }

    pub fn apply(&self, update: Update) {
        bridge::apply(&self.ui, update, &self.shows_dir);
    }

    /// Shows the state the console is in.
    pub fn follow(&self) {
        let state = self.backend.borrow().state();
        self.apply(Update::State(state));
    }

    pub fn library(&self) -> ShowsPage<'_> {
        self.ui.global::<ShowsPage>()
    }

    pub fn panel(&self) -> ShowRestore<'_> {
        self.ui.global::<ShowRestore>()
    }

    /// Names of the listed shows, most recent first.
    pub fn names(&self) -> Vec<String> {
        self.library().get_shows().iter().map(|s| s.name.to_string()).collect()
    }

    pub fn save(&self, name: &str) {
        self.library().set_new_name(name.into());
        click(&self.ui, "Save show");
    }

    pub fn channel_path(&self, nth: usize) -> Vec<usize> {
        let b = self.backend.borrow();
        let tree = b.tree().expect("tree");
        vec![tree.children_named("CHANNEL").nth(nth).map(|(i, _)| i).expect("channel")]
    }

    pub fn channel(&self, nth: usize, key: &str) -> Option<Value> {
        let b = self.backend.borrow();
        let tree = b.tree()?;
        tree.children_named("CHANNEL").nth(nth).and_then(|(_, c)| c.prop(key).cloned())
    }

    /// Someone changes a channel on the console itself.
    pub fn turn(&self, nth: usize, key: &str, value: Value) {
        let path = self.channel_path(nth);
        let mut b = self.backend.borrow_mut();
        b.transport_mut().change(Change::PropertyChanged { path, name: key.into(), value });
        b.pump(Duration::from_millis(5)).expect("pump");
        drop(b);
        self.follow();
    }

    /// What was written to the console since the last call.
    pub fn sent(&self) -> Vec<Change> {
        std::mem::take(&mut self.backend.borrow_mut().transport_mut().received)
    }
}
