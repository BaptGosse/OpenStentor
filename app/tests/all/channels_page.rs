use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::meters::Level;
use openstentor_app::pages::channels::{self, GAIN_STEP_LIMIT_DB};
use openstentor_app::pages::{EditFn, Editor};
use openstentor_app::worker::MeterFrame;
use openstentor_app::{AppWindow, ChannelsPage, Ui};
use openstentor_device::inputs::MicrophoneType;
use openstentor_device::processing::{self, ParamValue, Scope, Section};
use openstentor_protocol::{Change, Node, Value, apply};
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
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| e.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("no {role:?} labelled {label}"))
}

fn click(ui: &AppWindow, label: &str, role: AccessibleRole) {
    element(ui, label, role).invoke_accessible_default_action();
}

fn write(path: Vec<usize>, name: &str, value: Value) -> Change {
    Change::PropertyChanged { path, name: name.into(), value }
}

fn section_id(section: Section) -> i32 {
    Section::ALL.iter().position(|s| *s == section).map_or(-1, |p| p as i32)
}

fn set_channel(tree: &mut Node, channel: usize, name: &str, value: Value) {
    let index = tree.children_named("CHANNEL").nth(channel).map(|(i, _)| i);
    if let Some(i) = index {
        tree.children[i].set(name, value);
    }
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
    assert_eq!(page.get_title(), "Input 1");
    assert_eq!(page.get_source_kind(), 1);
    assert_eq!(page.get_source_index(), 1);
    assert!(page.get_sources().row_count() >= 2);
    assert!(page.get_has_preamp() && page.get_gain_known());
    assert_eq!(page.get_gain(), 39);
    assert_eq!(page.get_gain_label(), "Gain");
    assert!(page.get_phantom_available() && !page.get_phantom());
    assert!(page.get_model_known());
    assert_eq!(page.get_models().row_count(), MicrophoneType::OFFERED.len());
    assert_eq!(page.get_models().row_data(10).expect("model"), "Shure SM7B");
    assert_eq!(page.get_model_index(), 3);
    assert_eq!(page.get_colour_hex(), "ffd43580");
    assert_eq!(page.get_palette_current(), 0);
    assert!(page.get_phantom_caution(), "a condenser without 48 V is flagged");

    assert!(page.get_has_processing() && page.get_processing_known());
    let presets: Vec<String> = page.get_presets().iter().map(|s| s.to_string()).collect();
    assert_eq!(presets, ["Neutral", "Podcast Studio", "Broadcast"]);
    assert_eq!(page.get_preset_index(), 1);

    let titles: Vec<String> = page.get_processors().iter().map(|p| p.title.to_string()).collect();
    assert_eq!(titles.first().map(String::as_str), Some("High-pass filter"));
    assert!(titles.iter().any(|t| t == "EQ"));
    assert_eq!(page.get_effects().row_count(), 6);
    assert!(page.get_effects().iter().all(|e| !e.present), "the sample tree has no effects");
    let eq = page.get_processors().iter().find(|p| p.title == "EQ").expect("eq");
    assert_eq!((eq.plot, eq.has_switch, eq.on, eq.present), (2, true, true, true));
    assert_eq!(page.get_eq_points().row_count(), 3);
    assert!(page.get_eq_plot().curve.starts_with('M'));

    let params = page.get_params();
    assert!(params.iter().any(|p| p.name == "channelDepth"));
    assert!(params.iter().all(|p| p.name != "eqOn"), "the switch of a processor is in its header");
    let ratio = params.iter().find(|p| p.name == "compressorRatio").expect("ratio");
    assert_eq!(ratio.value, "2.0:1");
    assert_eq!(ratio.hint, "");
    let threshold = params.iter().find(|p| p.name == "noiseGateThreshold").expect("threshold");
    assert_eq!(threshold.value, "-45.0 dB");
}

#[test]
fn parameters_are_grouped_by_section() {
    let (ui, _, _) = window();
    channels::apply(&ui, &tree());
    let page = ui.global::<ChannelsPage>();
    let values = page.get_section_values();
    let flags = page.get_section_flags();
    assert_eq!((values.row_count(), flags.row_count()), (Section::ALL.len(), Section::ALL.len()));
    let count = |rows: &slint::ModelRc<slint::ModelRc<openstentor_app::ChannelParam>>, section: Section| {
        usize::try_from(section_id(section)).ok().and_then(|i| rows.row_data(i)).map_or(0, |r| r.row_count())
    };
    assert_eq!(count(&values, Section::Simple), 3, "Depth, Sparkle and Punch");
    assert_eq!((count(&values, Section::Eq), count(&flags, Section::Eq)), (9, 3), "three bands of three");
    assert_eq!(count(&flags, Section::Simple), 0);
    assert_eq!(page.get_stage(), 0);
}

#[test]
fn the_threshold_handle_writes_the_threshold() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_threshold_moved(0, section_id(Section::Compressor), 0.125);
    let changes = run(&queue, &mut tree);
    assert!(
        changes
            .iter()
            .any(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "compressorThreshold"))
    );
    page.invoke_threshold_moved(0, section_id(Section::Eq), 0.5);
    page.invoke_threshold_moved(0, 99, 0.5);
    assert!(run(&queue, &mut tree).is_empty(), "only gate, de-esser and compressor have a threshold");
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
    assert!(!page.get_gain_known() && !page.get_model_known());
    click(&ui, "Channel V1", AccessibleRole::Tab);
    assert_eq!(page.get_selected(), 6);
    assert!(!page.get_has_input());
    assert_eq!(page.get_source_index(), 0);
    assert_eq!(page.get_title(), "Channel V1");
}

#[test]
fn gain_moves_by_small_steps_only() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    element(&ui, "Gain", AccessibleRole::Slider).set_accessible_value("76");
    let expected = 39 + GAIN_STEP_LIMIT_DB as i32;
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputMicrophoneGain", Value::Int(expected))]);
    channels::apply(&ui, &tree);
    assert_eq!(ui.global::<ChannelsPage>().get_gain(), expected);

    click(&ui, "Decrease the gain", AccessibleRole::Button);
    assert_eq!(
        run(&queue, &mut tree),
        vec![write(vec![12], "inputMicrophoneGain", Value::Int(expected - 1))]
    );
    assert_eq!(channels::gain_change(&tree, 0, expected - 1), None);
    assert_eq!(channels::gain_change(&tree, 1, 40), None);
}

#[test]
fn a_dragged_gain_rises_slowly_and_falls_at_once() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    let input = tree.children.iter().position(|n| n.prop("inputId") == Some(&Value::Int(0))).expect("input");
    let gain =
        |tree: &Node| tree.children[input].prop("inputMicrophoneGain").and_then(Value::as_i64).expect("gain");
    let start = gain(&tree);
    for _ in 0..30 {
        page.invoke_gain_changed(0, start as i32 + 30);
        run(&queue, &mut tree);
    }
    assert!((start + 6..=start + 9).contains(&gain(&tree)), "{} from {start}", gain(&tree));
    for _ in 0..10 {
        page.invoke_gain_changed(0, 0);
        run(&queue, &mut tree);
    }
    assert_eq!(gain(&tree), 0);
}

#[test]
fn phantom_power_asks_before_turning_on() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();

    page.set_confirm_phantom(true);
    click(&ui, "Cancel", AccessibleRole::Button);
    assert!(!page.get_confirm_phantom());
    assert!(queue.borrow().is_empty());

    page.set_confirm_phantom(true);
    ElementHandle::find_by_accessible_label(&*ui, "Turn on 48 V")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .last()
        .expect("the key of the question, which comes after the key of the finding")
        .invoke_accessible_default_action();
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputPower", Value::Int(1))]);
    channels::apply(&ui, &tree);
    assert!(page.get_phantom());

    page.invoke_phantom_changed(0, false);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![12], "inputPower", Value::Int(0))]);
}

#[test]
fn input_writes_target_the_source() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_phase_changed(0, true);
    page.invoke_palette_selected(0, 2);
    page.invoke_colour_changed(0, "#123456".into());
    page.invoke_colour_changed(0, "nope".into());
    assert_eq!(
        run(&queue, &mut tree),
        vec![
            write(vec![12], "inputPhaseFlip", Value::Bool(true)),
            write(vec![12], "inputColour", Value::String("ff00c0e0".into())),
            write(vec![12], "inputColour", Value::String("ff123456".into())),
        ]
    );
}

#[test]
fn a_source_that_is_on_another_channel_is_asked_about_then_taken_from_it() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(2, 2);
    assert!(page.get_confirm_source(), "the console does not tell whether fader 3 is up");
    assert!(queue.borrow().is_empty(), "nothing is written before the answer");
    page.set_confirm_source(false);
    page.invoke_source_confirmed();
    assert_eq!(run(&queue, &mut tree), vec![write(vec![2], "channelInputSource", Value::Int(-1))]);
}

#[test]
fn the_source_list_shows_what_the_channel_plays_once_a_choice_is_cancelled() {
    let (ui, queue, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_select(2);
    let shown = || element(&ui, "Source", AccessibleRole::Combobox).accessible_value();
    let before = shown();
    element(&ui, "Source", AccessibleRole::Combobox).set_accessible_value("2");
    assert!(page.get_confirm_source());
    click(&ui, "Cancel", AccessibleRole::Button);
    assert!(!page.get_confirm_source() && queue.borrow_mut().drain(..).all(|edit| edit(&tree).is_empty()));
    assert_eq!(shown(), before);
    page.invoke_select(0);
    assert_eq!(shown().as_deref(), Some("Input 1"), "the list still follows the channel shown");
}

#[test]
fn a_big_gain_jump_from_a_microphone_change_asks_first() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_model_selected(0, 4);
    assert!(page.get_confirm_model());
    assert!(queue.borrow().is_empty());
    page.invoke_model_confirmed(0, 4);
    assert_eq!(
        run(&queue, &mut tree),
        vec![
            write(vec![12], "inputMicrophoneType", Value::Int(4)),
            write(vec![12], "inputMicrophoneGain", Value::Int(50)),
        ]
    );
}

#[test]
fn im2_undo_and_redo_ask_before_48_v_or_a_big_gain() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    let input = tree.children.len() - 3;
    assert_eq!(tree.children[input].prop("inputId"), Some(&Value::Int(0)));
    tree.children[input].set("inputPower", Value::Int(1));
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();

    page.invoke_phantom_changed(0, false);
    assert_eq!(run(&queue, &mut tree).len(), 1);
    channels::apply(&ui, &tree);
    page.invoke_undo();
    assert!(page.get_confirm_step() && !page.get_confirm_step_redo());
    assert!(page.get_confirm_step_text().contains("48 V"), "{}", page.get_confirm_step_text());
    assert!(queue.borrow().is_empty(), "nothing is sent before the answer");
    page.invoke_step_confirmed(false);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![input], "inputPower", Value::Int(1))]);
    channels::apply(&ui, &tree);
    page.set_confirm_step(false);
    page.invoke_redo();
    assert!(!page.get_confirm_step(), "48 V goes off without a question");
    assert_eq!(run(&queue, &mut tree), vec![write(vec![input], "inputPower", Value::Int(0))]);

    page.invoke_model_confirmed(0, 4);
    run(&queue, &mut tree);
    page.invoke_gain_changed(0, 44);
    run(&queue, &mut tree);
    tree.children[input].set("inputMicrophoneGain", Value::Int(20));
    channels::apply(&ui, &tree);
    page.invoke_undo();
    assert!(page.get_confirm_step_text().contains("gain"), "{}", page.get_confirm_step_text());
    assert!(page.get_confirm_step() && queue.borrow().is_empty());
}

#[test]
fn im3_a_new_connection_forgets_the_history_and_ends_a_before_on_the_same_console() {
    let (ui, queue, _) = window();
    let console = |serial: &str| {
        let mut tree = tree();
        let mut system = Node::new("SYSTEM");
        system.set("systemSerialNumber", Value::String(serial.into()));
        tree.children.push(system);
        tree
    };
    let mut tree = console("A");
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_phase_changed(0, true);
    page.invoke_before_changed(0, true);
    run(&queue, &mut tree);
    channels::apply(&ui, &tree);
    assert!(page.get_can_undo());

    openstentor_app::pages::forget_console(&ui);
    assert!(!page.get_can_undo() && !page.get_can_redo() && !page.get_before());
    page.invoke_undo();
    assert!(queue.borrow().is_empty());

    let mut other = console("B");
    channels::apply(&ui, &other);
    assert!(run(&queue, &mut other).is_empty(), "another console is left as it is");
    page.invoke_undo();
    assert!(queue.borrow().is_empty() && !page.get_can_undo());

    channels::apply(&ui, &tree);
    page.invoke_before_changed(1, true);
    run(&queue, &mut tree);
    openstentor_app::pages::forget_console(&ui);
    channels::apply(&ui, &tree);
    assert_eq!(
        run(&queue, &mut tree),
        vec![write(vec![2], "channelBypassProcessing", Value::Bool(false))],
        "the processing that was set aside comes back"
    );
}

#[test]
fn processing_writes_follow_the_console() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();

    page.invoke_bypass_changed(0, true);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![1], "channelBypassProcessing", Value::Bool(true))]);
    page.invoke_undo();
    assert_eq!(run(&queue, &mut tree), vec![write(vec![1], "channelBypassProcessing", Value::Bool(false))]);

    page.invoke_processor_toggled(0, section_id(Section::Eq), false);
    assert_eq!(
        run(&queue, &mut tree),
        vec![
            write(vec![1], "eqOn", Value::Bool(false)),
            write(vec![1], "channelAdvancedProcessing", Value::Bool(true)),
            write(vec![1], "channelCurrentFxPreset", Value::Int(-1)),
        ]
    );
    page.invoke_param_moved(0, "compressorGain".into(), 0.5);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![1], "compressorGain", Value::Double(0.5))]);
    page.invoke_param_moved(0, "masterDelaySeconds".into(), 0.25);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![14], "masterDelaySeconds", Value::Double(0.25))]);
    page.invoke_param_moved(0, "nothing".into(), 0.25);
    page.invoke_param_text(0, "compressorThreshold".into(), "-30 dB".into());
    let typed = run(&queue, &mut tree);
    assert_eq!(typed.len(), 1);
    assert!(matches!(&typed[0], Change::PropertyChanged { name, .. } if name == "compressorThreshold"));

    page.invoke_param_moved(0, "channelDepth".into(), 0.8);
    let macros = run(&queue, &mut tree);
    assert!(
        macros.iter().any(|c| matches!(c,
            Change::PropertyChanged { path, name, value: Value::Double(v) }
                if path == &[1] && name == "channelDepth" && (v - 0.8).abs() < 1e-6)),
        "{macros:?}"
    );
    assert!(macros.contains(&write(vec![1], "channelAdvancedProcessing", Value::Bool(false))));

    page.invoke_preset_selected(0, 0);
    assert_eq!(run(&queue, &mut tree), vec![write(vec![1], "channelCurrentFxPreset", Value::Int(0))]);
    channels::apply(&ui, &tree);
    assert_eq!(page.get_preset_index(), 0);
}

#[test]
fn a_processor_can_be_copied_pasted_and_reset() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    set_channel(&mut tree, 0, "eqMidGain", Value::Double(0.9));
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    let eq = section_id(Section::Eq);
    assert!(!page.get_can_paste());
    page.invoke_processor_copied(0, eq);
    channels::apply(&ui, &tree);
    assert!(page.get_processors().iter().all(|p| p.title != "EQ" || p.pasteable));
    page.invoke_processor_pasted(1, eq);
    assert_eq!(
        run(&queue, &mut tree),
        vec![
            write(vec![2], "eqMidGain", Value::Double(0.9)),
            write(vec![2], "channelCurrentFxPreset", Value::Int(-1)),
        ]
    );
    page.invoke_processor_reset(0, eq);
    let reset = run(&queue, &mut tree);
    assert_eq!(reset.first(), Some(&write(vec![1], "eqMidGain", Value::Double(0.5))));
    page.invoke_undo();
    assert_eq!(
        run(&queue, &mut tree).first(),
        Some(&write(vec![1], "channelCurrentFxPreset", Value::Int(1)))
    );
}

#[test]
fn the_equaliser_curve_moves_bands() {
    let tree = tree();
    let x = channels::plots::frequency_to_x(1000.0) as f32;
    let y = channels::plots::db_to_y(6.0, channels::plots::EQ_DB) as f32;
    let changes = channels::eq_move(&tree, 0, 1, f64::from(x), f64::from(y));
    assert!(changes.contains(&write(vec![1], "eqMidGain", Value::Double(0.75))));
    assert!(changes.iter().any(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "eqMidBell")));
    assert!(!channels::eq_width(&tree, 0, 1, 1).is_empty());
    assert!(channels::eq_move(&tree, 0, 7, 0.5, 0.5).is_empty());
}

#[test]
fn the_live_level_reaches_the_page() {
    let (ui, _, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    assert!(!page.get_live_known());
    let mut strips = vec![Level::SILENT; 9];
    strips[0] = Level { peak_db: -20.0, rms_db: -26.0, hold_db: -18.0, clip: false };
    channels::meters(&ui, &MeterFrame { strips, physical: 6, main: Level::SILENT });
    assert!(page.get_live_known());
    assert_eq!(page.get_live_text(), "-20 dB");
    assert!((page.get_live_peak() - 40.0 / 60.0).abs() < 1e-3);
    page.invoke_assist_start(0);
    assert_eq!(page.get_assist_state(), 1);
    page.invoke_assist_cancel();
    assert_eq!(page.get_assist_state(), 0);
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
    assert_eq!(channels::channel_label_for(0, 6), "1");
    assert_eq!(channels::channel_label_for(8, 6), "V3");
    assert_eq!(channels::channel_label_for(9, 6), "10");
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
    assert_eq!(channels::source_pick(&tree, 0, 0), Some(None));
    assert_eq!(channels::source_pick(&tree, 0, 9), None);
    assert_eq!(channels::source_pick(&tree, 2, 2), Some(Some(1)));
    assert_eq!(
        channels::preset_change(&tree, 0, 0),
        vec![write(vec![1], "channelCurrentFxPreset", Value::Int(0))]
    );
    assert_eq!(channels::param_change(&tree, 0, "eqOn", ParamValue::Bool(true)), None);
}

#[test]
fn a_channel_is_given_a_name_and_emptying_it_gives_the_source_back() {
    let (ui, queue, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    assert!(page.get_can_rename() && !page.get_title_given());
    assert_eq!(page.get_source_name(), "Input 1");

    page.invoke_rename(0, "  Alice  ".into());
    assert_eq!(queue.borrow().len(), 1, "the console state is asked again, so that every page follows");
    assert_eq!(page.get_title(), "Alice");
    assert!(page.get_title_given());
    assert_eq!(page.get_source_name(), "Input 1", "what an empty name gives back");
    assert_eq!(page.get_tabs().row_data(0).expect("tab").source, "Alice");
    assert_ne!(page.get_tabs().row_data(1).expect("tab").source, "Alice");

    page.invoke_rename(0, "".into());
    assert_eq!(page.get_title(), "Input 1");
    assert!(!page.get_title_given());
}

#[test]
fn a_name_waits_while_the_channel_plays_another_source_and_the_page_says_so() {
    let (ui, _, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_rename(0, "Alice".into());
    assert_eq!(page.get_title(), "Alice");

    set_channel(&mut tree, 0, "channelInputSource", Value::Int(1));
    channels::apply(&ui, &tree);
    assert_ne!(page.get_title(), "Alice");
    assert!(!page.get_title_given());
    let says = page.get_findings().iter().any(|f| f.text.contains("Alice") && f.severity == 2);
    assert!(says, "one short sentence tells where the name went");

    set_channel(&mut tree, 0, "channelInputSource", Value::Int(0));
    channels::apply(&ui, &tree);
    assert_eq!(page.get_title(), "Alice");
    assert!(page.get_findings().iter().all(|f| !f.text.contains("Alice")));
}

#[test]
fn a_channel_that_plays_nothing_cannot_be_named() {
    let (ui, queue, _) = window();
    let tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_select(2);
    assert!(!page.get_can_rename());
    page.invoke_rename(2, "Nobody".into());
    assert!(page.get_title().starts_with("Channel"));
    assert!(!page.get_tabs().iter().any(|t| t.source == "Nobody"));
    let _ = queue;
}

#[test]
fn the_messages_of_a_named_channel_say_its_number_and_its_name() {
    let (ui, queue, _) = window();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_rename(0, "Alice".into());
    queue.borrow_mut().clear();
    page.invoke_gain_changed(0, 41);
    run(&queue, &mut tree);
    channels::apply(&ui, &tree);
    assert!(page.get_undo_text().contains("1 (Alice)"), "{}", page.get_undo_text());
}

fn with_transmitter(tree: &mut Node, props: &[(&str, Value)]) {
    set_channel(tree, 2, "channelInputSource", Value::Int(19));
    tree.children.push(source(19, 0, -1, 3, "ff00cbf8"));
    let mut radio = Node::new("RADIO");
    let mut slot = Node::new("RADIOTX");
    for (k, v) in props {
        slot.set(k, v.clone());
    }
    radio.children.push(slot);
    radio.children.push(Node::new("RADIOTX"));
    tree.children.push(radio);
}

#[test]
fn a_wireless_channel_says_whether_its_transmitter_is_there_and_what_it_reports() {
    let (ui, _, _) = window();
    let page = ui.global::<ChannelsPage>();
    let mut tree = tree();
    channels::apply(&ui, &tree);
    assert!(!page.get_wireless_known(), "an ordinary channel has no wireless card");

    with_transmitter(
        &mut tree,
        &[
            ("txDeviceType", Value::Int(1)),
            ("txConnected", Value::Bool(true)),
            ("txBatteryLevel", Value::Int(12)),
            ("txRecord", Value::Bool(true)),
            ("txRemoteMute", Value::Bool(true)),
            ("txDeviceSN", Value::String("SERIAL123".into())),
        ],
    );
    page.set_selected(2);
    channels::apply(&ui, &tree);
    assert!(page.get_wireless_known() && page.get_wireless_state() == 2 && page.get_wireless_low());
    assert_eq!(page.get_wireless_status(), "Transmitter connected");
    assert_eq!(page.get_wireless_detail(), "Battery: 12 %, Recording, Muted");
    assert!(page.get_wireless_advice().is_empty());
    assert!(!page.get_wireless_raw().contains("SERIAL123"));

    set_channel(&mut tree, 2, "channelWirelessMute", Value::Bool(true));
    channels::apply(&ui, &tree);
    assert!(page.get_wireless_detail().ends_with("Muted"));
}

#[test]
fn a_wireless_channel_without_a_transmitter_says_what_to_do() {
    let (ui, _, _) = window();
    let page = ui.global::<ChannelsPage>();
    let mut tree = tree();
    with_transmitter(&mut tree, &[("txDeviceType", Value::Int(-1)), ("txConnected", Value::Bool(false))]);
    page.set_selected(2);
    channels::apply(&ui, &tree);
    assert!(page.get_wireless_known() && page.get_wireless_state() == 0);
    assert_eq!(page.get_wireless_status(), "No transmitter paired");
    assert!(page.get_wireless_detail().is_empty());
    assert!(page.get_wireless_advice().contains("Pair a transmitter"));
}

#[test]
fn in_a_small_window_the_input_stands_beside_the_gain_and_the_processors_follow() {
    let (ui, _queue, _editor) = window();
    channels::apply(&ui, &tree());
    ui.set_page(3);
    ui.global::<Ui>().invoke_set_advanced(true);
    ui.window().set_size(slint::LogicalSize::new(900.0, 600.0));
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    let dial = ElementHandle::find_by_element_type_name(&*ui, "GainBlock").next().expect("the gain");
    let source = ElementHandle::find_by_accessible_label(&*ui, "Source").next().expect("the source");
    let right = dial.absolute_position().x + dial.size().width;
    assert!(source.absolute_position().x >= right, "{} beside {right}", source.absolute_position().x);
    assert!(source.absolute_position().y + source.size().height <= 600.0, "without scrolling");
    // What is below the window is not found: it is made higher to see the processors.
    ui.window().set_size(slint::LogicalSize::new(900.0, 1200.0));
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    let dial = ElementHandle::find_by_element_type_name(&*ui, "GainBlock").next().expect("the gain");
    let glass = ElementHandle::find_by_element_id(&*ui, "AdvancedPanel::glass").next().expect("the glass");
    // Side by side, the gain and the input take about 480; one under the other, 800.
    let below = glass.absolute_position().y - dial.absolute_position().y;
    assert!(below < 600.0, "the processors follow the gain: {below}");
}

#[test]
fn the_chain_of_processors_shows_on_every_stage_in_advanced_mode() {
    let (ui, _queue, _editor) = window();
    channels::apply(&ui, &tree());
    ui.set_page(3);
    ui.global::<Ui>().invoke_set_advanced(true);
    for (width, height) in [(1280.0, 3000.0), (900.0, 3000.0)] {
        ui.window().set_size(slint::LogicalSize::new(width, height));
        for stage in 0..10 {
            ui.global::<ChannelsPage>().set_stage(stage);
            let glass =
                ElementHandle::find_by_element_id(&*ui, "AdvancedPanel::glass").next().expect("the glass");
            let chain = ElementHandle::find_by_accessible_label(&*ui, "Processing chain").next();
            let wanted = chain.map_or(64.0, |c| c.size().height) + 56.0;
            assert!(
                glass.size().height >= wanted,
                "stage {stage} at {width}: the glass is {} high for a chain and a header of {wanted}",
                glass.size().height
            );
        }
    }
}
