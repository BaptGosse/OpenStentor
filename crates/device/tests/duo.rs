//! What a RØDECaster Duo changes in the engine, against the simulated Duo and the simulated
//! Pro II. Nothing here was checked on a real Duo: the figures come from `docs/protocol/values.md`.

use openstentor_device::controls::{self, Button};
use openstentor_device::discovery::{self, Support, UsbMode};
use openstentor_device::layout::{Layout, Model};
use openstentor_device::mixes;
use openstentor_device::pads::ops::{self, OpError, PadOperation};
use openstentor_device::pads::{self, BANKS, Grid, NewPad, PadType};
use openstentor_device::quirks::Plan;
use openstentor_device::restore;
use openstentor_device::safety;
use openstentor_device::transfer;
use openstentor_device::{ExportOptions, Show, SimulatedConsole};
use openstentor_protocol::Node;

fn duo() -> Node {
    SimulatedConsole::duo().tree.expect("tree")
}

fn pro_ii() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn show_of(tree: &Node) -> Show {
    Show::from_tree(tree, "Test", Some("1.7.7"), ExportOptions::default())
}

#[test]
fn the_grid_follows_the_model_of_the_tree() {
    assert_eq!(Grid::of(&duo()), Grid::DUO);
    assert_eq!(Grid::of(&pro_ii()), Grid::PRO_II);
    assert_eq!(Grid::of(&Node::new("Rodecaster")), Grid::PRO_II, "an empty tree has no model");
    assert_eq!(Grid::of(&duo()).per_bank(), Layout::of(&duo()).pads_per_bank);
    assert_eq!(Grid::of(&duo()).count(), Layout::of(&duo()).pads());
}

#[test]
fn a_duo_has_six_slots_in_each_of_its_eight_banks() {
    let banks = pads::banks(&duo());
    assert_eq!(banks.len(), BANKS);
    assert!(banks.iter().all(|b| b.slots.len() == 6));
    assert!(pads::banks(&pro_ii()).iter().all(|b| b.slots.len() == 8));
    assert_eq!(banks[0].slots.iter().flatten().count(), 6);
    assert_eq!(banks[1].slots[0].as_ref().map(|p| p.index), Some(6));
}

#[test]
fn the_factory_video_pads_are_the_last_bank_on_both_models() {
    let duo = duo();
    let on_duo: Vec<i32> = (42..48).filter(|i| pads::find_pad(&duo, *i).is_some()).collect();
    assert_eq!(on_duo, (42..48).collect::<Vec<i32>>());
    assert!(pads::find_pad(&duo, 56).is_none(), "the Pro II's video pads are not on a Duo");
    assert_eq!(pads::banks(&duo)[7].slots.iter().flatten().count(), 6);
    let pro = pro_ii();
    assert!((56..64).all(|i| pads::find_pad(&pro, i).is_some()));
    assert_eq!(pads::banks(&pro)[7].slots.iter().flatten().count(), 8);
}

#[test]
fn a_pad_can_be_created_up_to_the_last_slot_of_the_console_and_no_further() {
    let (duo, pro) = (duo(), pro_ii());
    assert!(pads::create_pad_writes(&duo, &NewPad::with_defaults(41, PadType::Sound)).is_some());
    assert!(pads::create_pad_writes(&duo, &NewPad::with_defaults(48, PadType::Sound)).is_none());
    assert!(pads::create_pad_writes(&pro, &NewPad::with_defaults(48, PadType::Sound)).is_some());
    assert!(pads::create_pad_writes(&pro, &NewPad::with_defaults(64, PadType::Sound)).is_none());
}

#[test]
fn pad_operations_stay_inside_the_console() {
    let (duo, pro) = (duo(), pro_ii());
    let copy = |to| PadOperation::Copy { from: 0, to };
    assert_eq!(ops::plan(&duo, &copy(48)).err(), Some(OpError::OutOfRange(48)));
    assert!(ops::plan(&duo, &copy(47)).is_ok());
    assert!(ops::plan(&pro, &copy(48)).is_ok());
    assert_eq!(ops::plan(&pro, &copy(64)).err(), Some(OpError::OutOfRange(64)));
}

#[test]
fn the_next_free_pad_wraps_around_the_pads_of_a_duo() {
    let duo = duo();
    let plan = ops::plan(&duo, &PadOperation::Duplicate { from: 0, to: None }).expect("plan");
    let target = plan.slots().into_iter().next().expect("a target");
    assert!((0..48).contains(&target), "{target}");
    assert_eq!(ops::first_free_in_bank(&duo, 5), Some(30));
    assert_eq!(ops::first_free_in_bank(&pro_ii(), 5), Some(40));
    assert_eq!(ops::first_free_in_bank(&duo, 8), None);
}

#[test]
fn pressing_a_pad_selects_its_bank_on_the_panel_of_the_console() {
    let (duo, pro) = (duo(), pro_ii());
    assert!(!controls::press_writes(&duo, Button::Pad(47)).is_empty());
    assert!(controls::press_writes(&duo, Button::Pad(48)).is_empty());
    assert!(!controls::press_writes(&pro, Button::Pad(48)).is_empty());
    let other_bank = controls::press_writes(&duo, Button::Pad(6 + 1));
    assert_eq!(other_bank.len(), 3, "select bank 2, press, release");
}

#[test]
fn a_sound_goes_to_a_pad_the_console_has() {
    let (duo, pro) = (duo(), pro_ii());
    assert!(transfer::check_target(&duo, 41).is_ok());
    assert!(transfer::check_target(&duo, 48).is_err());
    assert!(transfer::check_target(&pro, 48).is_ok());
    assert_eq!(
        pads::storage_dir(41),
        "/Application/emmc-data/pads/42",
        "folder number is the pad index plus one"
    );
}

#[test]
fn faders_headphones_and_outputs_follow_the_model() {
    let (duo, pro) = (duo(), pro_ii());
    let layout = Layout::of(&duo);
    assert_eq!(layout.model, Model::Duo);
    assert_eq!((layout.physical_faders, layout.virtual_faders, layout.headphones), (4, 5, 2));
    assert_eq!(controls::strips(&duo).iter().filter(|s| s.is_virtual).count(), 5);
    assert_eq!(controls::strips(&pro).iter().filter(|s| s.is_virtual).count(), 3);
    assert_eq!(mixes::headphones(&duo).len(), 2);
    assert_eq!(mixes::headphones(&pro).len(), 4);
    assert_eq!(mixes::available_outputs(&layout).len(), 11);
    assert!(mixes::headphone_type_plan(&duo, 1, mixes::HeadphoneType::Nth100).is_some());
    assert!(mixes::headphone_type_plan(&duo, 2, mixes::HeadphoneType::Nth100).is_none());
}

#[test]
fn the_simulated_duo_looks_like_a_duo() {
    let duo = duo();
    let (_, system) = duo.find("SYSTEM").expect("system");
    assert_eq!(system.prop("systemName").and_then(|v| v.as_str()), Some("RODECaster Duo"));
    let sources: Vec<i64> = duo
        .children_named("CHANNEL")
        .filter_map(|(_, c)| c.prop("channelInputSource").and_then(|v| v.as_i64()))
        .collect();
    assert_eq!(sources, vec![0, 1, 10, 11, 7, 8, 9, 12, 13, -1]);
    assert_eq!(duo.children_named("CHANNEL").count(), 10);
    assert_eq!(duo.children_named("MIX").count(), 390, "30 sources and 13 outputs on both models");
}

#[test]
fn the_normal_modes_of_each_model_fit_in_the_four_places_of_the_kernel() {
    for known in discovery::USB_IDS {
        let ids = discovery::protection_ids(known.product_id);
        let placed = Plan::new(&[], &ids).console;
        assert_eq!(placed.len(), 4, "{:04x}", known.product_id);
        for entry in &placed {
            let model = discovery::usb_id(entry.product).map(|k| k.model);
            assert_eq!(model, Some(known.model), "never an id of the other model");
        }
    }
    let listed = "0x19f7:0x0095:0x00000400";
    assert_eq!(safety::missing_ids(listed, 0x0095), [0x0050, 0x0093, 0x0079]);
    let full = Plan::new(&[], &discovery::protection_ids(0x0095)).value();
    assert!(safety::missing_ids(&full, 0x0095).is_empty());
    assert_eq!(safety::missing_ids(&full, 0x0094).len(), 4, "a Duo's entries protect no Pro II");
}

#[test]
fn only_two_pro_ii_modes_were_ever_tried_and_no_duo_mode() {
    let tried: Vec<(u16, UsbMode)> = discovery::USB_IDS
        .iter()
        .filter(|k| k.support == Support::Supported)
        .map(|k| (k.product_id, k.mode))
        .collect();
    assert_eq!(tried, vec![(0x0037, UsbMode::Standard), (0x0094, UsbMode::Multitrack)]);
}

#[test]
fn a_duo_show_restored_on_the_same_duo_changes_nothing() {
    let duo = duo();
    let plan = restore::plan(&duo, &show_of(&duo), Some("1.7.7"));
    assert!(plan.is_identical(), "{:?}", plan.steps.first());
}

#[test]
fn a_pro_ii_show_on_a_duo_never_writes_the_identity_of_the_console() {
    let plan = restore::plan(&duo(), &show_of(&pro_ii()), Some("1.7.7"));
    let writes_identity = plan
        .steps
        .iter()
        .chain(&plan.dangerous)
        .flat_map(|s| &s.writes)
        .any(|w| matches!(w, restore::Write::Set { property, .. } if property == "boardType"));
    assert!(!writes_identity);
}

#[test]
fn a_duo_show_planned_on_a_pro_ii_does_not_panic() {
    let (console, show) = (pro_ii(), show_of(&duo()));
    let plan = restore::plan(&console, &show, Some("1.7.7"));
    assert!(plan.is_identical(), "nothing of another model is written");
    assert!(!plan.not_restorable.is_empty(), "the plan says why");
    assert!(restore::differs(&console, &show));
}

#[test]
fn a_show_of_another_model_restores_nothing_and_names_both_models() {
    let cases = [
        (
            pro_ii(),
            duo(),
            "RØDECaster Duo, 4 faders and 6 pads per bank",
            "RØDECaster Pro II, 6 faders and 8 pads per bank",
        ),
        (
            duo(),
            pro_ii(),
            "RØDECaster Pro II, 6 faders and 8 pads per bank",
            "RØDECaster Duo, 4 faders and 6 pads per bank",
        ),
    ];
    for (console, show, saved, current) in cases {
        let plan = restore::plan(&console, &show_of(&show), Some("1.7.7"));
        assert!(plan.steps.is_empty() && plan.dangerous.is_empty() && plan.faders.is_empty());
        let reason = &plan.not_restorable.first().expect("a reason").reason;
        assert!(reason.contains(&format!("The show: {saved}.")), "{reason}");
        assert!(reason.contains(&format!("This console: {current}.")), "{reason}");
    }
}
