//! Every control of the console page and of the shell, driven through the accessibility tree (or,
//! for gestures, through pointer events) against the simulated console. Each test is one line of
//! `docs/tests/04-console-page.md`: if a control does nothing, a test here fails.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::backend::Backend;
use openstentor_app::pages::{self, Editor, GuardedEditor};
use openstentor_app::worker::{Command, Link, Update};
use openstentor_app::{
    AppWindow, ChannelsPage, Connection, MixesPage, PadsPage, RecordingsPage, Selection, Status, ToastKind,
    Ui, bridge, gui,
};
use openstentor_device::{Capabilities, Capability, SimulatedConsole};
use openstentor_protocol::{Node, Value};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

const FADER_HINT: &str = "Physical fader: move it by hand on the console";

struct Rig {
    ui: AppWindow,
    console: Console,
    dir: PathBuf,
    _temp: tempfile::TempDir,
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1));
}

fn refresh(ui: &AppWindow, console: &Console, dir: &std::path::Path) {
    let state = {
        let mut backend = console.borrow_mut();
        let _ = backend.pump(Duration::from_millis(5));
        let _ = backend.pump(Duration::from_millis(5));
        backend.state()
    };
    bridge::apply(ui, Update::State(state), dir);
}

fn execute(console: &Console, command: Command) {
    let mut backend = console.borrow_mut();
    let _ = match command {
        Command::SetLevel { strip, level } => backend.set_level(strip, level),
        Command::HandBack { strip } => backend.hand_back(strip),
        Command::Press(button) => backend.press(button),
        Command::ToggleMute { strip } => backend.toggle_mute(strip),
        Command::StepBank(step) => backend.step_bank(step),
        Command::Edit(edit) => backend.edit(edit),
        _ => Ok(()),
    };
}

impl Rig {
    fn new() -> Rig {
        Rig::with(SimulatedConsole::realistic(), 1280, 800)
    }

    fn with(console: SimulatedConsole, width: u32, height: u32) -> Rig {
        i_slint_backend_testing::init_no_event_loop();
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path().to_path_buf();
        let ui = AppWindow::new().expect("window");
        gui::prepare(&ui, &dir);
        ui.window().set_size(LogicalSize::new(width as f32, height as f32));
        let backend =
            Backend::connect(console, Some("1.7.7".into()), Duration::from_secs(1)).expect("connect");
        let console: Console = Rc::new(RefCell::new(backend));
        console.borrow_mut().set_capabilities(Capabilities::none());

        let (weak, c, d) = (ui.as_weak(), console.clone(), dir.clone());
        let after: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &c, &d);
            }
        });
        let (c, a) = (console.clone(), after.clone());
        gui::wire_console(
            &ui,
            Rc::new(move |command| {
                execute(&c, command);
                a();
            }),
        );
        ui.set_physical_level(false);
        let after_guarded = after.clone();
        let (c, a) = (console.clone(), after);
        let editor: Editor = Rc::new(move |edit| {
            execute(&c, Command::Edit(edit));
            a();
        });
        pages::wire_all(&ui, &editor);
        let (c, a) = (console.clone(), after_guarded);
        let guarded: GuardedEditor = Rc::new(move |edit| {
            let _ = c.borrow_mut().edit_guarded(edit);
            a();
        });
        pages::wire_guarded(&ui, &editor, &guarded);

        bridge::apply(&ui, Update::Link { link: Link::Demo, detail: String::new() }, &dir);
        refresh(&ui, &console, &dir);
        settle();
        Rig { ui, console, dir, _temp: temp }
    }

    fn refresh(&self) {
        refresh(&self.ui, &self.console, &self.dir);
        settle();
    }

    fn find(&self, label: &str) -> ElementHandle {
        settle();
        ElementHandle::find_by_accessible_label(&*self.ui, label)
            .next()
            .unwrap_or_else(|| panic!("no element labelled {label:?}"))
    }

    fn find_role(&self, label: &str, role: AccessibleRole) -> ElementHandle {
        settle();
        ElementHandle::find_by_accessible_label(&*self.ui, label)
            .find(|e| e.accessible_role() == Some(role))
            .unwrap_or_else(|| panic!("no {role:?} labelled {label:?}"))
    }

    fn has(&self, label: &str) -> bool {
        settle();
        ElementHandle::find_by_accessible_label(&*self.ui, label).next().is_some()
    }

    /// Activates the control the way a screen reader does.
    fn press(&self, label: &str) {
        self.find(label).invoke_accessible_default_action();
        self.refresh();
    }

    fn press_role(&self, label: &str, role: AccessibleRole) {
        self.find_role(label, role).invoke_accessible_default_action();
        self.refresh();
    }

    fn key(&self, key: Key) {
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::WindowActiveChanged(true));
        window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
        self.refresh();
    }

    fn down(&self, at: LogicalPosition) {
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::PointerMoved { position: at });
        window.dispatch_event(WindowEvent::PointerPressed { position: at, button: PointerEventButton::Left });
        settle();
    }

    fn up(&self, at: LogicalPosition) {
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::PointerMoved { position: at });
        window
            .dispatch_event(WindowEvent::PointerReleased { position: at, button: PointerEventButton::Left });
        self.refresh();
    }

    fn click_at(&self, label: &str) {
        self.find(label).mock_single_click(PointerEventButton::Left);
        self.refresh();
    }

    fn drag(&self, label: &str, dx: f32, dy: f32) {
        let element = self.find(label);
        let from = centre(&element);
        element.mock_drag(LogicalPosition::new(from.x + dx, from.y + dy), PointerEventButton::Left);
        self.refresh();
    }

    fn tree(&self) -> Node {
        self.console.borrow().tree().cloned().expect("tree")
    }

    fn page(&self) -> i32 {
        self.ui.get_page()
    }

    fn open_page(&self, page: i32) {
        self.ui.set_page(page);
        settle();
    }

    fn advanced(&self, on: bool) {
        self.ui.global::<Ui>().set_advanced(on);
        settle();
    }

    fn strip(&self, index: usize) -> openstentor_app::Strip {
        let physical = self.ui.get_physical_strips();
        if index < physical.row_count() {
            physical.row_data(index).expect("strip")
        } else {
            self.ui.get_virtual_strips().row_data(index - physical.row_count()).expect("strip")
        }
    }

    fn pad(&self, slot: usize) -> openstentor_app::Pad {
        self.ui.get_pads().row_data(slot).expect("pad")
    }

    fn physical_level(&self, on: bool) {
        let capabilities =
            if on { Capabilities::none().with(Capability::PhysicalLevel) } else { Capabilities::none() };
        self.console.borrow_mut().set_capabilities(capabilities);
        self.ui.set_physical_level(on);
        settle();
    }

    fn selected(&self) -> (i32, bool) {
        let selection = self.ui.global::<Selection>();
        (selection.get_channel(), selection.get_panel())
    }
}

fn centre(element: &ElementHandle) -> LogicalPosition {
    let (at, size) = (element.absolute_position(), element.size());
    LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0)
}

fn channel_prop(tree: &Node, index: usize, name: &str) -> Option<Value> {
    tree.children_named("CHANNEL").nth(index)?.1.prop(name).cloned()
}

fn pad_button(tree: &Node, slot: usize) -> Option<bool> {
    let (_, panel) = tree.find("PHYSICALINTERFACE")?;
    panel.children_named("PADBUTTON").nth(slot)?.1.prop("padButtonPressed")?.as_bool()
}

fn monitor_muted(rig: &Rig) -> bool {
    rig.ui.global::<MixesPage>().get_monitor_muted()
}

fn recording(rig: &Rig) -> bool {
    rig.ui.global::<RecordingsPage>().get_recording()
}

fn with_hold_pad() -> SimulatedConsole {
    let mut console = SimulatedConsole::realistic();
    let tree = console.tree.as_mut().expect("tree");
    let (path, _) = tree.find("SOUNDPADS").expect("pads");
    let pads = tree.at_mut(&path).expect("pads node");
    for pad in &mut pads.children {
        if pad.prop("padIdx").and_then(Value::as_i64) == Some(0) {
            pad.set("padPlayMode", Value::Int(1));
        }
    }
    console
}

fn open_panel(rig: &Rig, key: &str, details: &str) {
    rig.press(key);
    assert!(rig.has(details), "{key} opens {details}");
}

// ---- Channel keys and the panel (E04-40 to E04-55) --------------------------------------------

#[test]
fn e04_40_a_channel_key_opens_its_panel() {
    let rig = Rig::new();
    assert!(!rig.has("Details of channel 1"));
    rig.press("Channel 1");
    assert!(rig.has("Details of channel 1"));
    assert_eq!(rig.selected(), (0, true));
    assert_eq!(rig.find("Channel 1").accessible_checked(), Some(true));
    rig.press("Channel 4");
    assert!(rig.has("Details of channel 4") && !rig.has("Details of channel 1"));
}

#[test]
fn e04_41_a_second_press_closes_the_panel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 2", "Details of channel 2");
    rig.press("Channel 2");
    assert!(!rig.has("Details of channel 2"));
    assert!(!rig.selected().1);
}

#[test]
fn e04_42_the_panel_follows_the_key_pressed() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    rig.press("Channel 5");
    assert!(rig.has("Details of channel 5"));
    assert!(!rig.has("Details of channel 1"));
    assert_eq!(rig.ui.global::<ChannelsPage>().get_selected(), 4);
}

#[test]
fn e04_43_the_close_key_closes_the_panel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 3", "Details of channel 3");
    rig.press("Close channel 3");
    assert!(!rig.has("Details of channel 3"));
    assert!(!rig.selected().1);
}

#[test]
fn e04_44_escape_closes_the_panel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 3", "Details of channel 3");
    rig.key(Key::Escape);
    assert!(!rig.has("Details of channel 3"));
}

#[test]
fn e04_45_in_advanced_mode_the_strip_is_permanent_and_follows_the_key() {
    let rig = Rig::new();
    rig.advanced(true);
    assert!(rig.has("Details of channel 1"));
    assert!(!rig.has("Close channel 1"), "nothing to close in advanced mode");
    rig.press("Channel 3");
    assert!(rig.has("Details of channel 3"));
    rig.press("Channel 3");
    assert!(rig.has("Details of channel 3"), "a second press does not close it");
}

#[test]
fn e04_46_the_panel_changes_the_source() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    let before = channel_prop(&rig.tree(), 0, "channelInputSource");
    rig.find_role("Input source of channel 1", AccessibleRole::Combobox).set_accessible_value("3");
    rig.refresh();
    if rig.has("Some sources may be heard at once") {
        rig.press("Apply anyway");
    }
    for _ in 0..50 {
        if channel_prop(&rig.tree(), 0, "channelInputSource") != before {
            break;
        }
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(200));
        rig.refresh();
    }
    assert_ne!(channel_prop(&rig.tree(), 0, "channelInputSource"), before);
}

#[test]
fn e04_47_the_panel_sets_the_microphone_gain() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    let wanted = rig.ui.global::<ChannelsPage>().get_gain() - 5;
    rig.find_role("Gain of channel 1", AccessibleRole::Slider).set_accessible_value(wanted.to_string());
    rig.refresh();
    assert_eq!(rig.ui.global::<ChannelsPage>().get_gain(), wanted);
}

#[test]
fn e04_48_phantom_power_asks_once_and_then_turns_on() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    let page = rig.ui.global::<ChannelsPage>();
    assert!(page.get_phantom(), "the demo input starts with 48 V");
    rig.press_role("Phantom power of channel 1", AccessibleRole::Checkbox);
    assert!(!page.get_phantom(), "turning off is immediate");
    rig.press_role("Phantom power of channel 1", AccessibleRole::Checkbox);
    assert!(rig.has("Turn on phantom power?"), "turning on asks first");
    assert!(!page.get_phantom());
    rig.press("Turn on phantom power");
    assert!(page.get_phantom());
    assert!(!rig.has("Turn on phantom power?"));
}

#[test]
fn e04_49_refusing_the_phantom_question_changes_nothing() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    rig.press_role("Phantom power of channel 1", AccessibleRole::Checkbox);
    rig.press_role("Phantom power of channel 1", AccessibleRole::Checkbox);
    rig.press("Cancel");
    assert!(!rig.has("Turn on phantom power?"));
    assert!(!rig.ui.global::<ChannelsPage>().get_phantom());
}

#[test]
fn e04_50_the_panel_turns_voice_processing_off_and_on() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    assert_eq!(channel_prop(&rig.tree(), 0, "channelBypassProcessing"), Some(Value::Bool(false)));
    rig.press_role("Voice processing of channel 1", AccessibleRole::Switch);
    assert_eq!(channel_prop(&rig.tree(), 0, "channelBypassProcessing"), Some(Value::Bool(true)));
    rig.press_role("Voice processing of channel 1", AccessibleRole::Switch);
    assert_eq!(channel_prop(&rig.tree(), 0, "channelBypassProcessing"), Some(Value::Bool(false)));
}

#[test]
fn e04_51_the_panel_moves_a_virtual_level() {
    let rig = Rig::new();
    rig.click_at("Fader V1");
    assert!(rig.has("Details of channel V1"), "a tap on a virtual strip opens its panel");
    let before = rig.strip(6).level;
    rig.find_role("Level of channel V1", AccessibleRole::Slider).invoke_accessible_increment_action();
    rig.refresh();
    assert!(rig.strip(6).level > before + 0.01);
}

#[test]
fn e04_52_the_panel_listens_to_a_channel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 2", "Details of channel 2");
    assert!(!rig.ui.get_listening().row_data(1).expect("listen"));
    rig.press("Listen to channel 2");
    assert!(rig.ui.get_listening().row_data(1).expect("listen"));
    rig.press("Listen to channel 2");
    assert!(!rig.ui.get_listening().row_data(1).expect("listen"));
}

#[test]
fn e04_53_the_panel_mutes_a_channel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    assert!(!rig.strip(0).muted);
    rig.press("Mute channel 1");
    assert!(rig.strip(0).muted);
    rig.press("Mute channel 1");
    assert!(!rig.strip(0).muted);
}

#[test]
fn e04_54_all_settings_opens_the_channels_page_on_that_channel() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 4", "Details of channel 4");
    rig.press("Open channel 4");
    assert_eq!(rig.page(), 3);
    assert_eq!(rig.ui.global::<ChannelsPage>().get_selected(), 3);
    assert_eq!(rig.ui.global::<Selection>().get_channel(), 3);
}

#[test]
fn e04_55_a_physical_channel_panel_says_its_fader_is_moved_by_hand() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 1", "Details of channel 1");
    assert!(rig.has("A physical fader is moved by hand on the console."));
    let offered = ElementHandle::find_by_accessible_label(&*rig.ui, "Level of channel 1")
        .any(|e| e.accessible_role() == Some(AccessibleRole::Slider));
    assert!(!offered, "the level of a physical fader is not offered to the software");
}

#[test]
fn what_the_panel_says_of_a_physical_fader_stays_inside_a_small_window() {
    let rig = Rig::with(SimulatedConsole::realistic(), 900, 700);
    open_panel(&rig, "Channel 1", "Details of channel 1");
    let said = ElementHandle::find_by_accessible_label(
        &*rig.ui,
        "A physical fader is moved by hand on the console.",
    )
    .next()
    .expect("the sentence");
    let key = ElementHandle::find_by_accessible_label(&*rig.ui, "Open channel 1").next().expect("the key");
    let end = |e: &ElementHandle| e.absolute_position().x + e.size().width;
    assert!(end(&said) <= end(&key) + 1.0, "it ends at {}, the column at {}", end(&said), end(&key));
}

// ---- Physical faders, listen and mute (E04-56 to E04-61) --------------------------------------

#[test]
fn e04_56_a_press_on_a_physical_fader_explains_why_it_does_not_move() {
    let rig = Rig::new();
    assert!(!rig.has(FADER_HINT));
    rig.click_at("Fader 2");
    assert!(rig.has(FADER_HINT));
    let before = rig.strip(1).level;
    rig.drag("Fader 2", 0.0, 60.0);
    assert!((rig.strip(1).level - before).abs() < 1e-6, "the software does not move it");
    assert!(rig.has(FADER_HINT));
}

#[test]
fn e04_57_with_physical_level_a_drag_detaches_the_channel_and_shows_the_way_back() {
    let rig = Rig::new();
    rig.physical_level(true);
    let before = rig.strip(0);
    assert!(!before.detached);
    rig.drag("Fader 1", 0.0, 80.0);
    let after = rig.strip(0);
    assert!(after.detached, "the channel is set apart from its fader");
    assert!(after.level < before.level - 0.05, "the level followed the drag");
    assert!((after.anchor - before.anchor).abs() < 1e-3, "the physical fader did not move");
    assert!(rig.has("Details of channel 1"), "the panel opens, with the way back");
    assert!(rig.has("Give channel 1 back to its fader"));
}

#[test]
fn e04_58_give_back_to_the_fader_puts_the_level_on_the_fader() {
    let rig = Rig::new();
    rig.physical_level(true);
    rig.drag("Fader 1", 0.0, 80.0);
    assert!(rig.strip(0).detached);
    rig.press("Give channel 1 back to its fader");
    let strip = rig.strip(0);
    assert!(!strip.detached);
    assert!((strip.level - strip.anchor).abs() < 0.02);
    assert!(!rig.has("Give channel 1 back to its fader"));
}

#[test]
fn im6_a_channel_openstentor_did_not_unlink_has_no_way_back_and_keeps_its_levels() {
    let rig = Rig::new();
    assert!(rig.strip(4).detached, "this channel has an offset");
    assert!(!rig.strip(4).can_hand_back);
    open_panel(&rig, "Channel 5", "Details of channel 5");
    assert!(!rig.has("Give channel 5 back to its fader"));
    let before = rig.tree();
    rig.ui.invoke_hand_back(4);
    rig.refresh();
    assert_eq!(rig.tree(), before, "nothing is written");
}

#[test]
fn im6_giving_a_channel_back_can_be_undone() {
    let rig = Rig::new();
    rig.physical_level(true);
    rig.drag("Fader 1", 0.0, 80.0);
    let apart = rig.strip(0).level;
    rig.press("Give channel 1 back to its fader");
    assert!(!rig.strip(0).detached);
    rig.ui.global::<Ui>().invoke_toast_activated();
    rig.refresh();
    assert!((rig.strip(0).level - apart).abs() < 1e-3 && rig.strip(0).can_hand_back);
}

#[test]
fn e04_59_the_listen_key_listens() {
    let rig = Rig::new();
    rig.press("Listen 3");
    assert!(rig.ui.get_listening().row_data(2).expect("listen"));
    rig.press("Listen 3");
    assert!(!rig.ui.get_listening().row_data(2).expect("listen"));
}

#[test]
fn e04_60_the_mute_key_mutes() {
    let rig = Rig::new();
    rig.press("Mute 4");
    assert!(rig.strip(3).muted);
    rig.press("Mute 4");
    assert!(!rig.strip(3).muted);
}

#[test]
fn e04_61_a_virtual_strip_of_the_screen_has_its_own_mute() {
    let rig = Rig::new();
    rig.press("Mute V2");
    assert!(rig.strip(7).muted);
    rig.press("Mute V2");
    assert!(!rig.strip(7).muted);
}

// ---- Pads (E04-62 to E04-70) ------------------------------------------------------------------

#[test]
fn e04_62_a_pad_plays_when_pressed_by_keyboard_or_assistive_technology() {
    let rig = Rig::new();
    assert!(!rig.pad(0).active);
    rig.press("Pad 1");
    assert!(rig.pad(0).active);
    assert_eq!(rig.find("Pad 1").accessible_checked(), Some(true));
}

#[test]
fn e04_63_a_hold_pad_holds_while_the_mouse_button_is_down() {
    let rig = Rig::with(with_hold_pad(), 1280, 800);
    assert!(rig.pad(0).hold);
    let at = centre(&rig.find("Pad 1"));
    rig.down(at);
    rig.refresh();
    assert_eq!(pad_button(&rig.tree(), 0), Some(true));
    assert!(rig.pad(0).active, "it plays while held");
    rig.up(at);
    assert_eq!(pad_button(&rig.tree(), 0), Some(false));
    assert!(!rig.pad(0).active, "it stops on release");
}

#[test]
fn e04_64_a_short_click_plays_a_toggle_pad() {
    let rig = Rig::new();
    rig.click_at("Pad 2");
    assert!(rig.pad(1).active);
    rig.click_at("Pad 2");
    assert!(!rig.pad(1).active, "a toggle pad stops on the next press");
}

#[test]
fn e04_65_a_long_press_edits_the_pad() {
    let rig = Rig::new();
    let at = centre(&rig.find("Pad 3"));
    rig.down(at);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(700));
    assert_eq!(rig.page(), 4);
    assert_eq!(rig.ui.global::<PadsPage>().get_selected_slot(), 2);
    assert_eq!(rig.ui.global::<Selection>().get_pad(), 2);
    assert!(!rig.pad(2).active, "editing does not play it");
}

#[test]
fn e04_66_an_empty_pad_opens_the_creation_of_a_pad() {
    let rig = Rig::new();
    rig.press("Next bank");
    rig.press("Next bank");
    assert_eq!(rig.ui.get_pad_bank(), 2);
    assert!(!rig.pad(1).assigned);
    assert_eq!(rig.find("Pad 2").accessible_description().as_deref(), Some("Empty, press to add a sound"));
    rig.press("Pad 2");
    assert_eq!(rig.page(), 4);
    assert_eq!(rig.ui.global::<PadsPage>().get_selected_slot(), 1);
}

#[test]
fn e04_67_the_next_bank_key_shows_the_next_bank() {
    let rig = Rig::new();
    assert_eq!(rig.ui.get_pad_bank(), 0);
    rig.press("Next bank");
    assert_eq!(rig.ui.get_pad_bank(), 1);
    assert_eq!(rig.pad(0).label, "Robot");
}

#[test]
fn e04_68_the_previous_bank_key_shows_the_previous_bank() {
    let rig = Rig::new();
    rig.press("Next bank");
    rig.press("Previous bank");
    assert_eq!(rig.ui.get_pad_bank(), 0);
}

fn gutter(rig: &Rig) -> LogicalPosition {
    let (first, second) = (rig.find("Pad 1"), rig.find("Pad 2"));
    let (a, b) = (first.absolute_position(), second.absolute_position());
    LogicalPosition::new(a.x + first.size().width / 2.0, (a.y + first.size().height + b.y) / 2.0)
}

#[test]
fn e04_69_the_wheel_on_the_pad_area_changes_bank() {
    let rig = Rig::new();
    let at = gutter(&rig);
    rig.ui.window().dispatch_event(WindowEvent::PointerMoved { position: at });
    rig.ui.window().dispatch_event(WindowEvent::PointerScrolled {
        position: at,
        delta_x: 0.0,
        delta_y: -30.0,
    });
    rig.refresh();
    assert_eq!(rig.ui.get_pad_bank(), 1);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(400));
    rig.ui.window().dispatch_event(WindowEvent::PointerScrolled {
        position: at,
        delta_x: 0.0,
        delta_y: 30.0,
    });
    rig.refresh();
    assert_eq!(rig.ui.get_pad_bank(), 0);
}

#[test]
fn e04_70_a_sideways_swipe_on_the_pad_area_changes_bank() {
    let rig = Rig::new();
    let at = gutter(&rig);
    rig.down(at);
    rig.up(LogicalPosition::new(at.x - 120.0, at.y));
    assert_eq!(rig.ui.get_pad_bank(), 1);
    let at = gutter(&rig);
    rig.down(at);
    rig.up(LogicalPosition::new(at.x + 120.0, at.y));
    assert_eq!(rig.ui.get_pad_bank(), 0);
}

// ---- Record key, headphones, encoder (E04-71 to E04-76) ---------------------------------------

#[test]
fn e04_71_the_record_key_records_and_pauses() {
    let rig = Rig::new();
    assert!(!recording(&rig));
    rig.press("Record");
    assert!(recording(&rig));
    assert_eq!(rig.find("Record").accessible_description().as_deref(), Some("Recording"));
    rig.press("Record");
    assert_eq!(rig.find("Record").accessible_description().as_deref(), Some("Paused"));
}

#[test]
fn e04_72_the_record_key_follows_the_mouse_button() {
    let rig = Rig::new();
    let at = centre(&rig.find("Record"));
    rig.down(at);
    rig.up(at);
    assert!(recording(&rig));
}

#[test]
fn e04_73_a_headphone_knob_opens_the_settings_of_that_output() {
    let rig = Rig::new();
    assert!(rig.find("Headphones 2").accessible_description().is_some());
    rig.press("Headphones 2");
    assert_eq!(rig.page(), 5);
    assert_eq!(rig.ui.global::<Selection>().get_output(), 1);
}

#[test]
fn e04_74_the_encoder_turns_the_selected_virtual_channel() {
    let rig = Rig::new();
    let before = rig.strip(6).level;
    rig.find("Encoder").invoke_accessible_increment_action();
    rig.refresh();
    assert!(rig.strip(6).level > before + 0.01, "V1 is the first one the encoder moves");
}

#[test]
fn e04_75_pressing_the_encoder_opens_the_channel_it_turns() {
    let rig = Rig::new();
    rig.press("Encoder");
    assert!(rig.has("Details of channel V1"));
    rig.press("Encoder");
    assert!(!rig.has("Details of channel V1"));
}

#[test]
fn e04_76_the_encoder_follows_the_selected_virtual_channel() {
    let rig = Rig::new();
    rig.click_at("Fader V3");
    assert!(rig.has("Details of channel V3"));
    let before = rig.strip(8).level;
    rig.find("Encoder").invoke_accessible_increment_action();
    rig.refresh();
    assert!(rig.strip(8).level > before + 0.01);
}

// ---- The touchscreen (E04-77 to E04-93) -------------------------------------------------------

#[test]
fn e04_77_record_on_the_screen_records() {
    let rig = Rig::new();
    rig.press("Screen record");
    assert!(recording(&rig));
    assert_eq!(rig.find("Screen record").accessible_description().as_deref(), Some("Recording"));
}

#[test]
fn e04_78_the_time_on_the_screen_opens_the_recordings() {
    let rig = Rig::new();
    let elapsed = rig.ui.global::<RecordingsPage>().get_elapsed();
    assert_eq!(rig.find("Screen recording time").accessible_description().as_deref(), Some(elapsed.as_str()));
    rig.press("Screen recording time");
    assert_eq!(rig.page(), 7);
}

#[test]
fn e04_79_the_storage_on_the_screen_opens_the_recordings() {
    let rig = Rig::new();
    rig.press("Screen storage");
    assert_eq!(rig.page(), 7);
}

#[test]
fn e04_80_the_speaker_on_the_screen_mutes_the_monitors() {
    let rig = Rig::new();
    assert!(!monitor_muted(&rig));
    rig.press("Screen speaker");
    assert!(monitor_muted(&rig), "muting is immediate");
}

#[test]
fn e04_81_unmuting_the_speakers_asks_first() {
    let rig = Rig::new();
    rig.press("Screen speaker");
    rig.press("Screen speaker");
    assert!(rig.has("Unmute the speakers?"));
    assert!(monitor_muted(&rig));
    rig.press("Cancel");
    assert!(monitor_muted(&rig));
    rig.press("Screen speaker");
    rig.press("Unmute the speakers");
    assert!(!monitor_muted(&rig));
}

#[test]
fn e04_82_the_main_meters_open_the_mixes() {
    let rig = Rig::new();
    rig.press("Screen main level");
    assert_eq!(rig.page(), 5);
    assert_eq!(rig.ui.global::<Selection>().get_output(), -1);
}

#[test]
fn e04_83_the_wheel_on_the_screen_opens_the_settings() {
    let rig = Rig::new();
    rig.press("Screen settings");
    assert_eq!(rig.page(), 6);
}

#[test]
fn e04_84_the_name_of_a_physical_strip_on_the_screen_opens_the_channel() {
    let rig = Rig::new();
    rig.press("Screen channel 3");
    assert!(rig.has("Details of channel 3"));
    rig.press("Screen channel 3");
    assert!(!rig.has("Details of channel 3"));
}

#[test]
fn e04_85_dragging_a_physical_strip_on_the_screen_explains_why_it_stays() {
    let rig = Rig::new();
    let before = rig.strip(2).level;
    rig.drag("Screen fader 3", 0.0, 12.0);
    assert!(rig.has(FADER_HINT));
    assert!((rig.strip(2).level - before).abs() < 1e-6);
}

#[test]
fn e04_86_a_tap_on_a_physical_strip_on_the_screen_opens_it_without_a_hint() {
    let rig = Rig::new();
    rig.click_at("Screen fader 2");
    assert!(rig.has("Details of channel 2"));
    assert!(!rig.has(FADER_HINT));
}

#[test]
fn e04_87_a_virtual_strip_of_the_screen_sets_its_level_by_value() {
    let rig = Rig::new();
    rig.find_role("Fader V1", AccessibleRole::Slider)
        .set_accessible_value(format!("{:.1}", openstentor_device::level::position_to_db(0.25) as f32));
    rig.refresh();
    assert!((rig.strip(6).level - 0.25).abs() < 0.02);
}

#[test]
fn e04_88_dragging_a_virtual_strip_of_the_screen_moves_its_level() {
    let rig = Rig::new();
    let before = rig.strip(7).level;
    rig.drag("Fader V2", 0.0, -14.0);
    assert!(rig.strip(7).level > before + 0.02);
    assert!(!rig.has("Details of channel V2"), "a drag does not open the panel");
}

#[test]
fn e04_89_with_physical_level_a_physical_strip_of_the_screen_can_be_dragged() {
    let rig = Rig::new();
    rig.physical_level(true);
    let before = rig.strip(2);
    rig.drag("Screen fader 3", 0.0, 14.0);
    let after = rig.strip(2);
    assert!(after.level < before.level - 0.02);
    assert!(after.detached);
    assert!(rig.has("Details of channel 3"));
}

// ---- The selection travels with the page (E04-94 to E04-98) -----------------------------------

#[test]
fn e04_94_the_channel_opened_on_the_console_is_the_one_of_the_channels_page() {
    let rig = Rig::new();
    open_panel(&rig, "Channel 5", "Details of channel 5");
    rig.press("Open channel 5");
    assert_eq!(rig.ui.global::<ChannelsPage>().get_selected(), 4);
    rig.press("Console");
    assert_eq!(rig.page(), 0);
    assert_eq!(rig.selected(), (4, true), "coming back keeps the channel and its panel");
    assert!(rig.has("Details of channel 5"));
}

#[test]
fn e04_95_a_channel_chosen_on_another_page_is_the_one_of_the_console() {
    let rig = Rig::new();
    rig.press("Channels");
    rig.ui.global::<ChannelsPage>().invoke_select(2);
    settle();
    assert_eq!(rig.ui.global::<Selection>().get_channel(), 2);
    rig.press("Console");
    rig.advanced(true);
    assert!(rig.has("Details of channel 3"));
}

#[test]
fn e04_96_the_pad_opened_on_the_console_is_the_one_of_the_pads_page_and_stays() {
    let rig = Rig::new();
    let at = centre(&rig.find("Pad 5"));
    rig.down(at);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(700));
    assert_eq!(rig.page(), 4);
    assert_eq!(rig.ui.global::<PadsPage>().get_selected_slot(), 4);
    rig.press("Console");
    rig.press("Pads");
    assert_eq!(rig.ui.global::<PadsPage>().get_selected_slot(), 4);
    assert_eq!(rig.ui.global::<Selection>().get_pad(), 4);
}

#[test]
fn e04_97_the_output_opened_on_the_console_is_kept_for_the_mixes_page() {
    let rig = Rig::new();
    rig.press("Headphones 3");
    assert_eq!(rig.page(), 5);
    rig.press("Console");
    rig.press("Mixes");
    assert_eq!(rig.ui.global::<Selection>().get_output(), 2);
}

#[test]
fn e04_98_the_speaker_menu_entry_selects_the_monitor_output() {
    let rig = Rig::new();
    rig.ui.global::<Selection>().invoke_open_output(rig.ui.global::<Selection>().get_monitor());
    settle();
    assert_eq!(rig.page(), 5);
    assert_eq!(rig.ui.global::<Selection>().get_output(), 4);
}

// ---- The shell (E04-100 to E04-124) -----------------------------------------------------------

macro_rules! navigates {
    ($name:ident, $label:expr, $page:expr) => {
        #[test]
        fn $name() {
            let rig = Rig::new();
            rig.press($label);
            assert_eq!(rig.page(), $page);
            assert_eq!(rig.find($label).accessible_item_selected(), Some(true));
        }
    };
}

navigates!(e04_100_navigation_console, "Console", 0);
navigates!(e04_101_navigation_channels, "Channels", 3);
navigates!(e04_102_navigation_pads, "Pads", 4);
navigates!(e04_103_navigation_mixes, "Mixes", 5);
navigates!(e04_104_navigation_recordings, "Recordings", 7);
navigates!(e04_105_navigation_shows, "Shows", 1);
navigates!(e04_106_navigation_settings, "Settings", 6);
navigates!(e04_107_navigation_about, "About", 2);

#[test]
fn e04_108_the_switch_turns_advanced_mode_on() {
    let rig = Rig::new();
    assert!(!rig.ui.global::<Ui>().get_advanced());
    rig.press("Advanced interface");
    assert!(rig.ui.global::<Ui>().get_advanced());
    assert!(rig.has("Details of channel 1"));
}

#[test]
fn e04_109_the_switch_turns_simple_mode_back_on() {
    let rig = Rig::new();
    rig.advanced(true);
    rig.press("Simple interface");
    assert!(!rig.ui.global::<Ui>().get_advanced());
    assert!(!rig.has("Details of channel 1"));
}

#[test]
fn e04_110_the_compact_navigation_has_its_own_mode_key() {
    let rig = Rig::with(SimulatedConsole::realistic(), 900, 600);
    assert!(rig.ui.global::<Ui>().get_compact());
    rig.press("Advanced interface");
    assert!(rig.ui.global::<Ui>().get_advanced());
    rig.press("Advanced interface");
    assert!(!rig.ui.global::<Ui>().get_advanced());
}

#[test]
fn e04_111_the_state_of_the_console_leads_to_the_console_page() {
    let rig = Rig::new();
    rig.open_page(4);
    rig.press("Demo console");
    assert_eq!(rig.page(), 0);
}

#[test]
fn e04_112_the_demo_message_can_be_hidden() {
    let rig = Rig::new();
    assert!(rig.has("This is a demo console. Try anything: no real hardware is touched."));
    rig.press("Hide this message");
    assert!(!rig.ui.global::<Ui>().get_demo_notice());
    assert!(!rig.has("This is a demo console. Try anything: no real hardware is touched."));
}

#[test]
fn e04_113_the_banner_of_a_lost_console_leads_to_what_to_do() {
    let rig = Rig::new();
    rig.open_page(4);
    bridge::apply(&rig.ui, Update::Link { link: Link::Failed, detail: String::new() }, &rig.dir);
    settle();
    assert_eq!(rig.ui.get_status(), Status::Failed);
    rig.press("What to do");
    assert_eq!(rig.page(), 0);
}

#[test]
fn e04_114_a_tab_of_the_meter_bridge_opens_that_channel() {
    let rig = Rig::new();
    rig.open_page(4);
    rig.press("Channel 3");
    assert_eq!(rig.page(), 3);
    assert_eq!(rig.ui.global::<ChannelsPage>().get_selected(), 2);
    assert_eq!(rig.ui.global::<Selection>().get_channel(), 2);
}

#[test]
fn e04_115_the_meter_bridge_mutes_a_channel() {
    let rig = Rig::new();
    rig.open_page(4);
    rig.press("Mute channel 3");
    assert!(rig.strip(2).muted);
    rig.press("Mute channel 3");
    assert!(!rig.strip(2).muted);
}

#[test]
fn e04_116_the_meter_bridge_records() {
    let rig = Rig::new();
    rig.open_page(4);
    rig.press("Record now");
    assert!(recording(&rig));
    assert!(rig.has("Pause the recording"));
}

#[test]
fn e04_117_the_time_of_the_meter_bridge_opens_the_recordings() {
    let rig = Rig::new();
    rig.open_page(4);
    let elapsed = rig.ui.global::<RecordingsPage>().get_elapsed();
    settle();
    let time = ElementHandle::find_by_accessible_label(&*rig.ui, "Recordings")
        .find(|e| e.accessible_description().as_deref() == Some(elapsed.as_str()))
        .expect("the time of the meter bridge");
    time.invoke_accessible_default_action();
    settle();
    assert_eq!(rig.page(), 7);
}

#[test]
fn e04_118_the_button_of_a_message_does_what_it_says() {
    let rig = Rig::new();
    let done = Rc::new(Cell::new(false));
    let flag = done.clone();
    rig.ui.global::<Ui>().on_toast_activated(move || flag.set(true));
    rig.ui.global::<Ui>().invoke_notify_action(ToastKind::Info, "Level changed".into(), "Undo".into());
    settle();
    assert!(rig.ui.global::<Ui>().get_toast_open());
    rig.press("Undo");
    assert!(done.get());
    assert!(!rig.ui.global::<Ui>().get_toast_open());
}

#[test]
fn e04_119_a_message_can_be_dismissed_and_goes_by_itself() {
    let rig = Rig::new();
    rig.ui.global::<Ui>().invoke_notify(ToastKind::Success, "Show saved".into());
    settle();
    assert!(rig.ui.global::<Ui>().get_toast_open());
    rig.press("Dismiss");
    assert!(!rig.ui.global::<Ui>().get_toast_open());
    rig.ui.global::<Ui>().invoke_notify(ToastKind::Success, "Show saved".into());
    settle();
    assert!(rig.ui.global::<Ui>().get_toast_open());
    i_slint_backend_testing::mock_elapsed_time(Duration::from_secs(6));
    assert!(!rig.ui.global::<Ui>().get_toast_open());
}

#[test]
fn e04_120_f1_mutes_the_first_channel() {
    let rig = Rig::new();
    rig.key(Key::F1);
    assert!(rig.strip(0).muted);
    rig.key(Key::F1);
    assert!(!rig.strip(0).muted);
}

#[test]
fn e04_121_f7_mutes_the_first_virtual_channel() {
    let rig = Rig::new();
    rig.key(Key::F7);
    assert!(rig.strip(6).muted);
}

#[test]
fn e04_122_f12_records_and_pauses() {
    let rig = Rig::new();
    rig.key(Key::F12);
    assert!(recording(&rig));
}

#[test]
fn e04_124_the_connection_page_copies_the_diagnostics() {
    let rig = Rig::new();
    bridge::apply(&rig.ui, Update::Link { link: Link::Failed, detail: String::new() }, &rig.dir);
    let asked = Rc::new(Cell::new(false));
    let flag = asked.clone();
    rig.ui.global::<Connection>().on_diagnose(move || flag.set(true));
    settle();
    rig.press("Copy diagnostics");
    assert!(asked.get());
}

// ---- The drawn Duo (E04-150 to E04-152) --------------------------------------------------------

#[test]
fn e04_150_a_duo_is_drawn_with_four_channels_and_six_pads() {
    let rig = Rig::with(SimulatedConsole::duo(), 1280, 800);
    assert!(rig.has("Channel 4") && !rig.has("Channel 5"));
    assert!(rig.has("Pad 6") && !rig.has("Pad 7"));
    assert!(rig.has("Headphones 2"));
}

#[test]
fn e04_151_the_display_of_a_duo_has_nine_channels() {
    let rig = Rig::with(SimulatedConsole::duo(), 1280, 800);
    assert!(rig.has("Screen channel 4") && rig.has("Fader V1") && rig.has("Fader V5"));
    assert!(!rig.has("Screen channel 5"));
}

#[test]
fn e04_152_a_virtual_level_of_a_duo_is_moved_from_its_panel() {
    let rig = Rig::with(SimulatedConsole::duo(), 1280, 800);
    rig.click_at("Fader V5");
    assert!(rig.has("Details of channel V5"));
    let before = rig.strip(8).level;
    rig.find_role("Level of channel V5", AccessibleRole::Slider).invoke_accessible_increment_action();
    rig.refresh();
    assert!(rig.strip(8).level > before + 0.01);
}

#[test]
fn e04_153_a_duo_has_no_record_key_and_records_from_its_screen() {
    let rig = Rig::with(SimulatedConsole::duo(), 1280, 800);
    settle();
    assert!(
        !ElementHandle::find_by_accessible_label(&*rig.ui, "Record")
            .any(|e| e.accessible_role() == Some(AccessibleRole::Button)),
        "the body of a Duo has no record key"
    );
    assert!(!recording(&rig));
    rig.press("Screen record");
    assert!(recording(&rig));
    assert_eq!(rig.find("Screen record").accessible_description().as_deref(), Some("Recording"));
    rig.press("Screen record");
    assert_eq!(rig.find("Screen record").accessible_description().as_deref(), Some("Paused"));
}

#[test]
fn e04_154_f12_records_on_a_duo() {
    let rig = Rig::with(SimulatedConsole::duo(), 1280, 800);
    rig.key(Key::F12);
    assert!(recording(&rig));
}

#[test]
fn e04_155_the_screen_record_zone_of_a_duo_answers_the_mouse() {
    let rig = Rig::with(SimulatedConsole::duo(), 900, 600);
    let at = centre(&rig.find("Screen record"));
    rig.down(at);
    rig.up(at);
    assert!(recording(&rig));
}
