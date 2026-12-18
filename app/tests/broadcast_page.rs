use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::pages::{Editor, settings};
use openstentor_app::{AppWindow, BroadcastPage, SettingsPage};
use slint::ComponentHandle;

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
    for name in ["Radio", "Local network", "Mixes", "OBS", "Guests"] {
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
