use i_slint_backend_testing::ElementHandle;
use openstentor_app::pages::virtual_channels::{self as page, TAB};
use openstentor_app::softmix::chain::EffectKind;
use openstentor_app::softmix::model::Mix;
use openstentor_app::softmix::registry::Registry;
use openstentor_app::{AppWindow, ComputerPage, Ui, VirtualChannels, VirtualEffect, VirtualInput};
use openstentor_device::SimulatedConsole;
use slint::{ComponentHandle, Model, ModelRc};

const COMPUTER: i32 = 8;

struct Harness {
    ui: AppWindow,
    registry: &'static Registry,
}

/// A window on the tab, with mixes of its own: those of the application are shared by every test.
fn start() -> Harness {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    let registry: &'static Registry = Box::leak(Box::new(Registry::new()));
    page::wire_to(&ui, registry);
    page::apply(&ui, &SimulatedConsole::realistic().tree.expect("tree"));
    ui.set_page(COMPUTER);
    ui.global::<ComputerPage>().set_tab(TAB);
    Harness { ui, registry }
}

impl Harness {
    fn page(&self) -> VirtualChannels<'_> {
        self.ui.global::<VirtualChannels>()
    }

    fn mix(&self) -> Mix {
        let id = self.registry.selected().expect("selected");
        self.registry.get(id).expect("live").mix()
    }

    fn input(&self, label: &str) -> VirtualInput {
        self.page().get_inputs().iter().find(|i| i.label == label).expect(label)
    }

    fn effect(&self, kind: EffectKind) -> VirtualEffect {
        self.page().get_effects().iter().find(|e| e.slug == kind.slug()).expect("effect")
    }

    fn shown(&self, label: &str) -> bool {
        ElementHandle::find_by_accessible_label(&*self.ui, label).next().is_some()
    }

    fn press(&self, label: &str) {
        ElementHandle::find_by_accessible_label(&*self.ui, label)
            .next()
            .expect(label)
            .invoke_accessible_default_action();
    }
}

#[test]
fn one_key_makes_my_microphones_cleaned() {
    let h = start();
    assert_eq!(h.page().get_starts().row_count(), 4);
    h.press("My microphones, cleaned");
    let mix = h.mix();
    assert_eq!(mix.name, "My microphones, cleaned");
    assert!(h.input("1").in_mix, "the first fader carries a microphone");
    assert!(!h.input("V2").in_mix, "the pads stay out");
    assert!(h.effect(EffectKind::Noise).on && h.effect(EffectKind::LowCut).on);
    assert_eq!(h.page().get_delay(), 20);
    assert!(!h.page().get_empty());
    assert!(h.page().get_sentence().ends_with("Low cut, Noise reduction"), "{}", h.page().get_sentence());
}

#[test]
fn the_pads_go_around_the_effects() {
    let h = start();
    h.press("Microphones and pads");
    assert!(h.input("V2").in_mix && h.input("V2").around);
    assert!(h.input("1").in_mix && !h.input("1").around);
    let pads = h.input("V2");
    h.page().invoke_input_sent_around(pads.index, false);
    assert!(!h.input("V2").around);
}

#[test]
fn a_channel_goes_in_and_out_with_its_key_and_has_its_own_level() {
    let h = start();
    h.page().invoke_started("empty".into());
    assert!(h.page().get_empty());
    let first = h.input("1");
    h.press(&format!("{} goes in", first.name));
    assert!(h.input("1").in_mix && !h.page().get_empty());
    h.page().invoke_input_levelled(first.index, -65);
    assert_eq!((h.input("1").level, h.input("1").level_text.as_str()), (-65, "-6.5 dB"));
    h.press(&format!("{} goes in", first.name));
    assert!(!h.input("1").in_mix);
    assert_eq!(h.input("1").level, -65, "the level is kept");
}

#[test]
fn an_effect_opens_when_it_is_switched_on_and_moves_in_the_chain() {
    let h = start();
    h.page().invoke_started("empty".into());
    assert_eq!(h.page().get_open_effect(), "");
    h.page().invoke_effect_switched("compressor".into(), true);
    assert!(h.effect(EffectKind::Compressor).on);
    assert_eq!(h.page().get_open_effect(), "compressor");
    assert_eq!(h.page().get_settings().row_count(), 3, "Simple mode has the plain settings");
    h.ui.global::<Ui>().set_advanced(true);
    h.page().invoke_effect_opened("compressor".into());
    assert_eq!(h.page().get_settings().row_count(), EffectKind::Compressor.params().len());
    h.page().invoke_effect_set("compressor".into(), "ratio".into(), 6.0);
    assert_eq!(h.mix().chain.effect(EffectKind::Compressor).get("ratio"), Some(6.0));
    h.page().invoke_effect_moved("compressor".into(), 0);
    assert_eq!(h.page().get_effects().row_data(0).expect("first").slug, "compressor");
}

#[test]
fn the_rows_stay_the_same_while_they_change_so_that_no_press_is_lost() {
    let h = start();
    h.page().invoke_started("microphones".into());
    let same = |a: &ModelRc<VirtualInput>| *a == h.page().get_inputs();
    let (inputs, effects) = (h.page().get_inputs(), h.page().get_effects());
    h.page().invoke_input_levelled(h.input("1").index, -120);
    h.page().invoke_effect_switched("gate".into(), true);
    page::render(&h.ui);
    assert!(same(&inputs) && effects == h.page().get_effects());
}

#[test]
fn a_microphone_of_the_channels_page_is_cleaned_with_one_more_key() {
    let h = start();
    h.ui.global::<ComputerPage>().set_tab(0);
    h.ui.set_page(1);
    h.page().invoke_clean(0);
    assert_eq!((h.ui.get_page(), h.ui.global::<ComputerPage>().get_tab()), (COMPUTER, TAB));
    let name = h.page().get_only_name();
    assert!(!name.is_empty() && h.page().get_starting());
    assert!(h.registry.list().is_empty(), "nothing is made until the key is pressed");
    h.press(&format!("{name}, cleaned"));
    let taken: Vec<String> =
        h.page().get_inputs().iter().filter(|i| i.in_mix).map(|i| i.label.to_string()).collect();
    assert_eq!(taken, ["1"]);
    h.page().invoke_started("everything".into());
    h.page().invoke_clean(0);
    assert!(!h.page().get_starting(), "the one that cleans it already is shown");
    assert_eq!(h.page().get_name(), format!("{name}, cleaned"));
    assert_eq!(h.registry.list().len(), 2);
}

#[test]
fn leaving_the_ready_made_ones_forgets_the_microphone() {
    let h = start();
    h.page().invoke_started("empty".into());
    h.page().invoke_clean(0);
    assert_eq!(h.page().get_starts().row_count(), 5);
    h.page().invoke_leave_starts();
    assert!(!h.page().get_starting() && h.page().get_only_name().is_empty());
    assert_eq!(h.page().get_starts().row_count(), 4);
}

#[test]
fn a_name_is_changed_and_an_empty_one_is_refused_in_words() {
    let h = start();
    h.page().invoke_started("empty".into());
    h.page().invoke_renamed("Voices".into());
    assert_eq!(h.page().get_name(), "Voices");
    h.page().invoke_renamed("  ".into());
    assert!(!h.page().get_error().is_empty());
    assert_eq!(h.mix().name, "Voices");
}

#[test]
fn a_virtual_channel_is_deleted_after_a_question() {
    let h = start();
    h.page().invoke_started("empty".into());
    h.press("Delete My channel");
    assert!(h.page().get_confirm_delete());
    assert_eq!(h.registry.list().len(), 1);
    h.page().set_confirm_delete(false);
    h.page().invoke_deleted();
    assert!(h.registry.list().is_empty());
    assert!(h.shown("My microphones, cleaned"), "the ready-made ones are back");
}

#[test]
fn the_tab_stands_between_playback_and_microphones() {
    let h = start();
    for name in ["Playback", "Virtual channels", "Microphones", "Checks"] {
        assert!(h.shown(name), "{name}");
    }
    h.press("Microphones");
    assert_eq!(h.ui.global::<ComputerPage>().get_tab(), 1);
    h.press("Virtual channels");
    assert_eq!(h.ui.global::<ComputerPage>().get_tab(), TAB);
}

#[test]
fn the_tab_is_there_where_the_system_keeps_the_outputs_for_itself() {
    use openstentor_computer::system::Routing;
    static ROUTING: Routing = Routing {
        by_openstentor: false,
        title: "The system chooses",
        explanation: "No program can.",
        steps: &["Open the settings."],
        settings: None,
    };
    let h = start();
    openstentor_app::pages::computer::show_elsewhere(&h.ui, &ROUTING);
    assert!(h.shown("My microphones, cleaned"));
    assert!(!h.shown("New combined source"), "that one needs PipeWire");
    assert!(!h.shown("Microphones"), "the other tabs have nothing to say there");
}

#[test]
fn without_a_virtual_cable_the_page_says_what_works_and_shows_no_switch() {
    let h = start();
    h.page().invoke_started("microphones".into());
    h.page().set_offer_way(0);
    assert!(h.shown("Microphone for other programs"));
    h.page().set_offer_way(1);
    h.page().set_has_cable(false);
    assert!(!h.shown("Microphone for other programs"), "no dead switch");
    h.page().set_has_cable(true);
    assert!(h.shown("Microphone for other programs"));
}
