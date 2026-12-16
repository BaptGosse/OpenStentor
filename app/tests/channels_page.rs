use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use opencaster_app::pages::channels::{self, GAIN_STEP_LIMIT_DB};
use opencaster_app::pages::{EditFn, Editor};
use opencaster_app::{AppWindow, ChannelsPage};
use opencaster_device::processing::{self, ParamValue, Scope, Section};
use opencaster_protocol::{Change, Node, Value, apply};
use slint::{ComponentHandle, Model};

type Queue = Rc<RefCell<Vec<EditFn>>>;

fn defaults(name: &str, scope: Scope) -> Node {
    let mut node = Node::new(name);
    for p in processing::scope_params(scope) {
        node.set(p.name, p.default_value().to_value());
    }
    node
}

fn source(id: i32, gain: i32, power: i32, input_type: i32, colour: &str) -> Node {
    let mut s = Node::new("INPUTSOURCE");
    s.set("inputId", Value::Int(id));
    s.set("inputColour", Value::String(colour.into()));
    s.set("inputDigitalGain", Value::Int(0));
    s.set("inputInstrumentGain", Value::Int(0));
    s.set("inputMicrophoneGain", Value::Int(gain));
    s.set("inputPower", Value::Int(power));
    s.set("inputType", Value::Int(input_type));
    s.set("inputPhaseFlip", Value::Bool(false));
    s.set("inputMicrophoneType", Value::Int(3));
    s.set("inputSipCallSlot", Value::Int(-1));
    s
}

fn preset(idx: i32, name: &str) -> Node {
    let mut p = Node::new("FXPRESET");
    p.set("fxPresetIdx", Value::Int(idx));
    p.set("fxPresetContents", Value::String(format!("{name}|0.3|0.35")));
    p
}

fn tree() -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..9 {
        panel.children.push(Node::new("FADER"));
    }
    root.children.push(panel);
    for i in 0..10 {
        let mut c = defaults("CHANNEL", Scope::Channel);
        c.set("channelInputSource", Value::Int(if i < 2 { i } else { -1 }));
        c.set("channelCurrentFxPreset", Value::Int(1));
        root.children.push(c);
    }
    root.children.push(source(1, 50, -1, -1, "ffffe600"));
    root.children.push(source(0, 39, 0, 0, "ffd43580"));
    let mut presets = Node::new("FXPRESETS");
    presets.children.push(preset(0, "Neutral"));
    presets.children.push(preset(1, "Podcast Studio"));
    root.children.push(presets);
    root.children.push(defaults("MASTERCHANNEL", Scope::Master));
    root
}

fn window() -> (AppWindow, Queue, Editor) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.set_page(3);
    ui.window().set_size(slint::LogicalSize::new(1400.0, 3000.0));
    let queue: Queue = Rc::default();
    let q = queue.clone();
    let editor: Editor = Rc::new(move |edit| q.borrow_mut().push(edit));
    channels::wire(&ui, editor.clone());
    (ui, queue, editor)
}

fn run(queue: &Queue, tree: &mut Node) -> Vec<Change> {
    let edits: Vec<EditFn> = queue.borrow_mut().drain(..).collect();
    let mut changes = Vec::new();
    for edit in edits {
        for change in edit(tree) {
            let mut root = Some(tree.clone());
            apply(&mut root, &change);
            *tree = root.expect("tree");
            changes.push(change);
        }
    }
    changes
}

fn element(ui: &AppWindow, label: &str, role: AccessibleRole) -> ElementHandle {
    ElementHandle::find_by_accessible_label(ui, label)
        .find(|e| e.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("no {role:?} labelled {label}"))
}

fn click(ui: &AppWindow, label: &str, role: AccessibleRole) {
    element(ui, label, role).invoke_accessible_default_action();
}

fn write(path: Vec<usize>, name: &str, value: Value) -> Change {
    Change::PropertyChanged { path, name: name.into(), value }
}

#[test]
fn apply_fills_the_page() {
    let (ui, _, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();

    let tabs = page.get_tabs();
    assert_eq!(tabs.row_count(), 10);
    let labels: Vec<String> = tabs.iter().map(|t| t.label.to_string()).collect();
    assert_eq!(labels, ["1", "2", "3", "4", "5", "6", "V1", "V2", "V3", "10"]);
    assert_eq!(tabs.row_data(0).expect("tab").source, "Input 1");
    assert_eq!(tabs.row_data(2).expect("tab").source, "No source");

    assert!(page.get_has_input());
    assert_eq!(page.get_source_label(), "Input 1");
    assert_eq!(page.get_mic_type_name(), "Condenser");
    assert_eq!(page.get_source_index(), 1);
    assert_eq!(page.get_sources().row_count(), 3);
    assert!(page.get_has_preamp() && page.get_gain_known());
    assert_eq!(page.get_gain(), 39);
    assert!(page.get_phantom_available() && !page.get_phantom());
    assert_eq!(page.get_mic_type(), 3);
    assert_eq!(page.get_colour_hex(), "ffd43580");

    assert!(page.get_processing_known());
    let presets: Vec<String> = page.get_presets().iter().map(|s| s.to_string()).collect();
    assert_eq!(presets, ["None", "Neutral", "Podcast Studio"]);
    assert_eq!(page.get_preset_index(), 2);

    let sections = page.get_sections();
    let on_page = |s: &Section| *s != Section::General && matches!(s.scope(), Scope::Channel | Scope::Master);
    assert_eq!(sections.row_count(), Section::ALL.iter().filter(|s| on_page(s)).count());
    let params = page.get_params();
    let shown = processing::PARAMS.iter().filter(|p| on_page(&p.section)).count();
    assert_eq!(params.row_count(), shown);
    assert!(params.iter().all(|p| p.present));
    let ratio = params.iter().find(|p| p.name == "compressorRatio").expect("ratio");
    assert_eq!(ratio.value, "2.0:1");
    assert_eq!(ratio.hint, "");
    let threshold = params.iter().find(|p| p.name == "noiseGateThreshold").expect("threshold");
    assert_eq!(threshold.value, "-45.0 dB");
    assert_eq!(threshold.hint, "");
    let simple = sections.iter().find(|s| s.title == "Simple").expect("simple");
    let hpf = sections.iter().find(|s| s.title == "High-pass filter").expect("hpf");
    assert!(simple.active && !hpf.active);
}

#[test]
fn selecting_a_channel_shows_its_input() {
    let (ui, _, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    click(&ui, "Channel 2", AccessibleRole::Tab);
    assert_eq!(page.get_selected(), 1);
    assert!(page.get_has_input() && !page.get_has_preamp() && !page.get_phantom_available());
    assert_eq!(page.get_input_type(), "No preamp");
    click(&ui, "Channel V1", AccessibleRole::Tab);
    assert_eq!(page.get_selected(), 6);
    assert!(!page.get_has_input());
    assert_eq!(page.get_source_index(), 0);
}

#[test]
fn gain_moves_by_small_steps_only() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    element(&ui, "Microphone gain", AccessibleRole::Slider).set_accessible_value("76");
    let expected = 39 + GAIN_STEP_LIMIT_DB as i32;
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputMicrophoneGain", Value::Int(expected))]);
    channels::apply(&ui, &tree);
    assert_eq!(ui.global::<ChannelsPage>().get_gain(), expected);

    click(&ui, "Decrease microphone gain", AccessibleRole::Button);
    assert_eq!(
        run(&queue, &mut tree),
        vec![write(vec![12], "inputMicrophoneGain", Value::Int(expected - 1))]
    );
    assert_eq!(channels::gain_change(&tree, 0, expected - 1), None);
    assert_eq!(channels::gain_change(&tree, 1, 40), None);
}

#[test]
fn phantom_power_asks_before_turning_on() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();

    click(&ui, "Phantom power", AccessibleRole::Checkbox);
    assert!(page.get_confirm_phantom());
    assert!(queue.borrow().is_empty());
    click(&ui, "Cancel", AccessibleRole::Button);
    assert!(!page.get_confirm_phantom());
    assert!(queue.borrow().is_empty());

    click(&ui, "Phantom power", AccessibleRole::Checkbox);
    click(&ui, "Turn on phantom power", AccessibleRole::Button);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputPower", Value::Int(1))]);
    channels::apply(&ui, &tree);
    assert!(page.get_phantom());

    click(&ui, "Phantom power", AccessibleRole::Checkbox);
    assert!(!page.get_confirm_phantom());
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputPower", Value::Int(0))]);
}

#[test]
fn input_writes_target_the_source() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    click(&ui, "Phase flip", AccessibleRole::Checkbox);
    click(&ui, "Next microphone type", AccessibleRole::Button);
    click(&ui, "Colour ff00c0e0", AccessibleRole::Button);
    page.invoke_colour_changed(0, "#123456".into());
    page.invoke_colour_changed(0, "nope".into());
    page.invoke_source_selected(2, 2);
    assert_eq!(
        run(&queue, &mut tree),
        vec![
            write(vec![12], "inputPhaseFlip", Value::Bool(true)),
            write(vec![12], "inputMicrophoneType", Value::Int(4)),
            write(vec![12], "inputColour", Value::String("ff00c0e0".into())),
            write(vec![12], "inputColour", Value::String("ff123456".into())),
            write(vec![3], "channelInputSource", Value::Int(1)),
        ]
    );
}

#[test]
fn processing_writes() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    click(&ui, "Advanced mode", AccessibleRole::Button);
    click(&ui, "Bypass processing", AccessibleRole::Checkbox);
    element(&ui, "Make-up gain", AccessibleRole::Slider).set_accessible_value("0.5");
    page.invoke_param_toggled(0, "eqOn".into(), false);
    page.invoke_param_moved(0, "masterDelaySeconds".into(), 0.25);
    page.invoke_param_moved(0, "nothing".into(), 0.25);
    page.invoke_preset_selected(0, 0);
    let changes = run(&queue, &mut tree);
    assert_eq!(
        changes,
        vec![
            write(vec![1], "channelAdvancedProcessing", Value::Bool(true)),
            write(vec![1], "channelBypassProcessing", Value::Bool(true)),
            write(vec![1], "compressorGain", Value::Double(0.5)),
            write(vec![1], "eqOn", Value::Bool(false)),
            write(vec![14], "masterDelaySeconds", Value::Double(0.25)),
            write(vec![1], "channelCurrentFxPreset", Value::Int(-1)),
        ]
    );
    channels::apply(&ui, &tree);
    assert!(page.get_advanced() && page.get_bypass());
    assert_eq!(page.get_preset_index(), 0);
    let delay = page.get_params().iter().find(|p| p.name == "masterDelaySeconds").expect("delay");
    assert_eq!(delay.value, "250 ms");
}

#[test]
fn missing_properties_are_shown_and_never_written() {
    let (ui, queue, _) = window();
    let mut tree = Node::new("Rodecaster");
    let mut channel = Node::new("CHANNEL");
    channel.set("channelInputSource", Value::Int(4));
    tree.children.push(channel);
    let mut bare = Node::new("INPUTSOURCE");
    bare.set("inputId", Value::Int(4));
    tree.children.push(bare);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    assert_eq!(page.get_tabs().row_count(), 1);
    assert!(page.get_has_input() && !page.get_has_preamp() && !page.get_phase_known());
    assert!(!page.get_processing_known());
    assert_eq!(page.get_preset_index(), -1);
    assert!(page.get_params().iter().all(|p| !p.present && p.value == "not reported"));
    page.invoke_param_toggled(0, "eqOn".into(), false);
    page.invoke_gain_changed(0, 40);
    page.invoke_phantom_changed(0, true);
    page.invoke_select(5);
    assert_eq!(page.get_selected(), 0);
    assert!(run(&queue, &mut tree).is_empty());
}

#[test]
fn helpers() {
    assert_eq!(channels::parse_hex("#00ff00"), Some(0xff00_ff00));
    assert_eq!(channels::parse_hex("8000FF00"), Some(0x8000_ff00));
    assert_eq!(channels::parse_hex("00ff0"), None);
    assert_eq!(channels::channel_label(0), "1");
    assert_eq!(channels::channel_label(8), "V3");
    assert_eq!(channels::channel_label(9), "10");
    assert_eq!(channels::param_label("noiseGateHysteresis"), "Hysteresis");
    assert_eq!(channels::param_label("compressorOn"), "Enabled");
    assert_eq!(channels::param_label("masterCompellorThreshold"), "Threshold");
    assert_eq!(channels::param_label("eqMidQ"), "Mid Q");
    assert_eq!(channels::param_label("eqLowGain"), "Low gain");
    let gain = processing::param("eqLowGain").expect("gain");
    assert_eq!(channels::format_value(gain, 0.5875), "+2.2 dB");
    let attack = processing::param("compressorAttack").expect("attack");
    assert_eq!(channels::format_value(attack, 0.4226), "0.7 ms");
    let tree = tree();
    assert_eq!(
        channels::source_change(&tree, 0, 0),
        Some(write(vec![1], "channelInputSource", Value::Int(-1)))
    );
    assert_eq!(channels::source_change(&tree, 0, 9), None);
    assert_eq!(
        channels::preset_change(&tree, 0, 1),
        Some(write(vec![1], "channelCurrentFxPreset", Value::Int(0)))
    );
    assert_eq!(channels::param_change(&tree, 0, "eqOn", ParamValue::Bool(true)), None);
}
