use std::cell::RefCell;
use std::rc::Rc;

use opencaster_device::controls::PHYSICAL_FADERS;
use opencaster_device::inputs::{self, Input, MICROPHONE_GAIN_DB, NO_SOURCE};
use opencaster_device::processing::{self, Confidence, Kind, Mode, Param, ParamValue, Scope, Section, Unit};
use opencaster_protocol::{Change, Node, Value};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::{AppWindow, ChannelParam, ChannelSection, ChannelSwatch, ChannelTab, ChannelsPage};

/// Largest microphone gain change sent in one write, whatever the slider asks for.
pub const GAIN_STEP_LIMIT_DB: i64 = 6;

const PALETTE: [u32; 11] = [
    0xffd4_3580,
    0xffff_e600,
    0xff00_c0e0,
    0xfffd_ba0e,
    0xffdd_1919,
    0xff70_00ff,
    0xff00_47ff,
    0xff00_cbf8,
    0xffff_b800,
    0xffff_00e5,
    0xffff_ffff,
];

thread_local! {
    static LAST: RefCell<Option<Node>> = const { RefCell::new(None) };
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    render(ui, tree);
    LAST.with(|last| *last.borrow_mut() = Some(tree.clone()));
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<ChannelsPage>();

    let weak = ui.as_weak();
    page.on_select(move |index| {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<ChannelsPage>();
        page.set_selected(index.max(0));
        page.set_confirm_phantom(false);
        LAST.with(|last| {
            if let Some(tree) = last.borrow().as_ref() {
                render(&ui, tree);
            }
        });
    });

    let e = edit.clone();
    page.on_source_selected(move |channel, index| {
        send(&e, channel, move |tree, channel| source_change(tree, channel, index));
    });
    let e = edit.clone();
    page.on_gain_changed(move |channel, db| {
        send(&e, channel, move |tree, channel| gain_change(tree, channel, db));
    });
    let e = edit.clone();
    page.on_gain_step(move |channel, delta| {
        let delta = delta.clamp(-1, 1);
        send(&e, channel, move |tree, channel| {
            inputs::nudge_microphone_gain(tree, inputs::channel_source(tree, channel)?, delta)
        });
    });
    let e = edit.clone();
    page.on_phantom_changed(move |channel, on| {
        send(&e, channel, move |tree, channel| {
            inputs::phantom_power_write(tree, inputs::channel_source(tree, channel)?, on)
        });
    });
    let e = edit.clone();
    page.on_phase_changed(move |channel, flipped| {
        send(&e, channel, move |tree, channel| {
            inputs::phase_flip_write(tree, inputs::channel_source(tree, channel)?, flipped)
        });
    });
    let e = edit.clone();
    page.on_mic_type_changed(move |channel, code| {
        send(&e, channel, move |tree, channel| {
            inputs::microphone_type_write(tree, inputs::channel_source(tree, channel)?, code)
        });
    });
    let e = edit.clone();
    page.on_colour_changed(move |channel, text| {
        let Some(argb) = parse_hex(&text) else { return };
        send(&e, channel, move |tree, channel| {
            inputs::colour_write(tree, inputs::channel_source(tree, channel)?, argb)
        });
    });
    let e = edit.clone();
    page.on_bypass_changed(move |channel, on| {
        send(&e, channel, move |tree, channel| {
            param_change(tree, channel, "channelBypassProcessing", ParamValue::Bool(on))
        });
    });
    let e = edit.clone();
    page.on_advanced_changed(move |channel, on| {
        send(&e, channel, move |tree, channel| {
            param_change(tree, channel, "channelAdvancedProcessing", ParamValue::Bool(on))
        });
    });
    let e = edit.clone();
    page.on_preset_selected(move |channel, index| {
        send(&e, channel, move |tree, channel| preset_change(tree, channel, index));
    });
    let e = edit.clone();
    page.on_param_toggled(move |channel, name, on| {
        let name = name.to_string();
        send(&e, channel, move |tree, channel| param_change(tree, channel, &name, ParamValue::Bool(on)));
    });
    let e = edit;
    page.on_param_moved(move |channel, name, raw| {
        let name = name.to_string();
        let raw = f64::from(raw);
        send(&e, channel, move |tree, channel| param_change(tree, channel, &name, ParamValue::Float(raw)));
    });
}

fn send(edit: &Editor, channel: i32, f: impl FnOnce(&Node, usize) -> Option<Change> + Send + 'static) {
    if let Ok(channel) = usize::try_from(channel) {
        edit(Box::new(move |tree| f(tree, channel).into_iter().collect()));
    }
}

/// Moves the microphone gain of the channel's source towards `db`, at most
/// [`GAIN_STEP_LIMIT_DB`] away from its current value.
pub fn gain_change(tree: &Node, channel: usize, db: i32) -> Option<Change> {
    let id = inputs::channel_source(tree, channel)?;
    let current = inputs::input(tree, id)?.microphone_gain?;
    let target = i64::from(db).clamp(current - GAIN_STEP_LIMIT_DB, current + GAIN_STEP_LIMIT_DB);
    if target == current {
        return None;
    }
    inputs::microphone_gain_write(tree, id, i32::try_from(target).ok()?)
}

/// Assigns the source at `index` of the page's source list (0 is "None").
pub fn source_change(tree: &Node, channel: usize, index: i32) -> Option<Change> {
    let source = match usize::try_from(index).ok()? {
        0 => None,
        i => Some(sorted_inputs(tree).get(i - 1)?.id),
    };
    inputs::channel_source_write(tree, channel, source)
}

/// Selects the FX preset at `index` of the page's preset list (0 is "None").
pub fn preset_change(tree: &Node, channel: usize, index: i32) -> Option<Change> {
    let current = channel_node(tree, channel).and_then(|n| n.prop("channelCurrentFxPreset")?.as_i64());
    let value = match usize::try_from(index).ok()? {
        0 => -1,
        i => preset_entries(tree, current).get(i - 1)?.0,
    };
    param_change(tree, channel, "channelCurrentFxPreset", ParamValue::Int(value))
}

/// Writes one processing property of the channel, or of the master for master sections.
/// `None` for an unknown name, a missing node or a property the console does not report.
pub fn param_change(tree: &Node, channel: usize, name: &str, value: ParamValue) -> Option<Change> {
    let param = processing::param(name)?;
    let path = match param.scope() {
        Scope::Channel => inputs::channel_path(tree, channel)?,
        Scope::Master => processing::master_path(tree)?,
    };
    let current = param.read(tree.at(&path)?)?;
    let value = param.coerce(value);
    if value == param.coerce(current) {
        return None;
    }
    Some(processing::set(&path, param, value))
}

/// Parses `AARRGGBB` or `RRGGBB`, with an optional `#`.
pub fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim().trim_start_matches('#');
    match text.len() {
        6 => inputs::parse_colour(&format!("ff{text}")),
        _ => inputs::parse_colour(text),
    }
}

pub fn channel_label(index: usize) -> String {
    let virtuals = PHYSICAL_FADERS..PHYSICAL_FADERS + 3;
    if virtuals.contains(&index) {
        format!("V{}", index - PHYSICAL_FADERS + 1)
    } else {
        format!("{}", index + 1)
    }
}

fn channel_node(tree: &Node, channel: usize) -> Option<&Node> {
    tree.children_named("CHANNEL").nth(channel).map(|(_, n)| n)
}

fn sorted_inputs(tree: &Node) -> Vec<Input> {
    let mut all = inputs::inputs(tree);
    all.sort_by_key(|i| i.id);
    all.dedup_by_key(|i| i.id);
    all
}

/// `(fxPresetIdx, name)` of every preset, plus a placeholder for the current one if unlisted.
fn preset_entries(tree: &Node, current: Option<i64>) -> Vec<(i64, String)> {
    let mut entries: Vec<(i64, String)> = tree
        .find("FXPRESETS")
        .map(|(_, node)| {
            node.children_named("FXPRESET")
                .filter_map(|(_, p)| {
                    let idx = p.prop("fxPresetIdx")?.as_i64()?;
                    let name = p
                        .prop("fxPresetContents")
                        .and_then(Value::as_str)
                        .and_then(|c| c.split('|').next())
                        .filter(|n| !n.trim().is_empty())
                        .map_or_else(|| format!("Preset {}", idx + 1), |n| n.trim().to_string());
                    Some((idx, name))
                })
                .collect()
        })
        .unwrap_or_default();
    if let Some(idx) = current.filter(|i| *i >= 0)
        && !entries.iter().any(|(i, _)| *i == idx)
    {
        entries.push((idx, format!("Preset {}", idx + 1)));
    }
    entries.sort_by_key(|(i, _)| *i);
    entries.dedup_by_key(|(i, _)| *i);
    entries
}

fn colour(argb: u32) -> Color {
    Color::from_argb_encoded(argb)
}

fn sync<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if let Some(model) = current.as_any().downcast_ref::<VecModel<T>>()
        && model.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
        return None;
    }
    Some(ModelRc::from(Rc::new(VecModel::from(rows))))
}

macro_rules! put {
    ($page:expr, $get:ident, $set:ident, $value:expr) => {{
        let value = $value;
        if $page.$get() != value {
            $page.$set(value);
        }
    }};
}

macro_rules! put_rows {
    ($page:expr, $get:ident, $set:ident, $rows:expr) => {{
        if let Some(model) = sync($page.$get(), $rows) {
            $page.$set(model);
        }
    }};
}

fn text(s: impl Into<SharedString>) -> SharedString {
    s.into()
}

fn render(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<ChannelsPage>();
    let channels: Vec<&Node> = tree.children_named("CHANNEL").map(|(_, n)| n).collect();
    let all = sorted_inputs(tree);

    let tabs: Vec<ChannelTab> = channels
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let source = node.prop("channelInputSource").and_then(Value::as_i64).filter(|s| *s != NO_SOURCE);
            let input = source.and_then(|id| all.iter().find(|x| x.id == id));
            let name = match (source, input) {
                (None, _) => "No source".to_string(),
                (Some(_), Some(input)) => input.label().text,
                (Some(id), None) => inputs::source_label(id).text,
            };
            let argb = input.and_then(|x| x.colour);
            ChannelTab {
                label: channel_label(i).into(),
                source: name.into(),
                colour: argb.map(colour).unwrap_or_default(),
                has_colour: argb.is_some(),
            }
        })
        .collect();
    put_rows!(page, get_tabs, set_tabs, tabs);

    let mut selected = usize::try_from(page.get_selected()).unwrap_or(0);
    if !channels.is_empty() && selected >= channels.len() {
        selected = channels.len() - 1;
        page.set_selected(selected as i32);
    }
    let node = channels.get(selected).copied();
    put!(page, get_has_channel, set_has_channel, node.is_some());

    let mut sources = vec![text("None")];
    sources.extend(all.iter().map(|i| text(format!("{} (input {})", i.label().text, i.id))));
    put_rows!(page, get_sources, set_sources, sources);

    let source = inputs::channel_source(tree, selected).filter(|_| node.is_some());
    let source_index = match source {
        None => 0,
        Some(id) => all.iter().position(|i| i.id == id).map_or(-1, |p| p as i32 + 1),
    };
    put!(page, get_source_index, set_source_index, source_index);
    render_input(&page, source.and_then(|id| all.iter().find(|i| i.id == id)), &all);
    render_processing(&page, tree, node);
}

fn render_input(page: &ChannelsPage<'_>, input: Option<&Input>, all: &[Input]) {
    put!(page, get_has_input, set_has_input, input.is_some());
    let label = input.map(Input::label);
    put!(
        page,
        get_source_label,
        set_source_label,
        text(label.as_ref().map(|l| l.text.clone()).unwrap_or_default())
    );
    let hint = match &label {
        Some(l) if !l.certain => "name unverified",
        _ => "",
    };
    put!(page, get_source_hint, set_source_hint, text(hint));

    let argb = input.and_then(|i| i.colour);
    put!(page, get_has_colour, set_has_colour, argb.is_some());
    put!(page, get_colour, set_colour, argb.map(colour).unwrap_or_default());
    put!(page, get_colour_hex, set_colour_hex, text(argb.map(inputs::format_colour).unwrap_or_default()));
    let mut palette: Vec<u32> = PALETTE.to_vec();
    for c in all.iter().filter_map(|i| i.colour) {
        if !palette.contains(&c) && palette.len() < 16 {
            palette.push(c);
        }
    }
    let swatches: Vec<ChannelSwatch> = palette
        .into_iter()
        .map(|c| ChannelSwatch { colour: colour(c), hex: inputs::format_colour(c).into() })
        .collect();
    put_rows!(page, get_palette, set_palette, swatches);

    let preamp = input.is_some_and(Input::has_preamp);
    put!(page, get_has_preamp, set_has_preamp, preamp);
    put!(page, get_gain_minimum, set_gain_minimum, *MICROPHONE_GAIN_DB.start());
    put!(page, get_gain_maximum, set_gain_maximum, *MICROPHONE_GAIN_DB.end());
    let gain = input.and_then(|i| i.microphone_gain);
    put!(page, get_gain_known, set_gain_known, gain.is_some());
    let gain =
        gain.unwrap_or(0).clamp(i64::from(*MICROPHONE_GAIN_DB.start()), i64::from(*MICROPHONE_GAIN_DB.end()));
    put!(page, get_gain, set_gain, gain as i32);
    put!(page, get_phantom_available, set_phantom_available, input.is_some_and(Input::phantom_available));
    put!(page, get_phantom, set_phantom, input.is_some_and(Input::phantom_on));
    if !input.is_some_and(Input::phantom_available) {
        put!(page, get_confirm_phantom, set_confirm_phantom, false);
    }
    let phase = input.and_then(|i| i.phase_flip);
    put!(page, get_phase_known, set_phase_known, phase.is_some());
    put!(page, get_phase, set_phase, phase.unwrap_or(false));
    let mic = input.and_then(|i| i.microphone_type).filter(|t| *t >= 0 && preamp);
    put!(page, get_mic_type_known, set_mic_type_known, mic.is_some());
    put!(page, get_mic_type, set_mic_type, mic.unwrap_or(0) as i32);
    let input_type = match input.and_then(|i| i.input_type) {
        None => "Not reported".to_string(),
        Some(inputs::NOT_APPLICABLE) => "No preamp".to_string(),
        Some(code) if code == i64::from(inputs::INPUT_TYPE_MICROPHONE) => format!("Microphone (code {code})"),
        Some(code) => format!("Code {code}, meaning unverified"),
    };
    put!(page, get_input_type, set_input_type, text(input_type));
    let raw = |v: Option<i64>| text(v.map_or_else(|| "n/a".to_string(), |v| v.to_string()));
    put!(page, get_digital_gain, set_digital_gain, raw(input.and_then(|i| i.digital_gain)));
    put!(page, get_instrument_gain, set_instrument_gain, raw(input.and_then(|i| i.instrument_gain)));
}

fn render_processing(page: &ChannelsPage<'_>, tree: &Node, node: Option<&Node>) {
    let flag = |name: &str| {
        let p = processing::param(name)?;
        node.and_then(|n| p.read(n)).map(ParamValue::as_bool)
    };
    let bypass = flag("channelBypassProcessing");
    let advanced = flag("channelAdvancedProcessing");
    put!(page, get_processing_known, set_processing_known, bypass.is_some() || advanced.is_some());
    let bypass = bypass.unwrap_or(false);
    let advanced = advanced.unwrap_or(false);
    put!(page, get_bypass, set_bypass, bypass);
    put!(page, get_advanced, set_advanced, advanced);
    put!(page, get_mode_hint, set_mode_hint, text(if bypass { "processing bypassed" } else { "" }));

    let current = node.and_then(|n| n.prop("channelCurrentFxPreset")?.as_i64());
    let entries = preset_entries(tree, current);
    let mut presets = vec![text("None")];
    presets.extend(entries.iter().map(|(_, name)| text(name.as_str())));
    put_rows!(page, get_presets, set_presets, presets);
    let preset_index = match current {
        None => -1,
        Some(i) if i < 0 => 0,
        Some(i) => entries.iter().position(|(idx, _)| *idx == i).map_or(-1, |p| p as i32 + 1),
    };
    put!(page, get_preset_index, set_preset_index, preset_index);
    put!(page, get_preset_hint, set_preset_hint, text("effect on values unverified"));

    let master = processing::master_path(tree).and_then(|p| tree.at(&p));
    let mut sections = Vec::new();
    let mut params = Vec::new();
    for section in Section::ALL.into_iter().filter(|s| *s != Section::General) {
        let source = if section.scope() == Scope::Master { master } else { node };
        let first = params.len() as i32;
        params.extend(processing::section_params(section).map(|p| param_row(p, source)));
        let (active, note) = match section.mode() {
            Mode::General => (true, ""),
            Mode::Master => (true, "Master output, shared by all channels"),
            Mode::Simple if bypass => (false, "Simple mode, bypassed"),
            Mode::Simple => (!advanced, if advanced { "Simple mode, inactive" } else { "Simple mode" }),
            Mode::Advanced if bypass => (false, "Advanced mode, bypassed"),
            Mode::Advanced => (advanced, if advanced { "Advanced mode" } else { "Advanced mode, inactive" }),
        };
        sections.push(ChannelSection {
            title: section.label().into(),
            note: note.into(),
            first,
            count: params.len() as i32 - first,
            active,
        });
    }
    put_rows!(page, get_sections, set_sections, sections);
    put_rows!(page, get_params, set_params, params);
}

fn param_row(param: &Param, node: Option<&Node>) -> ChannelParam {
    let read = node.and_then(|n| param.read(n)).map(|v| param.coerce(v));
    let present = read.is_some();
    let value = read.or_else(|| param.default_value()).unwrap_or(ParamValue::Float(param.min));
    let raw = value.as_f64();
    let is_bool = param.kind == Kind::Bool;
    let shown = if !present {
        "not reported".to_string()
    } else if is_bool {
        if value.as_bool() { "On" } else { "Off" }.to_string()
    } else {
        format_value(param, raw)
    };
    let hint = if is_bool || param.verified {
        ""
    } else if !param.has_display() {
        "raw, unverified"
    } else {
        match param.confidence {
            Confidence::High => "unverified",
            Confidence::Medium => "estimate, unverified",
            Confidence::Low | Confidence::None => "guess, unverified",
        }
    };
    ChannelParam {
        name: param.name.into(),
        label: param_label(param.name).into(),
        is_bool,
        on: value.as_bool(),
        raw: raw as f32,
        minimum: param.min as f32,
        maximum: param.max as f32,
        value: shown.into(),
        hint: hint.into(),
        present,
    }
}

/// Display text of a raw value: converted with its unit when the curve is known, raw otherwise.
pub fn format_value(param: &Param, raw: f64) -> String {
    let Some(d) = param.to_display(raw) else { return format!("{raw:.3}") };
    match param.unit {
        Unit::Ratio => format!("{d:.1}:1"),
        Unit::Db => format!("{d:+.1} dB"),
        Unit::DbPerOctave => format!("{d:.0} dB/oct"),
        Unit::Hz => format!("{d:.0} Hz"),
        Unit::Ms => format!("{d:.0} ms"),
        Unit::Percent => format!("{d:.0}%"),
        Unit::None if param.kind == Kind::Int => format!("{d:.0}"),
        Unit::None => format!("{d:.2}"),
        Unit::Unknown => format!("{raw:.3}"),
    }
}

/// Human label of a processing property.
pub fn param_label(name: &str) -> String {
    let fixed = match name {
        "channelPanOn" => "Pan",
        "channelPan" => "Position",
        "channelPanL" => "Left",
        "channelPanR" => "Right",
        "hpfHigherOn" => "Higher range",
        "hpfLowerOn" => "Lower range",
        "eqLowOn" => "Low band",
        "eqMidOn" => "Mid band",
        "eqHighOn" => "High band",
        "eqLowShelf" => "Low frequency",
        "eqMidBell" => "Mid frequency",
        "eqHighBell" => "High frequency",
        "eqLowQ" => "Low Q",
        "eqMidQ" => "Mid Q",
        "eqHighQ" => "High Q",
        "aphexBBTune" => "Big Bottom tune",
        "aphexBBDrive" => "Big Bottom drive",
        "aphexAETune" => "Aural Exciter tune",
        "aphexAEMix" => "Aural Exciter mix",
        "compressorGain" => "Make-up gain",
        "masterDelaySeconds" => "Delay",
        _ => "",
    };
    if !fixed.is_empty() {
        return fixed.to_string();
    }
    let rest = [
        "masterCompellor",
        "masterDelay",
        "noiseGate",
        "deesser",
        "compressor",
        "channel",
        "hpf",
        "eq",
        "aphex",
    ]
    .iter()
    .find_map(|prefix| name.strip_prefix(prefix))
    .unwrap_or(name);
    if rest == "On" {
        return "Enabled".to_string();
    }
    let mut words = String::new();
    for (i, c) in rest.chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            words.push(' ');
            words.extend(c.to_lowercase());
        } else {
            words.push(c);
        }
    }
    let mut chars = words.chars();
    chars.next().map(|f| f.to_uppercase().chain(chars).collect()).unwrap_or_default()
}
