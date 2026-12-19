use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::pages::{Editor, settings};
use openstentor_app::{AppWindow, BroadcastPage, SettingsPage, Ui};
use slint::{ComponentHandle, Model};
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
    page.set_tab(4);
    assert!(!shown(&ui, "Go on air"));
}

#[test]
fn the_tabs_are_named_for_the_screen_reader() {
    let ui = window();
    ui.set_page(BROADCAST);
    for name in ["Radio", "Local network", "Mixes", "OBS", "Guests", "Compositions"] {
        assert!(shown(&ui, name), "{name}");
    }
}

#[test]
fn the_moved_sections_of_settings_lead_to_the_broadcast_page() {
    let ui = window();
    ui.set_page(6);
    ui.global::<SettingsPage>().set_section(15);
    let button = ElementHandle::find_by_accessible_label(&*ui, "Open Broadcast").next().expect("the pointer");
    button.invoke_accessible_default_action();
    assert_eq!(ui.get_page(), BROADCAST);
    assert_eq!(ui.global::<BroadcastPage>().get_tab(), 3);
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
    let name = page.get_desk_strips().row_data(0).expect("strip").name;
    let label = format!("{name} in the mix");
    let key = || ElementHandle::find_by_accessible_label(&*ui, &label).next().expect("the key of the strip");
    assert_eq!(key().accessible_checked(), Some(true));
    key().invoke_accessible_default_action();
    assert!(!openstentor_app::softmix::shared().get(id).expect("live").mix().strips[0].in_mix);
    assert!(!page.get_desk_strips().row_data(0).expect("strip").in_mix);
    assert_eq!(key().accessible_checked(), Some(false));
    key().invoke_accessible_default_action();
    assert!(page.get_desk_strips().row_data(0).expect("strip").in_mix);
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
