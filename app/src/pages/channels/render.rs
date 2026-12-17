//! Puts the state of the selected channel on the page.

use openstentor_i18n::{self as i18n, tr, tr_noop};
use std::rc::Rc;

use openstentor_device::advice::{self, Finding, Observation, Severity};
use openstentor_device::inputs::{
    self, GainStage, Input, MicrophoneFamily, MicrophoneType, Source, SourceKind,
};
use openstentor_device::layout::Layout;
use openstentor_device::level;
use openstentor_device::processing::{self, Kind, Param, ParamValue, Scope, Section};
use openstentor_device::wireless::{self, Presence};
use openstentor_protocol::{Node, Value};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::plots::{self, Plot};
use openstentor_device::channel_state::Values;

use super::{AppWindow, ChannelsPage};
use crate::{
    ChannelFinding, ChannelParam, ChannelPlot, ChannelProcessor, ChannelTab, CurveMark, CurvePoint, OwnPreset,
};

/// Colours offered first, with their names.
pub const PALETTE: [(u32, &str); 11] = [
    (0xffd4_3580, tr_noop!("Pink")),
    (0xffff_e600, tr_noop!("Yellow")),
    (0xff00_c0e0, tr_noop!("Cyan")),
    (0xfffd_ba0e, tr_noop!("Amber")),
    (0xffdd_1919, tr_noop!("Red")),
    (0xff70_00ff, tr_noop!("Violet")),
    (0xff00_47ff, tr_noop!("Blue")),
    (0xff00_cbf8, tr_noop!("Sky blue")),
    (0xffff_b800, tr_noop!("Orange")),
    (0xffff_00e5, tr_noop!("Magenta")),
    (0xffff_ffff, tr_noop!("White")),
];

/// Signal chain in the order of the console, then pan and the shared compellor.
pub const CHAIN: [Section; 8] = [
    Section::Hpf,
    Section::NoiseGate,
    Section::DeEsser,
    Section::Compressor,
    Section::Eq,
    Section::Aphex,
    Section::Pan,
    Section::Compellor,
];

pub const EFFECTS: [Section; 6] = [
    Section::Reverb,
    Section::Echo,
    Section::PitchShift,
    Section::Distortion,
    Section::Robot,
    Section::VoiceDisguise,
];

/// The three bands of the EQ: frequency, gain and width properties, and the band's own range.
pub const BANDS: [(&str, &str, &str, &str); 3] = [
    ("eqLowOn", "eqLowShelf", "eqLowGain", "eqLowQ"),
    ("eqMidOn", "eqMidBell", "eqMidGain", "eqMidQ"),
    ("eqHighOn", "eqHighBell", "eqHighGain", "eqHighQ"),
];

const BAND_LABELS: [&str; 3] = ["L", "M", "H"];
const BAND_NAMES: [&str; 3] = [tr_noop!("Low band"), tr_noop!("Mid band"), tr_noop!("High band")];

pub fn section_id(section: Section) -> i32 {
    Section::ALL.iter().position(|s| *s == section).map_or(-1, |p| p as i32)
}

pub fn section_by_id(id: i32) -> Option<Section> {
    usize::try_from(id).ok().and_then(|i| Section::ALL.get(i).copied())
}

fn colour(argb: u32) -> Color {
    Color::from_argb_encoded(argb)
}

pub fn sync<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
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

pub fn sorted_inputs(tree: &Node) -> Vec<Input> {
    let mut all = inputs::inputs(tree);
    all.sort_by_key(|i| i.id);
    all.dedup_by_key(|i| i.id);
    all
}

/// Label of channel `index` on a Pro II (six sliders and three virtual faders).
pub fn channel_label_for(index: usize, physical: usize) -> String {
    if (physical..physical + 5).contains(&index) && index < 9 {
        format!("V{}", index - physical + 1)
    } else {
        format!("{}", index + 1)
    }
}

/// The sources a channel can be given, in the order of the page's list after "None": the ones
/// the console has, without stereo pairs (those are made with the link button) unless the
/// channel plays one.
pub fn source_choices(tree: &Node, channel: usize) -> Vec<i64> {
    let layout = Layout::of(tree);
    let current = inputs::channel_source(tree, channel);
    sorted_inputs(tree)
        .into_iter()
        .filter(|i| {
            let source = i.source();
            source.exists_on(&layout) && (source.kind() != SourceKind::Stereo || Some(i.id) == current)
        })
        .map(|i| i.id)
        .collect()
}

pub fn source_name(tree: &Node, id: i64) -> String {
    Source::from_id(id).shown_on(&Layout::of(tree))
}

pub fn kind_index(kind: SourceKind) -> i32 {
    match kind {
        SourceKind::None => 0,
        SourceKind::Microphone => 1,
        SourceKind::Stereo => 2,
        SourceKind::Usb => 3,
        SourceKind::Bluetooth => 4,
        SourceKind::Pads => 5,
        SourceKind::Virtual => 6,
        SourceKind::Call => 7,
        SourceKind::Wireless => 8,
        SourceKind::Video => 9,
        SourceKind::Unknown => 10,
    }
}

fn channel_node(tree: &Node, channel: usize) -> Option<&Node> {
    tree.children_named("CHANNEL").nth(channel).map(|(_, n)| n)
}

fn fraction(db: f64) -> f32 {
    (((db + 60.0) / 60.0).clamp(0.0, 1.0)) as f32
}

pub fn render(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<ChannelsPage>();
    let layout = Layout::of(tree);
    let physical = layout.physical_faders;
    let channels: Vec<&Node> = tree.children_named("CHANNEL").map(|(_, n)| n).collect();
    let all = sorted_inputs(tree);
    let names = crate::channel_names::of(ui).get();

    let tabs: Vec<ChannelTab> = channels
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let source =
                node.prop("channelInputSource").and_then(Value::as_i64).filter(|s| *s != inputs::NO_SOURCE);
            let input = source.and_then(|id| all.iter().find(|x| x.id == id));
            let name = match source {
                None => tr!("No source"),
                Some(_) => names.shown(tree, &layout, i),
            };
            let argb = input.and_then(|x| x.colour);
            ChannelTab {
                label: channel_label_for(i, physical).into(),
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

    let source = inputs::channel_source(tree, selected).filter(|_| node.is_some());
    let input = source.and_then(|id| all.iter().find(|i| i.id == id));
    let title = match source {
        Some(_) => names.shown(tree, &layout, selected),
        None if node.is_some() => tr!("Channel {label}", label = channel_label_for(selected, physical)),
        None => String::new(),
    };
    put!(page, get_title, set_title, text(title));
    put!(page, get_title_given, set_title_given, source.is_some() && names.name(tree, selected).is_some());
    put!(page, get_can_rename, set_can_rename, source.is_some());
    put!(
        page,
        get_source_name,
        set_source_name,
        text(source.map(|id| Source::from_id(id).shown_on(&layout)).unwrap_or_default())
    );
    put!(
        page,
        get_source_kind,
        set_source_kind,
        source.map_or(0, |id| kind_index(Source::from_id(id).kind()))
    );

    let ids = source_choices(tree, selected);
    let mut sources = vec![text(tr!("None"))];
    for id in &ids {
        let user =
            (0..channels.len()).find(|c| *c != selected && inputs::channel_source(tree, *c) == Some(*id));
        let name = source_name(tree, *id);
        sources.push(text(match user {
            Some(c) => tr!("{name} (channel {label})", name = name, label = channel_label_for(c, physical)),
            None => name,
        }));
    }
    put_rows!(page, get_sources, set_sources, sources);
    let source_index = match source {
        None => 0,
        Some(id) => ids.iter().position(|i| *i == id).map_or(-1, |p| p as i32 + 1),
    };
    put!(page, get_source_index, set_source_index, source_index);

    render_input(&page, tree, selected, input, &all);
    render_processing(ui, &page, tree, selected, node, input);
    render_chrome(ui, &page);
    render_findings(ui, &page, tree, selected);
}

/// The colours of the page's palette: the usual ones, then those already used.
pub fn palette(all: &[Input]) -> Vec<(u32, String)> {
    let mut palette: Vec<(u32, String)> = PALETTE.iter().map(|(c, n)| (*c, i18n::t(n))).collect();
    for c in all.iter().filter_map(|i| i.colour) {
        if !palette.iter().any(|(p, _)| *p == c) && palette.len() < 16 {
            palette.push((c, tr!("Colour {number}", number = palette.len() + 1)));
        }
    }
    palette
}

fn render_input(page: &ChannelsPage<'_>, tree: &Node, channel: usize, input: Option<&Input>, all: &[Input]) {
    put!(page, get_has_input, set_has_input, input.is_some());
    let layout = Layout::of(tree);
    let physical = layout.physical_faders;

    let offer = inputs::pair_offer(tree, channel);
    let split = input.is_some_and(|i| matches!(i.source(), Source::Pair(_)));
    put!(page, get_pair_offer, set_pair_offer, offer.is_some() && input.is_some());
    put!(page, get_pair_split, set_pair_split, split);
    let (pair_text, pair_detail) = match (offer, input.map(Input::source)) {
        (Some(o), _) => (
            tr!("Link inputs {first} and {second} as a stereo pair", first = o.first, second = o.first + 1),
            if o.displaces_neighbour {
                tr!(
                    "Input {input} leaves channel {channel} and plays here.",
                    input = o.first + 1,
                    channel = channel_label_for(channel + 1, physical)
                )
            } else {
                String::new()
            },
        ),
        (None, Some(Source::Pair(n))) => (
            tr!("Split into inputs {first} and {second}", first = n, second = n + 1),
            tr!(
                "Input {input} goes to channel {channel} if it is free.",
                input = n + 1,
                channel = channel_label_for(channel + 1, physical)
            ),
        ),
        _ => (String::new(), String::new()),
    };
    put!(page, get_pair_text, set_pair_text, text(pair_text));
    put!(page, get_pair_detail, set_pair_detail, text(pair_detail));

    let argb = input.and_then(|i| i.colour);
    put!(page, get_has_colour, set_has_colour, argb.is_some());
    put!(page, get_colour, set_colour, argb.map(colour).unwrap_or_default());
    put!(page, get_colour_hex, set_colour_hex, text(argb.map(inputs::format_colour).unwrap_or_default()));
    let palette = palette(all);
    let current = argb.and_then(|c| palette.iter().position(|(p, _)| *p == c)).map_or(-1, |p| p as i32);
    put!(page, get_palette_current, set_palette_current, current);
    put_rows!(page, get_palette, set_palette, palette.iter().map(|(c, _)| colour(*c)).collect::<Vec<_>>());
    put_rows!(
        page,
        get_palette_names,
        set_palette_names,
        palette.iter().map(|(_, n)| text(n.as_str())).collect::<Vec<_>>()
    );

    let preamp = input.is_some_and(Input::has_preamp);
    put!(page, get_has_preamp, set_has_preamp, preamp);
    let mic = input.and_then(|i| i.microphone_type).filter(|t| preamp && t.is_offered());
    put!(page, get_model_known, set_model_known, mic.is_some());
    let models: Vec<SharedString> = MicrophoneType::OFFERED.iter().map(|t| text(t.model_shown())).collect();
    put_rows!(page, get_models, set_models, models);
    let model_index =
        mic.and_then(|t| MicrophoneType::OFFERED.iter().position(|o| *o == t)).map_or(-1, |p| p as i32);
    put!(page, get_model_index, set_model_index, model_index);
    let hint = match mic.map(MicrophoneType::family) {
        Some(MicrophoneFamily::Dynamic) => tr!("Dynamic"),
        Some(MicrophoneFamily::Condenser) => tr!("Condenser"),
        _ => String::new(),
    };
    put!(page, get_model_hint, set_model_hint, text(hint));

    let stage = input.and_then(Input::gain_stage);
    let value = input.and_then(Input::gain);
    put!(page, get_gain_known, set_gain_known, stage.is_some() && value.is_some());
    let range = stage.map_or(0..=76, GainStage::range);
    put!(page, get_gain_minimum, set_gain_minimum, *range.start());
    put!(page, get_gain_maximum, set_gain_maximum, *range.end());
    let shown = value.unwrap_or(0).clamp(i64::from(*range.start()), i64::from(*range.end()));
    put!(page, get_gain, set_gain, shown as i32);
    put!(
        page,
        get_gain_label,
        set_gain_label,
        text(stage.map_or_else(|| tr!("Gain"), |s| i18n::t(s.label())))
    );
    put!(page, get_gain_range_known, set_gain_range_known, stage.is_none_or(GainStage::range_known));
    let stage_name = stage.map_or_else(String::new, |s| {
        let name = match s {
            GainStage::Microphone => tr!("Microphone preamp"),
            GainStage::Instrument => tr!("Instrument input"),
            GainStage::Line => tr!("Line input"),
            GainStage::Digital => tr!("Digital input level"),
        };
        let range = s.range();
        let (from, to) = (range.start(), range.end());
        if s.range_known() && s.certainty().is_established() {
            tr!("{name}, {from} to {to} dB", name = name, from = from, to = to)
        } else {
            tr!("{name}, {from} to {to} dB, to be confirmed", name = name, from = from, to = to)
        }
    });
    put!(page, get_gain_stage, set_gain_stage, text(stage_name));

    put!(page, get_zone_from, set_zone_from, fraction(*advice::TARGET_PEAK_DB.start()));
    put!(page, get_zone_to, set_zone_to, fraction(*advice::TARGET_PEAK_DB.end()));
    put!(
        page,
        get_zone_text,
        set_zone_text,
        text(tr!(
            "Aim for peaks between {from} and {to} dB while you speak.",
            from = i18n::decimal(*advice::TARGET_PEAK_DB.start(), 0),
            to = i18n::decimal(*advice::TARGET_PEAK_DB.end(), 0)
        ))
    );

    let phantom_available = input.is_some_and(Input::phantom_available);
    put!(page, get_phantom_available, set_phantom_available, phantom_available);
    let phantom_on = input.is_some_and(Input::phantom_on);
    put!(page, get_phantom, set_phantom, phantom_on);
    if !phantom_available {
        put!(page, get_confirm_phantom, set_confirm_phantom, false);
    }
    let (advice_text, caution) = match mic {
        Some(t) if t.needs_phantom() && !phantom_on => {
            (tr!("{model} stays silent without 48 V.", model = t.model_shown()), true)
        }
        Some(t) if t.refuses_phantom() && phantom_on => {
            (tr!("{model} does not need 48 V.", model = t.model_shown()), true)
        }
        _ => (tr!("Condenser microphones need it. Ribbon microphones can be damaged by it."), false),
    };
    put!(page, get_phantom_advice, set_phantom_advice, text(advice_text));
    put!(page, get_phantom_caution, set_phantom_caution, caution);

    let phase = input.and_then(|i| i.phase_flip);
    put!(page, get_phase_known, set_phase_known, phase.is_some());
    put!(page, get_phase, set_phase, phase.unwrap_or(false));
    let input_type = match input.and_then(|i| i.signal_path) {
        None => String::new(),
        Some(inputs::SignalPath::Unknown(code)) => tr!("Code {code}", code = code),
        Some(path) => path.shown(),
    };
    put!(page, get_input_type, set_input_type, text(input_type));
    let raw = |v: Option<i64>| text(v.map_or_else(String::new, |v| tr!("{value} dB", value = v)));
    let digital = if stage == Some(GainStage::Digital) || stage == Some(GainStage::Line) {
        None
    } else {
        input.and_then(|i| i.digital_gain)
    };
    let instrument = if stage == Some(GainStage::Instrument) {
        None
    } else {
        input.and_then(|i| i.instrument_gain).filter(|_| preamp)
    };
    put!(page, get_digital_gain, set_digital_gain, raw(digital));
    put!(page, get_instrument_gain, set_instrument_gain, raw(instrument));
    render_wireless(page, tree, channel, input);
}

/// The transmitter a wireless channel plays: whether it is there, and what it says about itself.
fn render_wireless(page: &ChannelsPage<'_>, tree: &Node, channel: usize, input: Option<&Input>) {
    let transmitter = input.and_then(|i| wireless::for_source(tree, i.source()));
    put!(page, get_wireless_known, set_wireless_known, transmitter.is_some());
    let Some(t) = transmitter else {
        put!(page, get_wireless_status, set_wireless_status, text(""));
        put!(page, get_wireless_detail, set_wireless_detail, text(""));
        put!(page, get_wireless_advice, set_wireless_advice, text(""));
        put!(page, get_wireless_raw, set_wireless_raw, text(""));
        return;
    };
    let presence = t.presence();
    put!(
        page,
        get_wireless_state,
        set_wireless_state,
        match presence {
            Presence::Empty => 0,
            Presence::Away => 1,
            Presence::Connected => 2,
        }
    );
    put!(page, get_wireless_status, set_wireless_status, text(presence.shown()));
    let mute = wireless::channel_mute(tree, channel);
    put!(page, get_wireless_detail, set_wireless_detail, text(t.detail(mute)));
    put!(page, get_wireless_low, set_wireless_low, t.battery_low());
    put!(page, get_wireless_advice, set_wireless_advice, text(presence.advice_shown()));
    put!(page, get_wireless_raw, set_wireless_raw, text(t.raw()));
}

/// Display name of a processor.
pub fn title(section: Section) -> String {
    match section {
        Section::Aphex => tr!("Aphex Aural Exciter and Big Bottom"),
        Section::Eq => tr!("EQ"),
        Section::Compellor => tr!("Compellor"),
        other => i18n::t(other.label()),
    }
}

/// Entries of the console's own preset list: `(fxPresetIdx, name)`.
pub fn preset_entries(tree: &Node, current: Option<i64>) -> Vec<(i64, String)> {
    let mut entries: Vec<(i64, String)> =
        (0..3).map(|i| (i, i18n::t(processing::FxPreset::from_code(i).label()))).collect();
    if let Some((_, node)) = tree.find("FXPRESETS") {
        for (_, p) in node.children_named("FXPRESET") {
            let Some(idx) = p.prop("fxPresetIdx").and_then(Value::as_i64).filter(|i| *i >= 3) else {
                continue;
            };
            let name = p
                .prop("fxPresetContents")
                .and_then(Value::as_str)
                .and_then(|c| c.split('|').next())
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map_or_else(|| tr!("User preset {number}", number = idx - 2), str::to_string);
            entries.push((idx, name));
        }
    }
    if let Some(idx) = current.filter(|i| *i >= 3)
        && !entries.iter().any(|(i, _)| *i == idx)
    {
        entries.push((idx, tr!("User preset {number}", number = idx - 2)));
    }
    entries.sort_by_key(|(i, _)| *i);
    entries.dedup_by_key(|(i, _)| *i);
    entries
}

fn stored_step(param: &Param) -> f64 {
    use processing::Curve;
    match param.curve {
        Curve::Steps { step, .. } => step,
        Curve::LinearStep { min, max, step } => step / (max - min),
        Curve::Gain { .. } | Curve::Pan => 0.01,
        _ if matches!(param.name, "channelDepth" | "channelSparkle" | "channelPunch") => 0.01,
        _ if param.unit == processing::Unit::Semitones => 1.0,
        _ => 0.0,
    }
}

/// Human label of a processing property.
pub fn param_label(name: &str) -> String {
    let fixed = match name {
        "channelPanOn" => tr!("Pan"),
        "channelPan" => tr!("Position"),
        "channelPanL" => tr!("Left"),
        "channelPanR" => tr!("Right"),
        "channelDepth" => tr!("Depth"),
        "channelSparkle" => tr!("Sparkle"),
        "channelPunch" => tr!("Punch"),
        "hpfHigherOn" => tr!("Higher range"),
        "hpfLowerOn" => tr!("Lower range"),
        "eqLowOn" => tr!("Low band"),
        "eqMidOn" => tr!("Mid band"),
        "eqHighOn" => tr!("High band"),
        "eqLowShelf" => tr!("Low frequency"),
        "eqMidBell" => tr!("Mid frequency"),
        "eqHighBell" => tr!("High frequency"),
        "eqLowQ" => tr!("Low Q"),
        "eqMidQ" => tr!("Mid Q"),
        "eqHighQ" => tr!("High Q"),
        "aphexBBTune" => tr!("Big Bottom tune"),
        "aphexBBDrive" => tr!("Big Bottom drive"),
        "aphexAETune" => tr!("Exciter tune"),
        "aphexAEMix" => tr!("Exciter mix"),
        "compressorGain" | "deesserGain" | "masterCompellorGain" => tr!("Make-up gain"),
        "masterDelaySeconds" => tr!("Delay"),
        "reverbModel" => tr!("Room size"),
        "reverbLowCut" | "echoLowCut" => tr!("Low cut"),
        "reverbHighCut" | "echoHighCut" => tr!("High cut"),
        "pitchShiftSemitones" => tr!("Pitch"),
        "distortionIntensity" => tr!("Intensity"),
        "robotMix" => tr!("Voice"),
        "robotLevel" => tr!("Level"),
        _ => String::new(),
    };
    if !fixed.is_empty() {
        return fixed;
    }
    let rest = [
        "masterCompellor",
        "masterDelay",
        "noiseGate",
        "deesser",
        "compressor",
        "channel",
        "reverb",
        "echo",
        "hpf",
        "eq",
        "aphex",
    ]
    .iter()
    .find_map(|prefix| name.strip_prefix(prefix))
    .unwrap_or(name);
    if rest == "On" {
        return tr!("Enabled");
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

pub fn param_row(section: Section, param: &Param, node: Option<&Node>) -> ChannelParam {
    let read = node.and_then(|n| param.read(n)).map(|v| param.coerce(v));
    let present = read.is_some();
    let value = read.unwrap_or_else(|| param.default_value());
    let raw = value.as_f64();
    let is_bool = param.kind == Kind::Bool;
    let shown = if !present {
        tr!("not reported")
    } else if is_bool {
        if value.as_bool() { tr!("On") } else { tr!("Off") }
    } else {
        param.format(raw)
    };
    let hint = if param.certainty == openstentor_device::Certainty::Unknown {
        tr!("meaning not known")
    } else {
        String::new()
    };
    ChannelParam {
        name: param.name.into(),
        label: param_label(param.name).into(),
        section: section_id(section),
        is_bool,
        on: value.as_bool(),
        raw: raw as f32,
        minimum: param.min as f32,
        maximum: param.max as f32,
        step: stored_step(param) as f32,
        default_raw: param.default as f32,
        value: shown.into(),
        hint: hint.into(),
        present,
    }
}

fn section_node<'a>(tree: &'a Node, section: Section, channel: usize) -> Option<&'a Node> {
    let path = processing::scope_path(tree, section.scope(), channel)?;
    tree.at(&path)
}

fn visible_params(section: Section, stereo: bool) -> impl Iterator<Item = &'static Param> {
    processing::section_params(section).filter(move |p| match (section, p.name) {
        _ if section.switch() == Some(p.name) => false,
        (Section::Pan, "channelPan") => !stereo,
        (Section::Pan, "channelPanL" | "channelPanR") => stereo,
        _ => true,
    })
}

fn processor(
    tree: &Node,
    section: Section,
    channel: usize,
    stereo: bool,
    clipboard: Option<&Values>,
) -> ChannelProcessor {
    let node = section_node(tree, section, channel);
    let switch = section.switch().and_then(processing::param);
    let on = switch.and_then(|p| node.and_then(|n| p.read(n))).is_none_or(ParamValue::as_bool);
    let present = node.is_some_and(|n| {
        switch.map_or_else(
            || processing::section_params(section).any(|p| p.read(n).is_some()),
            |p| p.read(n).is_some(),
        )
    });
    let params: Vec<&Param> = visible_params(section, stereo).filter(|p| p.kind != Kind::Bool).collect();
    let changed = node.is_some_and(|n| {
        params.iter().any(|p| p.read(n).is_some_and(|v| (v.as_f64() - p.default).abs() > 1e-4))
    });
    let doubtful = processing::section_params(section).any(|p| !p.certainty.is_established());
    let plot = match section {
        Section::Hpf => 1,
        Section::Eq => 2,
        Section::Compressor => 3,
        Section::NoiseGate => 4,
        Section::DeEsser => 5,
        _ => 0,
    };
    let mut notes: Vec<String> = Vec::new();
    if section.scope() == Scope::Master {
        notes.push(tr!("Main output, shared by all channels"));
    }
    if plot != 0 {
        notes.push(tr!("The curve is drawn from the settings, not measured"));
    }
    if doubtful {
        notes.push(tr!("To be confirmed"));
    }
    let names: Vec<&str> = processing::section_params(section).map(|p| p.name).collect();
    ChannelProcessor {
        id: section_id(section),
        title: title(section).into(),
        has_switch: switch.is_some(),
        on,
        present,
        note: notes.join(". ").into(),
        plot,
        pasteable: clipboard.is_some_and(|c| c.iter().any(|(n, _)| names.contains(&n.as_str()))),
        changed,
    }
}

fn plot_to_slint(plot: Plot) -> ChannelPlot {
    let marks = |marks: Vec<plots::Mark>| -> ModelRc<CurveMark> {
        ModelRc::from(Rc::new(VecModel::from(
            marks
                .into_iter()
                .map(|m| CurveMark { at: m.at, text: m.text.into(), strong: m.strong })
                .collect::<Vec<_>>(),
        )))
    };
    ChannelPlot {
        curve: plot.curve.into(),
        area: plot.area.into(),
        reference: plot.reference.into(),
        columns: marks(plot.columns),
        rows: marks(plot.rows),
        threshold: plot.threshold,
        ratio: plot.ratio,
        gain: plot.gain,
        range: plot.range,
        y_from: plot.y_from,
        y_to: plot.y_to,
    }
}

fn plot_equal(a: &ChannelPlot, b: &ChannelPlot) -> bool {
    let marks = |m: &ModelRc<CurveMark>| {
        m.iter().map(|x| (x.at.to_bits(), x.text.to_string(), x.strong)).collect::<Vec<_>>()
    };
    a.curve == b.curve
        && a.area == b.area
        && a.reference == b.reference
        && a.threshold == b.threshold
        && a.ratio == b.ratio
        && a.gain == b.gain
        && a.range == b.range
        && marks(&a.columns) == marks(&b.columns)
        && marks(&a.rows) == marks(&b.rows)
}

fn render_processing(
    ui: &AppWindow,
    page: &ChannelsPage<'_>,
    tree: &Node,
    channel: usize,
    node: Option<&Node>,
    input: Option<&Input>,
) {
    let flag = |name: &str| {
        let p = processing::param(name)?;
        node.and_then(|n| p.read(n)).map(ParamValue::as_bool)
    };
    let bypass = flag("channelBypassProcessing");
    let advanced = flag("channelAdvancedProcessing");
    let known = bypass.is_some() || advanced.is_some();
    let kind = input.map(|i| i.source().kind());
    put!(page, get_has_processing, set_has_processing, input.is_some() && kind != Some(SourceKind::Pads));
    put!(page, get_processing_known, set_processing_known, known);
    let bypass = bypass.unwrap_or(false);
    let (before, clipboard_label, can_paste) = super::with(ui, |s| {
        (s.before == Some(channel), s.clipboard.as_ref().map(|c| c.label.clone()), s.clipboard.is_some())
    });
    put!(page, get_bypass, set_bypass, bypass && !before);
    put!(page, get_before, set_before, before);
    let possible = known && (before || !bypass);
    put!(page, get_before_possible, set_before_possible, possible);
    let tip = if possible {
        tr!(
            "Hold to hear the channel without its processing. A short press keeps it on until the next press."
        )
    } else {
        tr!("Voice processing is off, so you already hear the channel as it is.")
    };
    put!(page, get_before_tip, set_before_tip, text(tip));
    put!(page, get_editor_custom, set_editor_custom, advanced.unwrap_or(false));
    put!(page, get_clipboard_text, set_clipboard_text, text(clipboard_label.unwrap_or_default()));
    put!(page, get_can_paste, set_can_paste, can_paste);

    let current = node.and_then(|n| n.prop("channelCurrentFxPreset")?.as_i64());
    let entries = preset_entries(tree, current);
    put_rows!(
        page,
        get_presets,
        set_presets,
        entries.iter().map(|(_, n)| text(n.as_str())).collect::<Vec<_>>()
    );
    let preset_index =
        current.and_then(|c| entries.iter().position(|(i, _)| *i == c)).map_or(-1, |p| p as i32);
    put!(page, get_preset_index, set_preset_index, preset_index);
    put!(page, get_preset_known, set_preset_known, current.is_some_and(|c| c >= 0));

    let stereo = input.is_some_and(|i| i.source().is_stereo());
    let clipboard = super::with(ui, |s| s.clipboard.as_ref().map(|c| c.values.clone()));
    let mut params: Vec<ChannelParam> = Vec::new();
    for section in std::iter::once(Section::Simple).chain(CHAIN).chain(EFFECTS) {
        let source = section_node(tree, section, channel);
        params.extend(visible_params(section, stereo).map(|p| param_row(section, p, source)));
    }
    super::groups::render(page, &params);
    put_rows!(page, get_params, set_params, params);
    let chain: Vec<ChannelProcessor> =
        CHAIN.iter().map(|s| processor(tree, *s, channel, stereo, clipboard.as_ref())).collect();
    let effects: Vec<ChannelProcessor> =
        EFFECTS.iter().map(|s| processor(tree, *s, channel, stereo, clipboard.as_ref())).collect();
    put_rows!(page, get_processors, set_processors, chain);
    put_rows!(page, get_effects, set_effects, effects);

    let Some(state) = node.map(processing::read_channel) else { return };
    macro_rules! draw {
        ($get:ident, $set:ident, $plot:expr) => {{
            let next = plot_to_slint($plot);
            if !plot_equal(&page.$get(), &next) {
                page.$set(next);
            }
        }};
    }
    draw!(get_hpf_plot, set_hpf_plot, plots::hpf_plot(&state));
    draw!(get_eq_plot, set_eq_plot, plots::eq_plot(&state));
    draw!(get_compressor_plot, set_compressor_plot, plots::compressor_plot(&state));
    draw!(get_gate_plot, set_gate_plot, plots::gate_plot(&state));
    draw!(get_deesser_plot, set_deesser_plot, plots::deesser_plot(&state));
    let points = eq_points(&state);
    put_rows!(page, get_eq_points, set_eq_points, points);
}

fn eq_points(state: &processing::ChannelProcessing) -> Vec<CurvePoint> {
    let band = [&state.eq.low, &state.eq.mid, &state.eq.high];
    (0..3)
        .map(|i| {
            let (_, freq, gain, q) = BANDS[i];
            let shown = |name: &str, raw: f64| processing::param(name).map_or(raw, |p| p.to_display(raw));
            let f = shown(freq, band[i].frequency);
            let g = shown(gain, band[i].gain);
            let q = shown(q, band[i].q);
            CurvePoint {
                x: plots::frequency_to_x(f) as f32,
                y: plots::db_to_y(g, plots::EQ_DB).clamp(0.0, 1.0) as f32,
                label: BAND_LABELS[i].into(),
                value: tr!(
                    "{band}, {frequency} Hz, {gain} dB, Q {q}",
                    band = i18n::t(BAND_NAMES[i]),
                    frequency = i18n::decimal(f, 0),
                    gain = i18n::decimal_signed(g, 1),
                    q = i18n::decimal(q, 1)
                )
                .into(),
                colour: Color::default(),
                enabled: band[i].on,
            }
        })
        .collect()
}

fn render_chrome(ui: &AppWindow, page: &ChannelsPage<'_>) {
    let (can_undo, can_redo, undo, redo, own, message) = super::with(ui, |s| {
        let h = s.history.lock();
        let (u, r) = h.as_ref().map_or((None, None), |h| {
            (h.undo_label().map(str::to_string), h.redo_label().map(str::to_string))
        });
        (
            u.is_some(),
            r.is_some(),
            u.unwrap_or_default(),
            r.unwrap_or_default(),
            s.own.clone(),
            s.message.clone(),
        )
    });
    put!(page, get_can_undo, set_can_undo, can_undo);
    put!(page, get_can_redo, set_can_redo, can_redo);
    put!(
        page,
        get_undo_text,
        set_undo_text,
        text(if can_undo { tr!("Undo: {action}", action = undo) } else { String::new() })
    );
    put!(
        page,
        get_redo_text,
        set_redo_text,
        text(if can_redo { tr!("Redo: {action}", action = redo) } else { String::new() })
    );
    let rows: Vec<OwnPreset> = own
        .iter()
        .map(|e| OwnPreset {
            name: e.name.as_str().into(),
            detail: tr!("{count} settings", count = e.values).into(),
        })
        .collect();
    put_rows!(page, get_own_presets, set_own_presets, rows);
    put!(page, get_own_presets_message, set_own_presets_message, text(message));
}

pub fn observation(ui: &AppWindow, tree: &Node, channel: usize) -> Observation {
    let (clipped, measure) = super::with(ui, |s| {
        (s.clip_until.is_some_and(|t| t > std::time::Instant::now()), s.measures.get(&channel).copied())
    });
    let fader_db =
        crate::view::strips(tree).get(channel).map(|strip| level::position_to_db(f64::from(strip.level)));
    Observation { clipped, measure, fader_db }
}

/// Recomputes the findings of the selected channel and shows them.
pub fn render_findings(ui: &AppWindow, page: &ChannelsPage<'_>, tree: &Node, channel: usize) {
    let found = if tree.children_named("CHANNEL").nth(channel).is_some() {
        advice::diagnose(tree, channel, &observation(ui, tree, channel))
    } else {
        Vec::new()
    };
    let rows: Vec<ChannelFinding> = found
        .iter()
        .map(|f: &Finding| ChannelFinding {
            severity: match f.severity {
                Severity::Problem => 0,
                Severity::Warning => 1,
                Severity::Hint => 2,
            },
            text: f.text.as_str().into(),
            action: match &f.fix {
                Some(advice::Fix::Apply { label, .. }) => label.as_str().into(),
                Some(advice::Fix::MeasureGain) => tr!("Set the gain").into(),
                None => SharedString::default(),
            },
        })
        .collect();
    let mut rows = rows;
    let names = crate::channel_names::of(ui).get();
    if let Some(note) = names.waiting_sentence(tree, &Layout::of(tree), channel) {
        rows.push(ChannelFinding { severity: 2, text: note.into(), action: SharedString::default() });
    }
    super::with_mut(ui, |s| s.findings = found);
    put_rows!(page, get_findings, set_findings, rows);
}

pub fn node_of(tree: &Node, channel: usize) -> Option<&Node> {
    channel_node(tree, channel)
}
