use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use opencaster_app::pages::{EditFn, Editor, mixes as page};
use opencaster_app::{AppWindow, MixesPage};
use opencaster_device::level::{format_db, position_to_db};
use opencaster_device::mixes::{self, OUTPUTS};
use opencaster_protocol::{Change, Node, Value, apply};
use slint::{ComponentHandle, Model};

const SOURCES: usize = 4;
const MIXES_PAGE: i32 = 5;

fn node(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(node("DUCKER", &[("duckerDepth", Value::Double(-9.0))]));
    root.children.push(node("EMERGENCYMUTE", &[("emergencyMuteActive", Value::Bool(false))]));
    for _ in 0..4 {
        root.children.push(node(
            "HEADPHONE",
            &[("headphoneType", Value::Int(0)), ("headphoneColour", Value::String("ff7aa5ff".into()))],
        ));
    }
    root.children.push(node(
        "OUTPUT",
        &[
            ("outputMonMute", Value::Bool(false)),
            ("outputMonAutoMute", Value::Bool(true)),
            ("outputMonLevel", Value::Double(0.25)),
            ("outputBTLevel", Value::Double(0.5)),
            ("outputBTMute", Value::Bool(false)),
        ],
    ));
    for i in 0..3 {
        root.children.push(node(
            "STREAMERXMIXPRESET",
            &[
                ("streamerXPresetName", Value::String(format!("Show {}", i + 1))),
                ("streamerXPresetCreated", Value::Bool(i < 2)),
            ],
        ));
    }
    for i in 0..OUTPUTS {
        root.children
            .push(node("MIXMINUSES", &[("outputMixMinus", Value::Int(i32::from(i == 6 || i >= 8)))]));
    }
    for source in 0..SOURCES {
        for _ in 0..OUTPUTS {
            let text = if source < 2 { "0.5|0.5" } else { "-1|0" };
            root.children.push(node(
                "MIX",
                &[
                    ("mixLevelWithAnchor", Value::String(text.into())),
                    ("mixLink", Value::Bool(true)),
                    ("mixMute", Value::Bool(false)),
                    ("mixDisabled", Value::Bool(false)),
                ],
            ));
        }
    }
    for id in 0..SOURCES {
        root.children.push(node("INPUTSOURCE", &[("inputId", Value::Int(id as i32))]));
    }
    for source in [1, 0] {
        root.children.push(node("CHANNEL", &[("channelInputSource", Value::Int(source))]));
    }
    root.children.push(node("MASTERCHANNEL", &[("masterCompellorOn", Value::Bool(true))]));
    root.children.push(node("AUDIO", &[("activeStreamerXMixPreset", Value::Int(0))]));
    root
}

fn element(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(ui, label)
        .next()
        .unwrap_or_else(|| panic!("no element labelled {label}"))
}

fn run(queue: &RefCell<Vec<EditFn>>, tree: &mut Node) -> Vec<Change> {
    let mut slot = Some(tree.clone());
    let mut all = Vec::new();
    for edit in queue.borrow_mut().drain(..) {
        let changes = edit(slot.as_ref().expect("tree"));
        for change in &changes {
            assert!(apply(&mut slot, change), "apply");
        }
        all.extend(changes);
    }
    *tree = slot.expect("tree");
    all
}

#[test]
fn mixes_page_reads_and_writes() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let queue: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let sink = queue.clone();
    let editor: Editor = Rc::new(move |edit| sink.borrow_mut().push(edit));
    page::wire(&ui, editor);
    opencaster_app::gui::wire_levels(&ui);

    let mut tree = console();
    page::apply(&ui, &tree);
    ui.window().set_size(slint::LogicalSize::new(1600.0, 2400.0));
    ui.set_page(MIXES_PAGE);
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_data() && g.get_has_matrix());
    assert_eq!(g.get_outputs().row_count(), OUTPUTS);
    assert!(g.get_outputs().row_data(6).expect("chat").mix_minus);
    let rows = g.get_rows();
    assert_eq!(rows.row_count(), 2, "only sources on a channel");
    assert_eq!(rows.row_data(0).expect("row").source, 1, "fader order");
    assert_eq!(g.get_headphones().row_count(), 4);
    assert_eq!(g.get_headphones().row_data(0).expect("hp").sources, 2);
    assert_eq!(g.get_presets().row_count(), 3);
    assert!(g.get_presets().row_data(0).expect("preset").active);
    assert!((g.get_ducker_depth() + 9.0).abs() < 1e-6);

    element(&ui, "Show all 4 sources").invoke_accessible_default_action();
    page::apply(&ui, &tree);
    assert_eq!(g.get_rows().row_count(), SOURCES);
    let off = g.get_rows().row_data(3).expect("unassigned").cells.row_data(0).expect("cell");
    assert!(off.off && !off.audible);

    let cell = element(&ui, "Combo 2 to Headphones 2");
    assert_eq!(cell.accessible_value().as_deref(), Some(format_db(position_to_db(0.5)).as_str()));
    cell.invoke_accessible_default_action();
    element(&ui, "Mix-minus on USB 2").invoke_accessible_default_action();
    element(&ui, "Monitor mute").invoke_accessible_default_action();
    element(&ui, "Ducker depth down").invoke_accessible_default_action();
    element(&ui, "Bluetooth level up").invoke_accessible_default_action();
    element(&ui, "Stream mix preset 2").invoke_accessible_default_action();
    element(&ui, "Stream mix preset 3").invoke_accessible_default_action();

    let changes = run(&queue, &mut tree);
    let names: Vec<&str> = changes
        .iter()
        .map(|c| match c {
            Change::PropertyChanged { name, .. } => name.as_str(),
            _ => panic!("property writes only"),
        })
        .collect();
    assert_eq!(
        names,
        [
            "mixMute",
            "outputMixMinus",
            "outputMonMute",
            "duckerDepth",
            "outputBTLevel",
            "activeStreamerXMixPreset"
        ],
        "the empty preset slot sends nothing"
    );
    let m = mixes::read(&tree);
    assert!(m.matrix[1].cells[2].muted);
    assert!(m.mix_minuses[7].is_mix_minus());
    assert_eq!(m.outputs.monitor.muted, Some(true));
    assert_eq!(m.ducker_depth, Some(-10.0));
    assert!((m.outputs.bluetooth.level.expect("bt") - 0.55).abs() < 1e-6);
    assert_eq!(m.streamer_x.active_preset, Some(1));

    page::apply(&ui, &tree);
    let cell = element(&ui, "Combo 2 to Headphones 2");
    assert_eq!(cell.accessible_value().as_deref(), Some("muted"));
    assert_eq!(cell.accessible_checked(), Some(false));
    assert!(g.get_monitor_muted());
}

#[test]
fn mixes_page_handles_a_bare_tree() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    page::apply(&ui, &Node::new("Rodecaster"));
    ui.set_page(MIXES_PAGE);
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_data());
    assert!(!g.get_has_matrix() && !g.get_has_output() && !g.get_has_ducker());
    assert_eq!(g.get_rows().row_count(), 0);
    assert_eq!(g.get_headphones().row_count(), 0);
}
