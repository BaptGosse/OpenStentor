//! Two simulated consoles in the windows of the application: what one shows, asks and says never
//! passes for the other's.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::{ElementHandle, mock_elapsed_time};
use openstentor_app::api::Roster;
use openstentor_app::api::midi::Action;
use openstentor_app::cli::Page;
use openstentor_app::consoles::{Bases, Registry};
use openstentor_app::desk::{Desk, Post, Setup, Sound};
use openstentor_app::fleet::{Fleet, SessionId};
use openstentor_app::kept;
use openstentor_app::pages::{self, ToastOwner, app_settings};
use openstentor_app::prefs::Preferences;
use openstentor_app::shows::{self, RestoreJob};
use openstentor_app::window::At;
use openstentor_app::worker::{Command, SaveShow, Source};
use openstentor_app::{
    AppWindow, ChannelsPage, Connection, Consoles, Mixer, MixerKind, MixesPage, ObsPage, PadsComputer,
    PadsPage, RecordingsPage, Selection, ShowRestore, ShowsPage, ToastKind, Ui,
};
use openstentor_device::pads::{self, PadType};
use openstentor_device::restore::execute::Pace;
use openstentor_device::restore::{Danger, Options};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model};

const LIMIT: Duration = Duration::from_secs(10);

struct Rig {
    desk: Rc<Desk>,
    post: Post,
    roster: Arc<Roster>,
    registry: Arc<Registry>,
    fleet: Option<Fleet>,
    dir: tempfile::TempDir,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.desk.stop();
        if let Some(fleet) = self.fleet.take() {
            fleet.stop();
        }
    }
}

impl Rig {
    fn new(models: &[Source]) -> Rig {
        Rig::inside(tempfile::tempdir().expect("dir"), models)
    }

    fn inside(dir: tempfile::TempDir, models: &[Source]) -> Rig {
        static PLATFORM: std::sync::Once = std::sync::Once::new();
        PLATFORM.call_once(i_slint_backend_testing::init_no_event_loop);
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let roster = Roster::new();
        let desk = Desk::open(Setup {
            registry: registry.clone(),
            roster: roster.clone(),
            preferences: dir.path().join("preferences.json"),
            demo: true,
            advanced: false,
            size: None,
            sound: Sound::Absent,
        })
        .expect("window");
        let post = Post::default();
        let (letters, record) = (post.clone(), roster.clone());
        let fleet = Fleet::demo(models, registry.clone(), move |id, event| {
            record.record(id, &event);
            letters.send(id, event);
        });
        let rig = Rig { desk, post, roster, registry, fleet: Some(fleet), dir };
        rig.post.deliver();
        rig.desk.raise();
        let count = models.len();
        rig.until("every console to answer", |rig| {
            (0..count).all(|i| !rig.ui(i).get_device_name().is_empty())
        });
        rig
    }

    fn pro_and_duo() -> Rig {
        Rig::new(&[Source::Demo, Source::DemoDuo])
    }

    fn until(&self, what: &str, ready: impl Fn(&Rig) -> bool) {
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline {
            self.post.deliver();
            mock_elapsed_time(Duration::from_millis(500));
            if ready(self) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for: {what}");
    }

    fn id(&self, console: usize) -> SessionId {
        self.roster.entries()[console].remote.id()
    }

    /// The window a console is in, whichever it is by now.
    fn ui(&self, console: usize) -> AppWindow {
        self.desk.window_of(self.id(console)).expect("a window")
    }

    fn main(&self) -> AppWindow {
        self.desk.main_window().expect("the main window")
    }

    fn choose(&self, console: usize) {
        self.main().global::<Consoles>().invoke_choose(self.id(console).number());
        turn();
    }

    fn muted(&self, console: usize, strip: usize) -> bool {
        self.roster.entries()[console].hub.snapshot().state.strips[strip].muted
    }

    fn tabs(&self) -> Vec<openstentor_app::ConsoleTab> {
        self.main().global::<Consoles>().get_list().iter().collect()
    }
}

/// Lets what was put off happen.
fn turn() {
    for _ in 0..3 {
        mock_elapsed_time(Duration::from_millis(1));
    }
}

#[test]
fn the_pads_that_switch_scenes_follow_the_switches_of_the_obs_page() {
    let rig = Rig::new(&[Source::Demo]);
    let path = rig.dir.path().join("preferences.json");
    let chosen = r#"{ "obs_control": true,
        "obs_setup": { "pads": false, "bank": 4, "scenes": ["Intro", "Outro"], "take": 3 } }"#;
    std::fs::write(&path, chosen).expect("preferences");
    let shared = app_settings::open(path.clone(), Rc::new(RefCell::new(None)));
    rig.desk.set_settings(shared);
    let ui = rig.ui(0);
    let page = ui.global::<ObsPage>();
    let linked = || -> Vec<String> {
        let bindings = Preferences::load(&path).midi_bindings;
        let does = bindings.iter().filter_map(|b| match &b.action {
            Action::ObsSwitch { scene } => Some(scene.clone()),
            Action::ObsTake => Some("take".into()),
            _ => None,
        });
        does.collect()
    };
    rig.until("the page to follow the preferences", |_| page.get_control());
    assert!(linked().is_empty() && !page.get_pads(), "nothing is linked by itself");

    page.invoke_pads_toggled(true);
    assert!(linked().is_empty() && page.get_can_make(), "the pads of this bank are empty");
    page.invoke_make_pads();
    let all = ["Intro", "Outro", "take"];
    rig.until("the new pads to be linked without another press", |_| linked() == all);
    assert!(Preferences::load(&path).midi_enabled);

    page.invoke_bank_selected(7);
    assert!(linked().is_empty(), "the pads left behind are free, and video pads are not touched");
    assert!(page.get_note().contains("video pads"));
    page.invoke_bank_selected(4);
    assert_eq!(linked(), all);

    page.invoke_control_toggled(false);
    assert!(linked().is_empty(), "no pad acts on OBS once it is not controlled");
    page.invoke_control_toggled(true);
    assert_eq!(linked(), all);
    page.invoke_pads_toggled(false);
    let kept = Preferences::load(&path).obs_setup;
    assert!(linked().is_empty() && !kept.pads, "turned off");
    assert_eq!((kept.scene_at(0), kept.scene_at(1), kept.take), (Some("Intro"), Some("Outro"), Some(3)));
}

#[test]
fn one_console_looks_as_before() {
    let rig = Rig::new(&[Source::Demo]);
    let consoles = rig.main().global::<Consoles>().get_list();
    assert!(consoles.row_count() <= 1);
    assert_eq!(rig.main().global::<Consoles>().get_title(), "OpenStentor");
    assert!(ElementHandle::find_by_accessible_label(&*rig.main(), "Demo console").next().is_some());
}

#[test]
fn the_mixes_of_the_only_console_are_kept_in_its_folder_and_know_its_channels() {
    let rig = Rig::new(&[Source::Demo]);
    let home = rig.main().session().home().expect("the folders of the console");
    let registry = openstentor_app::softmix::shared();
    assert_eq!(registry.folder().as_deref(), Some(home.config.as_path()));
    assert!(!registry.known_channels().is_empty(), "the console told what its channels are");
    registry.create("Kept", &registry.known_channels()).expect("a mix");
    let kept =
        std::fs::read_to_string(home.config.join("software-mixes.json")).expect("the file of the mixes");
    assert!(kept.contains("Kept"), "{kept}");
}

#[test]
fn both_consoles_are_in_the_navigation_and_one_is_shown() {
    let rig = Rig::pro_and_duo();
    let tabs = rig.tabs();
    assert_eq!(tabs.len(), 2);
    assert_ne!(tabs[0].name, tabs[1].name);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
    assert!(!rig.desk.is_visible(rig.id(1)));
    assert!(rig.main().global::<Consoles>().get_title().contains(tabs[0].name.as_str()));
    let label = format!("{}: Demo console", tabs[1].name);
    assert!(ElementHandle::find_by_accessible_label(&*rig.main(), &label).next().is_some());
}

#[test]
fn switching_shows_everything_of_the_other_and_comes_back_to_the_same_place() {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(Page::Recordings.index());
    main.global::<Selection>().set_channel(2);
    main.global::<RecordingsPage>().set_copy_open(true);
    main.global::<PadsPage>().set_library_open(true);
    let (pro, duo) =
        (rig.ui(0).get_physical_strips().row_count(), rig.ui(1).get_physical_strips().row_count());
    assert_ne!(pro, duo);

    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
    let main = rig.main();
    assert_eq!(main.get_physical_strips().row_count(), duo);
    assert_eq!(main.get_page(), Page::Recordings.index(), "the page stays");
    assert!(!main.global::<RecordingsPage>().get_copy_open(), "the panel belongs to the other console");
    assert!(!main.global::<PadsPage>().get_library_open());
    assert_ne!(main.global::<Selection>().get_channel(), 2);

    rig.choose(0);
    let main = rig.main();
    assert_eq!(main.get_physical_strips().row_count(), pro);
    assert!(main.global::<RecordingsPage>().get_copy_open() && main.global::<PadsPage>().get_library_open());
    assert_eq!(main.global::<Selection>().get_channel(), 2);
}

#[test]
fn every_window_takes_the_theme_those_to_come_too() {
    use openstentor_app::Theme;
    use openstentor_app::theme::Choice;
    let rig = Rig::pro_and_duo();
    rig.desk.set_theme(Choice::Dark);
    turn();
    let light = |console| rig.ui(console).global::<Theme>().get_light();
    assert!(!light(0) && !light(1));
    rig.choose(1);
    assert!(!rig.main().global::<Theme>().get_light(), "changing console changes nothing");
    rig.desk.set_theme(Choice::Light);
    turn();
    assert!(light(0) && light(1));
}

#[test]
fn the_window_acts_on_the_console_it_shows() {
    let rig = Rig::pro_and_duo();
    let before = [rig.muted(0, 0), rig.muted(1, 0)];
    rig.choose(1);
    rig.main().invoke_mute_toggled(0);
    rig.until("the mute of the second console", |rig| rig.muted(1, 0) != before[1]);
    assert_eq!(rig.muted(0, 0), before[0], "the first one did not move");
    rig.choose(0);
    rig.main().invoke_mute_toggled(0);
    rig.until("the mute of the first console", |rig| rig.muted(0, 0) != before[0]);
    assert_ne!(rig.muted(1, 0), before[1], "the second one did not move again");
}

#[test]
fn an_answer_that_comes_after_a_switch_finds_its_own_console() {
    let rig = Rig::pro_and_duo();
    let asked = rig.main().as_weak();
    rig.choose(1);
    let late = asked.upgrade().expect("its window");
    late.global::<MixesPage>().set_usb_note("late".into());
    assert_eq!(rig.ui(0).global::<MixesPage>().get_usb_note(), "late");
    assert_ne!(rig.main().global::<MixesPage>().get_usb_note(), "late");
}

#[test]
fn a_restore_asked_of_one_runs_on_it_while_the_other_is_shown() {
    let rig = Rig::pro_and_duo();
    let first = rig.roster.entries()[0].remote.clone();
    first.send(Command::SaveShowWith(SaveShow { name: Some("Evening".into()), ..SaveShow::default() }));
    let shows_dir = first.seat().home().shows;
    rig.until("the show", |_| !shows::list(&shows_dir).is_empty());
    let path = shows::list(&shows_dir)[0].path.clone();
    let before = [rig.muted(0, 1), rig.muted(1, 1)];
    first.send(Command::ToggleMute { strip: 1 });
    rig.until("the change to undo", |rig| rig.muted(0, 1) != before[0]);

    rig.choose(1);
    let mut job = RestoreJob::new(path);
    job.options = Options::allowing(Danger::Louder);
    job.pace = Pace::INSTANT;
    first.send(Command::Restore(Box::new(job)));
    rig.until("the restore", |rig| rig.muted(0, 1) == before[0]);
    rig.until("the word about it", |rig| rig.main().global::<Ui>().get_toast_open());
    let said = rig.main().global::<Ui>().get_toast_text();
    assert!(said.starts_with(rig.tabs()[0].name.as_str()), "{said}");
    assert!(!rig.main().global::<ShowRestore>().get_open(), "its panel is not on the other console");
    assert!(rig.ui(0).global::<ShowRestore>().get_finished());
    assert_eq!(rig.muted(1, 1), before[1]);
}

#[test]
fn a_message_of_the_console_that_is_not_shown_names_it_and_leads_to_it() {
    let rig = Rig::pro_and_duo();
    rig.ui(1).global::<Ui>().invoke_notify(ToastKind::Success, "Copied.".into());
    mock_elapsed_time(Duration::from_millis(600));
    let main = rig.main();
    let name = rig.tabs()[1].name.clone();
    assert_eq!(main.global::<Ui>().get_toast_text(), format!("{name}: Copied."));
    assert_eq!(main.global::<Ui>().get_toast_action(), "Show");
    main.global::<Ui>().invoke_toast_activated();
    turn();
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
}

#[test]
fn an_undo_offered_for_one_is_never_taken_for_the_other() {
    let rig = Rig::pro_and_duo();
    let undone = Rc::new(std::cell::Cell::new(0));
    for console in 0..2 {
        let undone = undone.clone();
        let bit = 1 << console;
        pages::on_toast_action(&rig.ui(console), ToastOwner::Shows, move |_| undone.set(undone.get() | bit));
    }
    let main = rig.main();
    pages::notify_action(&main, ToastOwner::Shows, ToastKind::Success, "Restored.", "Undo…");
    turn();
    rig.choose(1);
    let main = rig.main();
    assert!(main.global::<Ui>().get_toast_text().contains("Restored."));
    assert_eq!(main.global::<Ui>().get_toast_action(), "Show", "it no longer undoes anything here");
    main.global::<Ui>().invoke_toast_activated();
    turn();
    assert_eq!(undone.get(), 0);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
}

#[test]
fn a_text_being_typed_stays_in_its_window() {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(Page::Pads.index());
    main.global::<Consoles>().set_typed_on(Page::Pads.index());
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)), "the window kept its console");
    assert!(rig.desk.is_visible(rig.id(1)), "the other one opened beside it");
    assert!(rig.main().global::<Ui>().get_toast_text().contains("being typed"));
}

#[test]
fn a_question_that_waits_stays_in_its_window() {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(Page::Channels.index());
    main.global::<ChannelsPage>().set_confirm_phantom(true);
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
    assert!(rig.desk.is_visible(rig.id(1)));
    assert!(rig.main().global::<ChannelsPage>().get_confirm_phantom());
    assert!(!rig.ui(1).global::<ChannelsPage>().get_confirm_phantom());
}

#[test]
#[cfg_attr(
    windows,
    ignore = "showing a second window hangs in the testing backend on Windows; checked by hand there, E21-107"
)]
fn each_window_acts_on_its_own_console() {
    let rig = Rig::pro_and_duo();
    rig.desk.open_window(rig.id(1));
    turn();
    assert!(rig.desk.is_visible(rig.id(1)) && rig.tabs()[1].own_window);
    let before = [rig.muted(0, 2), rig.muted(1, 2)];
    rig.ui(1).invoke_mute_toggled(2);
    rig.until("the mute of the second console", |rig| rig.muted(1, 2) != before[1]);
    assert_eq!(rig.muted(0, 2), before[0]);
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)), "a console is never in two windows");
}

#[test]
fn closing_a_window_gives_its_console_back_to_the_navigation() {
    let rig = Rig::pro_and_duo();
    rig.desk.open_window(rig.id(1));
    turn();
    rig.ui(1).window().dispatch_event(WindowEvent::CloseRequested);
    turn();
    assert!(!rig.desk.is_visible(rig.id(1)) && !rig.tabs()[1].own_window);
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
}

#[test]
fn closing_the_first_window_leaves_the_other_one_in_charge() {
    let rig = Rig::pro_and_duo();
    rig.desk.open_window(rig.id(1));
    turn();
    rig.ui(0).window().dispatch_event(WindowEvent::CloseRequested);
    turn();
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
    assert!(!rig.desk.is_visible(rig.id(0)));
    rig.choose(0);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
}

#[test]
fn the_shown_console_can_leave_for_a_window_of_its_own() {
    let rig = Rig::pro_and_duo();
    rig.desk.open_window(rig.id(0));
    turn();
    assert_eq!(rig.desk.shown(), Some(rig.id(1)), "the other one took its place");
    assert!(rig.desk.is_visible(rig.id(0)));
}

#[test]
#[cfg_attr(
    windows,
    ignore = "showing a second window hangs in the testing backend on Windows; checked by hand there, E21-107"
)]
fn a_window_of_its_own_is_opened_again_the_next_time() {
    let rig = Rig::pro_and_duo();
    let key = rig.roster.entries()[1].remote.seat().key().expect("key");
    rig.desk.open_window(rig.id(1));
    turn();
    assert!(rig.registry.own_window(key));
    let (_, models) = (rig.id(1), [Source::Demo, Source::DemoDuo]);
    let home = tempfile::tempdir().expect("dir");
    let config = home.path().join("config");
    std::fs::create_dir_all(&config).expect("dir");
    let file = rig.dir.path().join("config/consoles.json");
    std::fs::copy(file, config.join("consoles.json")).expect("copy");
    drop(rig);
    let again = Rig::inside(home, &models);
    assert_eq!(again.desk.shown(), Some(again.id(0)));
    assert!(again.desk.is_visible(again.id(1)));
}

#[test]
fn what_the_mouse_holds_is_released_before_another_console_comes() {
    let rig = Rig::pro_and_duo();
    rig.main().invoke_pad_held(0, true);
    let held = |rig: &Rig| {
        let state = rig.roster.entries()[0].hub.snapshot().state;
        state.tree.as_ref().is_some_and(|tree| {
            let (_, panel) = tree.find("PHYSICALINTERFACE").expect("panel");
            panel
                .children_named("PADBUTTON")
                .any(|(_, b)| b.prop("padButtonPressed").and_then(|v| v.as_bool()) == Some(true))
        })
    };
    rig.until("the pad to go down", held);
    rig.choose(1);
    rig.until("the pad to go up", |rig| !held(rig));
}

#[test]
fn the_keyboard_chooses_a_console() {
    let rig = Rig::pro_and_duo();
    let ctrl = |text: &str| {
        let main = rig.main();
        let window = main.window();
        window.dispatch_event(WindowEvent::WindowActiveChanged(true));
        window.dispatch_event(WindowEvent::KeyPressed { text: Key::Control.into() });
        window.dispatch_event(WindowEvent::KeyPressed { text: text.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: text.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: Key::Control.into() });
        turn();
    };
    ctrl("2");
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
    ctrl("&");
    assert_eq!(rig.desk.shown(), Some(rig.id(0)), "the same key on a French keyboard");
    ctrl("3");
    assert_eq!(rig.desk.shown(), Some(rig.id(0)), "there is no third console");
}

#[test]
fn a_console_takes_the_name_it_is_given() {
    let rig = Rig::new(&[Source::Demo, Source::Demo]);
    let tabs = rig.tabs();
    assert_ne!(tabs[0].name, tabs[1].name, "two of the same model are told apart");
    rig.main().global::<Consoles>().invoke_rename(rig.id(1).number(), "Studio".into());
    assert_eq!(rig.tabs()[1].name, "Studio");
    rig.choose(1);
    assert_eq!(rig.main().global::<Consoles>().get_name(), "Studio");
    assert!(rig.main().global::<Consoles>().get_title().starts_with("Studio"));
    assert!(rig.roster.find("studio").is_ok());
}

#[test]
fn the_interface_mode_is_the_same_in_every_window() {
    let rig = Rig::pro_and_duo();
    rig.main().global::<Ui>().invoke_set_advanced(true);
    assert!(rig.ui(1).global::<Ui>().get_advanced());
}

#[test]
fn the_undo_of_the_pads_belongs_to_one_console() {
    let rig = Rig::pro_and_duo();
    let first = rig.roster.entries()[0].remote.clone();
    let name = |rig: &Rig, console: usize| {
        let tree = rig.roster.entries()[console].hub.snapshot().state.tree.expect("tree");
        pads::pads(&tree).into_iter().find(|p| p.index == 0).map(|p| p.name)
    };
    let before = [name(&rig, 0), name(&rig, 1)];
    rig.main().global::<PadsPage>().invoke_rename(0, "Opening".into());
    rig.until("the name", |rig| name(rig, 0).as_deref() == Some("Opening"));
    rig.choose(1);
    assert!(first.seat().key().is_some());
    assert_eq!(name(&rig, 1), before[1]);
}

#[test]
fn a_sound_kept_before_its_pad_changes_belongs_to_one_console() {
    let rig = Rig::pro_and_duo();
    let pad = |rig: &Rig, console: usize| {
        let tree = rig.roster.entries()[console].hub.snapshot().state.tree.expect("tree");
        pads::find_pad(&tree, 0).map(|p| (p.kind, p.name, p.file_path))
    };
    let kept =
        |rig: &Rig, console: usize| rig.roster.entries()[console].remote.seat().home().cache.join(kept::DIR);
    let other = pad(&rig, 1);
    rig.main().global::<PadsPage>().invoke_create(0, PadType::Effect.raw());
    rig.choose(1);
    rig.until("the new type", |rig| pad(rig, 0).is_some_and(|p| p.0 == PadType::Effect));
    rig.until("its undo", |rig| !rig.ui(0).global::<PadsPage>().get_undo_label().is_empty());
    assert!(rig.ui(1).global::<PadsPage>().get_undo_label().is_empty());
    assert_eq!(pad(&rig, 1), other);
    assert!(kept(&rig, 0).is_dir() && !kept(&rig, 1).exists());
}

#[test]
fn the_history_of_the_channels_belongs_to_one_console() {
    let rig = Rig::pro_and_duo();
    let phases = |rig: &Rig, console: usize| -> Vec<Option<bool>> {
        let tree = rig.roster.entries()[console].hub.snapshot().state.tree.expect("tree");
        let flips = tree.children_named("INPUTSOURCE");
        flips.map(|(_, s)| s.prop("inputPhaseFlip").and_then(|v| v.as_bool())).collect()
    };
    let before = [phases(&rig, 0), phases(&rig, 1)];
    let main = rig.main();
    main.set_page(Page::Channels.index());
    main.global::<ChannelsPage>().invoke_phase_changed(0, true);
    rig.until("the change", |rig| phases(rig, 0) != before[0]);
    rig.until("its undo", |rig| rig.ui(0).global::<ChannelsPage>().get_can_undo());
    let changed = phases(&rig, 0);

    rig.choose(1);
    let page = rig.main();
    assert!(!page.global::<ChannelsPage>().get_can_undo(), "the other console has nothing to take back");
    page.global::<ChannelsPage>().invoke_undo();
    page.global::<ChannelsPage>().invoke_step_confirmed(false);
    let muted = rig.muted(1, 0);
    page.invoke_mute_toggled(0);
    rig.until("something sent after it", |rig| rig.muted(1, 0) != muted);
    assert_eq!((phases(&rig, 0), phases(&rig, 1)), (changed, before[1].clone()));

    pages::forget_console(&rig.ui(1));
    rig.choose(0);
    assert!(rig.main().global::<ChannelsPage>().get_can_undo(), "the link of the other console is its own");
    rig.main().global::<ChannelsPage>().invoke_undo();
    rig.until("the phase as before", |rig| phases(rig, 0) == before[0]);
    assert_eq!(phases(&rig, 1), before[1]);
}

#[test]
fn the_question_before_an_undo_stays_with_its_console() {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(Page::Channels.index());
    main.global::<ChannelsPage>().set_confirm_step(true);
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
    assert!(rig.main().global::<ChannelsPage>().get_confirm_step());
    assert!(!rig.ui(1).global::<ChannelsPage>().get_confirm_step());
}

fn a_question_about_a_source_stays_on(page: Page) {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(page.index());
    main.global::<ChannelsPage>().set_confirm_source(true);
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(0)));
    assert!(rig.main().global::<ChannelsPage>().get_confirm_source());
    assert!(!rig.ui(1).global::<ChannelsPage>().get_confirm_source());
}

#[test]
fn the_question_about_a_source_stays_with_its_console() {
    a_question_about_a_source_stays_on(Page::Channels);
}

#[test]
fn the_question_about_a_source_stays_with_its_console_on_the_guide() {
    a_question_about_a_source_stays_on(Page::Guide);
}

#[test]
fn saved_shows_are_common_and_listed_again_after_a_switch() {
    let rig = Rig::pro_and_duo();
    let first = rig.roster.entries()[0].remote.clone();
    first.send(Command::SaveShowWith(SaveShow { name: Some("Evening".into()), ..SaveShow::default() }));
    rig.until("the show", |rig| rig.main().global::<ShowsPage>().get_total() == 1);
    rig.choose(1);
    assert_eq!(rig.main().global::<ShowsPage>().get_total(), 1);
}

#[test]
fn a_diagnostics_report_is_not_shown_for_another_console() {
    let rig = Rig::pro_and_duo();
    rig.main().global::<Connection>().set_report("the first console".into());
    rig.choose(1);
    assert_eq!(rig.main().global::<Connection>().get_report(), "");
}

#[test]
fn leaving_a_name_by_the_keyboard_never_renames_the_show_of_the_other() {
    let rig = Rig::pro_and_duo();
    let first = rig.roster.entries()[0].remote.clone();
    for name in ["Evening", "Morning"] {
        first.send(Command::SaveShowWith(SaveShow { name: Some(name.into()), ..SaveShow::default() }));
    }
    rig.until("both shows", |rig| rig.main().global::<ShowsPage>().get_total() == 2);
    let names = || {
        let mut names: Vec<String> =
            shows::list(&first.seat().home().shows).into_iter().map(|s| s.name).collect();
        names.sort();
        names
    };
    let listed: Vec<_> = rig.main().global::<ShowsPage>().get_shows().iter().map(|s| s.path).collect();
    rig.ui(0).global::<ShowsPage>().invoke_select(listed[0].clone());
    rig.ui(1).global::<ShowsPage>().invoke_select(listed[1].clone());
    let main = rig.main();
    main.set_page(Page::Shows.index());
    turn();
    ElementHandle::find_by_accessible_label(&*main, "Edit the name, notes and tags")
        .next()
        .expect("the key that edits the show")
        .invoke_accessible_default_action();
    turn();
    let field = ElementHandle::find_by_accessible_label(&*main, "Name of the show").next().expect("field");
    field.mock_single_click(slint::platform::PointerEventButton::Left);
    turn();
    rig.choose(1);
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
    turn();
    assert_eq!(names(), ["Evening", "Morning"]);
}

#[test]
fn the_copy_offered_by_a_notification_is_the_one_of_the_console_it_names() {
    let rig = Rig::new(&[Source::Demo, Source::Demo]);
    rig.main().set_page(Page::Channels.index());
    rig.desk.offer_latest_recording(Some(rig.id(1)));
    turn();
    assert_eq!(rig.desk.shown(), Some(rig.id(1)));
    let main = rig.main();
    assert_eq!(main.get_page(), Page::Recordings.index());
    assert!(main.global::<RecordingsPage>().get_copy_open(), "the copy of the console named");
    assert!(!rig.ui(0).global::<RecordingsPage>().get_copy_open(), "nothing of the other one");
}

#[test]
fn a_restore_and_its_undo_name_the_console_they_go_to() {
    let rig = Rig::pro_and_duo();
    let main = rig.main();
    main.set_page(Page::Shows.index());
    main.global::<openstentor_app::UnderTest>().set_restore(true);
    let panel = main.global::<ShowRestore>();
    panel.set_show_name("Evening".into());
    panel.set_can_apply(true);
    panel.set_open(true);
    let name = rig.tabs()[0].name.clone();
    let says = |label: &str| ElementHandle::find_by_accessible_label(&*rig.main(), label).next().is_some();
    assert!(says(&format!("Restore Evening to {name}")));
    assert!(says(&format!("{name} is saved first, so this can be undone.")));
    panel.set_ask_undo(true);
    assert!(says(&format!("Undo the restore on {name}?")));
}

#[test]
fn what_the_settings_connect_still_answers_after_a_switch() {
    let rig = Rig::pro_and_duo();
    let path = rig.dir.path().join("settings.json");
    let settings = pages::app_settings::open(path, Rc::new(std::cell::RefCell::new(None)));
    rig.desk.set_settings(settings);
    rig.choose(1);
    let main = rig.main();
    main.global::<PadsComputer>().invoke_refresh(3);
    assert_eq!(main.global::<PadsComputer>().get_pad(), 3, "the editor of a pad answers");
    assert!(main.global::<Ui>().invoke_level_db(0.2) < -1.0, "levels are still read in decibels");
}

#[test]
fn each_window_keeps_the_kind_of_its_mixer_through_a_switch() {
    let rig = Rig::pro_and_duo();
    let kinds = || [0, 1].map(|console| rig.ui(console).global::<Mixer>().get_kind());
    let expected = [MixerKind::ProIi, MixerKind::Duo];
    assert_eq!(kinds(), expected);
    rig.choose(1);
    assert_eq!(kinds(), expected);
    assert_eq!(rig.main().global::<Mixer>().get_kind(), MixerKind::Duo);
    rig.choose(0);
    assert_eq!(rig.main().global::<Mixer>().get_kind(), MixerKind::ProIi);
}
