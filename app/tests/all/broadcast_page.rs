use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::pages::{Editor, settings};
use openstentor_app::{
    AppWindow, BroadcastPage, CompositionRow, CompositionsPage, ComputerPage, ObsFader, ObsPage, ObsVideoRow,
    OnAirItem, PrefsPage, SettingsPage, StreamRow, StreamingPage, Ui,
};
use slint::{ComponentHandle, Model, VecModel};
use std::sync::{Mutex, MutexGuard};

static MIXES: Mutex<()> = Mutex::new(());

/// The mixes are shared by the whole process: one test of the desk at a time, from an empty list.
fn alone() -> MutexGuard<'static, ()> {
    let guard = MIXES.lock().unwrap_or_else(|e| e.into_inner());
    let registry = openstentor_app::softmix::shared();
    for (id, _) in registry.list() {
        registry.remove(id).expect("removed");
    }
    guard
}

const BROADCAST: i32 = 9;
const OBS: i32 = 10;

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    let editor: Editor = Rc::new(|_| {});
    settings::wire(&ui, editor);
    ui
}

fn shown(ui: &AppWindow, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(&**ui, label).next().is_some()
}

#[test]
fn the_radio_tab_holds_the_stream_and_the_others_do_not() {
    let ui = window();
    ui.set_page(BROADCAST);
    let page = ui.global::<BroadcastPage>();
    assert_eq!(page.get_tab(), 0);
    assert!(shown(&ui, "Go on air"));
    page.set_tab(3);
    assert!(!shown(&ui, "Go on air"));
    ui.set_page(OBS);
    assert!(!shown(&ui, "Go on air"));
}

#[test]
fn the_tabs_are_named_for_the_screen_reader() {
    let ui = window();
    ui.set_page(BROADCAST);
    for name in ["Radio", "Local network", "Guests"] {
        assert!(shown(&ui, name), "{name}");
    }
    assert!(!shown(&ui, "Compositions"), "the page is about the sound");
    ui.set_page(OBS);
    for name in ["Scenes and pads", "Compositions"] {
        assert!(shown(&ui, name), "{name}");
    }
}

#[test]
fn the_control_of_obs_has_its_own_page_in_the_menu() {
    let ui = window();
    named(&ui, "OBS", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(ui.get_page(), OBS);
    assert!(shown(&ui, "Control OBS") && shown(&ui, "OBS is not connected"));
    ui.global::<ObsPage>().set_tab(1);
    assert!(!shown(&ui, "Control OBS"));
    ui.set_page(BROADCAST);
    for tab in 0..4 {
        ui.global::<BroadcastPage>().set_tab(tab);
        assert!(!shown(&ui, "Control OBS"), "{tab}");
    }
}

#[test]
fn the_whole_menu_fits_in_the_smallest_window() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(900.0, 600.0));
    ui.global::<Ui>().set_compact(true);
    ui.global::<Ui>().set_low(true);
    for name in ["OBS", "Settings", "About", "Advanced interface", "No console"] {
        let bottom = ElementHandle::find_by_accessible_label(&*ui, name)
            .filter(|e| e.absolute_position().x < 72.0)
            .map(|e| e.absolute_position().y + e.size().height)
            .fold(0.0, f32::max);
        assert!(bottom > 0.0 && bottom <= 600.0, "{name} ends at {bottom}");
    }
}

#[test]
fn the_moved_section_of_obs_leads_to_its_page() {
    let ui = window();
    ui.set_page(6);
    ui.global::<SettingsPage>().set_section(15);
    let button =
        ElementHandle::find_by_accessible_label(&*ui, "Open the OBS page").next().expect("the pointer");
    button.invoke_accessible_default_action();
    assert_eq!(ui.get_page(), OBS);
    assert_eq!(ui.global::<ObsPage>().get_tab(), 0);
}

#[test]
fn a_search_hit_on_the_radio_opens_the_broadcast_page() {
    let ui = window();
    ui.set_page(6);
    let page = ui.global::<SettingsPage>();
    page.invoke_query_changed("icecast".into());
    page.set_query("icecast".into());
    let hit = ElementHandle::find_by_accessible_label(&*ui, "On air")
        .find(|e| e.accessible_role() == Some(AccessibleRole::ListItem))
        .expect("the first result");
    hit.invoke_accessible_default_action();
    assert_eq!(ui.get_page(), BROADCAST);
    assert_eq!(ui.global::<BroadcastPage>().get_tab(), 0);
}

fn desk_window() -> AppWindow {
    let ui = window();
    let dir = tempfile::tempdir().expect("temp dir");
    let settings = openstentor_app::pages::app_settings::open(
        dir.path().join("settings.json"),
        Rc::new(std::cell::RefCell::new(None)),
    );
    openstentor_app::pages::app_settings::wire(&ui, &settings);
    std::mem::forget((dir, settings));
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(BROADCAST);
    ui.global::<BroadcastPage>().set_tab(2);
    ui
}

fn fresh_mix(ui: &AppWindow, name: &str) -> u16 {
    let page = ui.global::<BroadcastPage>();
    page.invoke_desk_pressed("mix.new".into());
    let registry = openstentor_app::softmix::shared();
    let id = registry.selected().expect("a mix is selected");
    page.invoke_desk_texted("mix.name".into(), name.into());
    id
}

#[test]
fn the_desk_has_a_strip_for_each_channel_of_the_mix_shown() {
    let _alone = alone();
    let ui = desk_window();
    let id = fresh_mix(&ui, "Desk strips");
    let page = ui.global::<BroadcastPage>();
    let mix = openstentor_app::softmix::shared().get(id).expect("live").mix();
    assert_eq!(page.get_desk_strips().row_count(), mix.strips.len());
    assert!(mix.strips.len() > 1);
    assert_eq!(page.get_desk_name(), "Desk strips");
    assert!(shown(&ui, "Mixing desk"));
    assert!(shown(&ui, "Master level of the mix"));
}

#[test]
fn moving_a_fader_of_the_desk_edits_the_mix() {
    let _alone = alone();
    let ui = desk_window();
    let id = fresh_mix(&ui, "Desk fader");
    let page = ui.global::<BroadcastPage>();
    page.invoke_desk_numbered("mix.s1.level".into(), -65);
    let registry = openstentor_app::softmix::shared();
    assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, -6.5);
    assert_eq!(page.get_desk_strips().row_data(1).expect("strip").level, -65);
    page.invoke_desk_numbered("mix.master".into(), -30);
    assert_eq!(registry.get(id).expect("live").mix().master_db, -3.0);
}

#[test]
fn the_mute_and_the_in_the_mix_keys_of_a_strip_edit_the_mix() {
    let _alone = alone();
    let ui = desk_window();
    let id = fresh_mix(&ui, "Desk keys");
    let page = ui.global::<BroadcastPage>();
    page.invoke_desk_switched("mix.s1.mute".into(), true);
    page.invoke_desk_switched("mix.s2.in".into(), false);
    let mix = openstentor_app::softmix::shared().get(id).expect("live").mix();
    assert!(mix.strips[1].mute);
    assert!(!mix.strips[2].in_mix);
    assert!(page.get_desk_strips().row_data(1).expect("strip").mute);
    assert!(!page.get_desk_strips().row_data(2).expect("strip").in_mix);
}

#[test]
fn the_key_of_a_strip_takes_its_channel_out_of_the_mix_and_back() {
    let _alone = alone();
    let ui = desk_window();
    let id = fresh_mix(&ui, "Desk channel key");
    let page = ui.global::<BroadcastPage>();
    let main = page.get_desk_strips().row_data(0).expect("strip");
    assert!(!main.in_mix, "a new mix is made of the channels, without the main mix");
    let name = page.get_desk_strips().row_data(1).expect("strip").name;
    let label = format!("{name} in the mix");
    let key = || ElementHandle::find_by_accessible_label(&*ui, &label).next().expect("the key of the strip");
    assert_eq!(key().accessible_checked(), Some(true));
    key().invoke_accessible_default_action();
    assert!(!openstentor_app::softmix::shared().get(id).expect("live").mix().strips[1].in_mix);
    assert!(!page.get_desk_strips().row_data(1).expect("strip").in_mix);
    assert_eq!(key().accessible_checked(), Some(false));
    key().invoke_accessible_default_action();
    assert!(page.get_desk_strips().row_data(1).expect("strip").in_mix);
}

#[test]
fn the_effects_and_the_whole_mix_are_named_in_advanced_mode_only() {
    let _alone = alone();
    let ui = desk_window();
    fresh_mix(&ui, "Desk advanced");
    let name = ui.global::<BroadcastPage>().get_desk_strips().row_data(0).expect("strip").name;
    let pan = format!("Pan of {name}");
    for label in ["Gain before the effects", "Limiter", "Delay (ms)", pan.as_str()] {
        assert!(!shown(&ui, label), "{label} in simple mode");
    }
    ui.global::<Ui>().invoke_set_advanced(true);
    for label in [
        "Gain before the effects",
        "Low",
        "Middle",
        "High",
        "High-pass filter",
        "Compressor",
        "Limiter",
        "Delay (ms)",
        "Compare with",
    ] {
        assert!(shown(&ui, label), "{label} in advanced mode");
    }
    assert!(shown(&ui, &pan));
}

#[test]
fn the_chooser_adds_duplicates_selects_and_deletes_mixes() {
    let _alone = alone();
    let ui = desk_window();
    let first = fresh_mix(&ui, "Chooser one");
    let page = ui.global::<BroadcastPage>();
    page.invoke_desk_numbered("mix.s1.level".into(), -100);
    page.invoke_desk_pressed("mix.dup".into());
    let registry = openstentor_app::softmix::shared();
    let copy = registry.selected().expect("selected");
    assert_ne!(copy, first);
    assert_eq!(registry.get(copy).expect("live").mix().name, "Chooser one copy");
    assert_eq!(registry.get(copy).expect("live").mix().strips[1].level_db, -10.0);
    let position = registry.list().iter().position(|(id, _)| *id == first).expect("listed");
    page.invoke_desk_chosen("mix.select".into(), position as i32);
    assert_eq!(registry.selected(), Some(first));
    assert_eq!(page.get_desk_current(), position as i32);
    page.invoke_desk_pressed("mix.delete".into());
    assert!(registry.get(first).is_none());
    registry.remove(copy).expect("removed");
}

#[test]
fn the_page_says_what_is_on_air() {
    let _alone = alone();
    let ui = desk_window();
    fresh_mix(&ui, "Desk on air");
    let page = ui.global::<BroadcastPage>();
    assert_eq!(page.get_on_air(), "Nothing is on air");
}

/// The page on the Local network tab, with its rows.
fn network_window() -> AppWindow {
    let ui = desk_window();
    ui.global::<BroadcastPage>().set_tab(1);
    ui
}

fn named(ui: &AppWindow, label: &str, role: AccessibleRole) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| e.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("{label}"))
}

#[test]
fn the_network_tab_has_a_switch_and_a_settings_key_for_each_output() {
    let _alone = alone();
    let ui = network_window();
    for name in [
        "Listen in a browser or VLC",
        "For VLC and OBS",
        "For video software",
        "Talk to someone in another room",
        "Hear someone in another room",
        "Low latency for VLC and Linux",
    ] {
        named(&ui, name, AccessibleRole::Switch);
        assert!(shown(&ui, &format!("Settings, {name}")), "{name}");
    }
    assert!(!shown(&ui, "Quality"), "the settings are closed at first");
}

#[test]
fn the_settings_of_an_output_open_in_place_one_at_a_time() {
    let _alone = alone();
    let ui = network_window();
    let page = ui.global::<BroadcastPage>();
    named(&ui, "Settings, Listen in a browser or VLC", AccessibleRole::Button)
        .invoke_accessible_default_action();
    assert_eq!(page.get_lan_open(), "http.on");
    assert!(shown(&ui, "Quality") && !shown(&ui, "Port"));
    ui.global::<Ui>().invoke_set_advanced(true);
    assert!(shown(&ui, "Port"));
    named(&ui, "Settings, For video software", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(page.get_lan_open(), "ndi.on");
    assert!(!shown(&ui, "Quality") && shown(&ui, "Name of the NDI source"));
    named(&ui, "Settings, For video software", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(page.get_lan_open(), "");
}

#[test]
fn what_is_on_air_has_a_key_that_stops_it() {
    let ui = window();
    ui.set_page(BROADCAST);
    let page = ui.global::<BroadcastPage>();
    assert!(shown(&ui, "Nothing is on air") && !shown(&ui, "Stop Radio"));
    let item = |key: &str, label: &str| OnAirItem {
        key: key.into(),
        label: label.into(),
        detail: "Main mix".into(),
        tone: 2,
    };
    page.set_on_air_items(
        Rc::new(VecModel::from(vec![item("radio", "Radio"), item("ndi.on", "NDI")])).into(),
    );
    page.set_on_air_now(true);
    let stopped = Rc::new(RefCell::new(Vec::new()));
    let seen = stopped.clone();
    ui.global::<StreamingPage>().on_stop(move || seen.borrow_mut().push("radio".to_string()));
    let seen = stopped.clone();
    ui.global::<PrefsPage>().on_lan_switched(move |key, on| seen.borrow_mut().push(format!("{key} {on}")));
    for name in ["Stop Radio", "Stop NDI"] {
        named(&ui, name, AccessibleRole::Button).invoke_accessible_default_action();
    }
    assert_eq!(*stopped.borrow(), ["radio", "ndi.on false"]);
}

#[test]
fn what_is_on_air_is_spaced_out_in_a_small_window() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(900.0, 700.0));
    ui.global::<Ui>().set_compact(true);
    ui.set_page(BROADCAST);
    let page = ui.global::<BroadcastPage>();
    let item = |label: &str| OnAirItem {
        key: label.into(),
        label: label.into(),
        detail: "Main mix".into(),
        tone: 2,
    };
    let items = ["Browser and VLC", "VLC and OBS", "Video programs", "Intercom"].map(item);
    page.set_on_air_items(Rc::new(VecModel::from(items.to_vec())).into());
    page.set_on_air_now(true);
    // The title measures the same items on one line, out of sight, above the ones that are shown.
    let lowest = |label: &str| {
        ElementHandle::find_by_accessible_label(&*ui, label)
            .max_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y))
            .unwrap_or_else(|| panic!("no element labelled {label}"))
    };
    let (stop, next) = (lowest("Stop Browser and VLC"), lowest("VLC and OBS"));
    let gap = next.absolute_position().x - stop.absolute_position().x - stop.size().width;
    assert!(gap >= 30.0, "the key of one touches the lamp of the next: {gap}");
    assert!(lowest("Video programs").absolute_position().y > next.absolute_position().y, "two on a line");
}

#[test]
fn the_menu_says_that_something_is_on_air_from_every_page() {
    let ui = window();
    ui.set_page(0);
    let told = || {
        ElementHandle::find_by_accessible_label(&*ui, "Broadcast")
            .find_map(|e| e.accessible_description().filter(|d| !d.is_empty()))
    };
    assert_eq!(told(), None);
    ui.global::<BroadcastPage>().set_on_air_now(true);
    assert_eq!(told().as_deref(), Some("On air"));
}

#[test]
fn an_output_that_does_not_run_is_told_at_the_top_and_its_settings_are_one_key_away() {
    let ui = window();
    ui.set_page(BROADCAST);
    let page = ui.global::<BroadcastPage>();
    assert!(!shown(&ui, "Open the settings of this output"));
    page.set_alert("VLC and OBS: not running. The port 8554 is already used or not allowed".into());
    page.set_alert_key("rtsp.on".into());
    assert!(shown(&ui, "Warning: VLC and OBS: not running. The port 8554 is already used or not allowed"));
    named(&ui, "Open the settings of this output", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(page.get_tab(), 1);
    assert_eq!(page.get_lan_open(), "rtsp.on");
    page.set_alert("".into());
    assert!(!shown(&ui, "Open the settings of this output"));
}

#[test]
fn the_radio_tab_lists_the_servers_and_opens_the_editor_on_demand() {
    let ui = window();
    ui.set_page(BROADCAST);
    let page = ui.global::<StreamingPage>();
    assert!(shown(&ui, "Where do you stream?"), "without a server the editor is open");
    let server =
        |name: &str| StreamRow { label: name.into(), words: "Off air".into(), ..StreamRow::default() };
    page.set_rows(Rc::new(VecModel::from(vec![server("First"), server("Second")])).into());
    assert!(!shown(&ui, "Where do you stream?"));
    let only = Rc::new(RefCell::new(Vec::new()));
    let seen = only.clone();
    page.on_go_one(move |i| seen.borrow_mut().push(i));
    named(&ui, "Go on air to Second only", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(*only.borrow(), [1]);
    named(&ui, "Edit First", AccessibleRole::Button).invoke_accessible_default_action();
    assert!(shown(&ui, "Where do you stream?"));
    page.set_editor_open(false);
    assert!(!shown(&ui, "Where do you stream?"));
}

#[test]
fn azuracast_asks_only_for_what_the_station_does_not_know() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(BROADCAST);
    ui.global::<Ui>().invoke_set_advanced(true);
    let page = ui.global::<StreamingPage>();
    page.set_editor_open(true);
    page.set_where(1);
    assert!(shown(&ui, "Radio name") && shown(&ui, "Website"));
    page.set_where(0);
    page.set_station(-1);
    assert!(shown(&ui, "AzuraCast address") && !shown(&ui, "DJ account"), "the station comes first");
    page.set_station(0);
    assert!(shown(&ui, "DJ account") && shown(&ui, "DJ password") && shown(&ui, "Bit rate"));
    for known in ["Radio name", "Description", "Genre", "Website", "Paste the address you were given"] {
        assert!(!shown(&ui, known), "{known}");
    }
}

#[test]
fn the_title_can_be_typed_while_on_air() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(BROADCAST);
    let page = ui.global::<StreamingPage>();
    let sent = Rc::new(RefCell::new(Vec::new()));
    let seen = sent.clone();
    page.on_title_typed(move |text| seen.borrow_mut().push(text.to_string()));
    assert!(!shown(&ui, "Title to show"));
    page.set_title_index(1);
    assert!(shown(&ui, "Title to show"));
    page.set_typed_title("Jean-Jacques Goldman - Envole-moi".into());
    named(&ui, "Show it", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(*sent.borrow(), ["Jean-Jacques Goldman - Envole-moi"]);
    page.set_title_now("Jean-Jacques Goldman - Envole-moi".into());
    assert!(shown(&ui, "Listeners see: Jean-Jacques Goldman - Envole-moi"));
}

#[test]
fn a_long_key_stays_inside_its_field() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(BROADCAST);
    let page = ui.global::<StreamingPage>();
    page.set_where(0);
    page.set_editor_open(true);
    page.set_azura_key("0123456789abcdef".repeat(12).as_str().into());
    let field = named(&ui, "AzuraCast API key", AccessibleRole::TextInput);
    let (at, size) = (field.absolute_position(), field.size());
    assert!(size.width <= 260.0, "{}", size.width);
    let inside: Vec<f32> = ElementHandle::find_by_element_id(&*ui, "TextField::view")
        .filter(|view| {
            let y = view.absolute_position().y;
            y >= at.y && y < at.y + size.height
        })
        .map(|view| view.absolute_position().x + view.size().width)
        .collect();
    assert!(!inside.is_empty());
    assert!(inside.iter().all(|right| *right <= at.x + size.width), "{inside:?}");
}

#[test]
fn a_composition_runs_from_its_line_and_its_editor_opens_on_demand() {
    let ui = window();
    ui.set_page(OBS);
    ui.global::<ObsPage>().set_tab(1);
    let page = ui.global::<CompositionsPage>();
    let line = CompositionRow { name: "Opening".into(), ..CompositionRow::default() };
    page.set_rows(Rc::new(VecModel::from(vec![line])).into());
    page.set_current(0);
    assert!(!shown(&ui, "Add a step"));
    let ran = Rc::new(RefCell::new(Vec::new()));
    let seen = ran.clone();
    page.on_run_at(move |i| seen.borrow_mut().push(i));
    named(&ui, "Run Opening", AccessibleRole::Button).invoke_accessible_default_action();
    assert_eq!(*ran.borrow(), [0]);
    assert!(!shown(&ui, "Add a step"), "running does not open the editor");
    named(&ui, "Edit Opening", AccessibleRole::Button).invoke_accessible_default_action();
    assert!(shown(&ui, "Add a step"));
}

#[test]
fn the_two_ways_to_invite_a_guest_are_two_choices() {
    let ui = window();
    ui.set_page(BROADCAST);
    ui.global::<BroadcastPage>().set_tab(3);
    assert!(shown(&ui, "Invite a guest"));
    named(&ui, "Call them with your own application", AccessibleRole::RadioButton)
        .invoke_accessible_default_action();
    assert_eq!(ui.global::<ComputerPage>().get_guest_mode(), 1);
    assert!(!shown(&ui, "Invite a guest"));
}

#[test]
fn each_function_of_obs_has_its_own_switch_and_shows_its_settings_only_when_on() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(OBS);
    let page = ui.global::<ObsPage>();
    let functions =
        ["Video pads drive OBS", "Scenes on ordinary pads", "Volumes of OBS on the virtual faders"];
    let fader = ObsFader { label: "Virtual fader 1".into(), choice: 0 };
    page.set_faders(Rc::new(VecModel::from(vec![fader])).into());
    assert!(functions.iter().all(|name| !shown(&ui, name)), "nothing to set while OBS is not controlled");
    page.set_control(true);
    assert!(functions.iter().all(|name| shown(&ui, name)));
    let of_video = ["Take the scenes of OBS in their order", "Light the video pads as the scene on air"];
    let of_pads = ["Fill in the order of OBS", "Take pad", "Light the pads as the scene on air"];
    for name in of_video.iter().chain(&of_pads).chain(&["Virtual fader 1"]) {
        assert!(!shown(&ui, name), "{name} while its function is off");
    }

    let asked = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c) = (asked.clone(), asked.clone(), asked.clone());
    page.on_video_toggled(move |on| a.borrow_mut().push(("video", on)));
    page.on_pads_toggled(move |on| b.borrow_mut().push(("pads", on)));
    page.on_faders_toggled(move |on| c.borrow_mut().push(("faders", on)));
    for name in functions {
        named(&ui, name, AccessibleRole::Switch).invoke_accessible_default_action();
    }
    assert_eq!(*asked.borrow(), [("video", true), ("pads", true), ("faders", true)]);

    let key = |label: &str, place: &str| ObsVideoRow {
        label: label.into(),
        kind: 1,
        choice: 0,
        text: "".into(),
        place: place.into(),
    };
    let keys = vec![key("Camera 1", "Bank 8, pad 1"), key("Camera 5", "")];
    page.set_video_rows(Rc::new(VecModel::from(keys)).into());
    page.set_video(true);
    assert!(of_video.iter().all(|name| shown(&ui, name)));
    assert!(of_pads.iter().all(|name| !shown(&ui, name)), "the video pads need no bank and no table");
    assert!(shown(&ui, "Camera 1") && !shown(&ui, "Camera 5"), "only the keys the console has");
    ui.global::<Ui>().invoke_set_advanced(true);
    assert!(shown(&ui, "Camera 5"), "every key in advanced mode");

    page.set_video(false);
    page.set_pads(true);
    assert!(of_pads.iter().all(|name| shown(&ui, name)));
    assert!(of_video.iter().all(|name| !shown(&ui, name)));
    page.set_faders_on(true);
    assert!(shown(&ui, "Virtual fader 1"));
}

#[test]
fn the_dock_for_obs_is_offered_with_its_address_and_a_new_one_on_demand() {
    let ui = window();
    ui.set_page(OBS);
    let prefs = ui.global::<PrefsPage>();
    assert!(shown(&ui, "Dock in OBS"));
    assert!(!prefs.get_dock_enabled() && !prefs.get_dock_running());
    for label in ["Address of the dock", "Copy, Address of the dock", "New address, Address of the dock"] {
        assert!(!shown(&ui, label), "{label} while the dock is off");
    }
    assert!(!shown(&ui, "Port, Dock in OBS"), "the port is for advanced mode");

    prefs.set_dock_enabled(true);
    prefs.set_dock_running(true);
    prefs.set_dock_address("http://127.0.0.1:9176/dock?key=\u{2026}".into());
    for label in ["Address of the dock", "Copy, Address of the dock", "New address, Address of the dock"] {
        assert!(shown(&ui, label), "{label} while the dock runs");
    }
    assert!(prefs.get_dock_copy().is_empty(), "the whole address is only there while it is copied");
    assert!(!prefs.get_dock_address().contains("key=0"));
    let (menu, window) = (
        "1. In OBS, open the menu Docks, then Custom Browser Docks.",
        "Under Wayland, the display system of this session, OBS has no browser docks. Paste the address in a browser window and keep it beside OBS.",
    );
    assert!(shown(&ui, menu) && !shown(&ui, window));
    prefs.set_dock_in_browser(true);
    assert!(shown(&ui, window) && !shown(&ui, menu), "no menu to look for when OBS does not have it");
    let covered: Vec<_> = [(1280.0, 800.0), (900.0, 900.0)]
        .into_iter()
        .filter(|size| {
            ui.window().set_size(slint::LogicalSize::new(size.0, size.1));
            let key = named(&ui, "Copy, Address of the dock", AccessibleRole::Button);
            let note = ElementHandle::find_by_accessible_label(&*ui, window).next().expect("the note");
            key.absolute_position().y + key.size().height > note.absolute_position().y
        })
        .collect();
    assert!(covered.is_empty(), "the keys stand on the note in windows of {covered:?}");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    prefs.set_dock_in_browser(false);

    ui.global::<Ui>().invoke_set_advanced(true);
    assert!(shown(&ui, "Port, Dock in OBS"));
    named(&ui, "Port, Dock in OBS", AccessibleRole::Button).invoke_accessible_default_action();
    assert!(shown(&ui, "Dock port"));

    prefs.set_dock_running(false);
    prefs.set_dock_error("The port 9176 is already in use. Choose another port.".into());
    assert!(!shown(&ui, "Copy, Address of the dock"), "no address while nothing is served");
}
