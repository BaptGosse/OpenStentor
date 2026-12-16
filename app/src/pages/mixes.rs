use std::cell::RefCell;
use std::rc::Rc;

use opencaster_device::inputs::{self, NO_SOURCE};
use opencaster_device::layout::Layout;
use opencaster_device::mixes::{self, Mixes, OutputSwitch};
use opencaster_device::processing;
use opencaster_protocol::{Change, Node, Value};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::{
    AppWindow, MixCellView, MixHeadphone, MixInfoRow, MixOutputColumn, MixPreset, MixSourceRow, MixesPage,
};

const NEUTRAL: u32 = 0xff6e_6e6e;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    source: i64,
    name: String,
    detail: String,
    colour: u32,
    cells: Vec<MixCellView>,
}

#[derive(Clone, Debug, PartialEq)]
struct View {
    show_all: bool,
    mixes: Mixes,
    rows: Vec<Row>,
    headphone_counts: Vec<i32>,
    master: Option<Vec<(String, String)>>,
}

thread_local! {
    static LAST: RefCell<Option<View>> = const { RefCell::new(None) };
}

fn color(argb: u32) -> Color {
    Color::from_argb_u8((argb >> 24) as u8, (argb >> 16) as u8, (argb >> 8) as u8, argb as u8)
}

fn on_off(v: Option<bool>) -> String {
    match v {
        Some(true) => "on".into(),
        Some(false) => "off".into(),
        None => "–".into(),
    }
}

fn raw(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_else(|| "–".into())
}

fn percent(v: f64) -> String {
    format!("{}%", (v * 100.0).round())
}

fn fader_name(index: usize, physical: usize) -> String {
    if index < physical {
        format!("Fader {}", index + 1)
    } else {
        format!("Virtual {}", index - physical + 1)
    }
}

fn cell_view(cell: Option<&mixes::MixCell>) -> MixCellView {
    match cell {
        Some(c) => MixCellView {
            level: c.position(),
            audible: c.audible(),
            off: c.silent(),
            muted: c.muted,
            disabled: c.disabled(),
            linked: c.linked(),
            present: c.value.is_some(),
        },
        None => MixCellView::default(),
    }
}

fn rows(tree: &Node, m: &Mixes, show_all: bool) -> Vec<Row> {
    let physical = Layout::of(tree).physical_faders;
    let outputs = m.matrix.first().map(|s| s.cells.len()).unwrap_or(0);
    let mut faders: Vec<(i64, usize)> = Vec::new();
    for (index, (_, channel)) in tree.children_named("CHANNEL").enumerate() {
        let source = channel.prop("channelInputSource").and_then(Value::as_i64).unwrap_or(NO_SOURCE);
        if source != NO_SOURCE {
            faders.push((source, index));
        }
    }
    let order: Vec<i64> = if show_all || faders.is_empty() {
        m.matrix.iter().map(|s| s.source).collect()
    } else {
        let mut seen = Vec::new();
        for (source, _) in &faders {
            if !seen.contains(source) {
                seen.push(*source);
            }
        }
        seen
    };
    order
        .into_iter()
        .map(|source| {
            let input = inputs::input(tree, source);
            let name = input.as_ref().map(|i| i.label()).unwrap_or_else(|| inputs::source_label(source)).text;
            let on: Vec<String> =
                faders.iter().filter(|(s, _)| *s == source).map(|(_, f)| fader_name(*f, physical)).collect();
            let detail = if on.is_empty() { "Not on a fader".to_owned() } else { on.join(", ") };
            let block = m.matrix.iter().find(|s| s.source == source);
            Row {
                source,
                name,
                detail,
                colour: input.and_then(|i| i.colour).unwrap_or(NEUTRAL),
                cells: (0..outputs).map(|o| cell_view(block.and_then(|b| b.cells.get(o)))).collect(),
            }
        })
        .collect()
}

fn master(tree: &Node) -> Option<Vec<(String, String)>> {
    let path = processing::master_path(tree)?;
    let node = tree.at(&path)?;
    let p = processing::read_master(node);
    let show = |name: &str, raw: f64| {
        processing::param(name).map_or_else(|| percent(raw), |param| param.format(raw))
    };
    let delay = show("masterDelaySeconds", p.delay_seconds);
    Some(vec![
        ("Compellor".into(), on_off(Some(p.compellor.on))),
        ("Threshold".into(), show("masterCompellorThreshold", p.compellor.threshold)),
        ("Attack".into(), show("masterCompellorAttack", p.compellor.attack)),
        ("Release".into(), show("masterCompellorRelease", p.compellor.release)),
        ("Gain".into(), show("masterCompellorGain", p.compellor.gain)),
        ("Output delay".into(), if p.delay_on { delay } else { "off".into() }),
    ])
}

fn view(tree: &Node, show_all: bool) -> View {
    let m = mixes::read(tree);
    let rows = rows(tree, &m, show_all);
    let headphone_counts = (0..m.headphones.len())
        .map(|i| m.matrix.iter().filter(|s| s.cells.get(1 + i).is_some_and(|c| c.audible())).count() as i32)
        .collect();
    View { show_all, rows, headphone_counts, master: master(tree), mixes: m }
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn update<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if let Some(m) = current.as_any().downcast_ref::<VecModel<T>>()
        && m.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if m.row_data(i).as_ref() != Some(&row) {
                m.set_row_data(i, row);
            }
        }
        return None;
    }
    Some(model(rows))
}

fn info_rows(rows: Vec<(String, String)>) -> ModelRc<MixInfoRow> {
    model(
        rows.into_iter()
            .map(|(label, value)| MixInfoRow { label: label.into(), value: value.into() })
            .collect(),
    )
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    let g = ui.global::<MixesPage>();
    let next = view(tree, g.get_show_all_sources());
    let unchanged = LAST.with(|last| last.borrow().as_ref() == Some(&next));
    if unchanged {
        return;
    }
    let m = &next.mixes;
    g.set_has_data(true);

    let outputs = m.matrix.first().map(|s| s.cells.len()).unwrap_or(0);
    g.set_has_matrix(outputs > 0);
    g.set_source_count(m.matrix.len() as i32);
    let columns: Vec<MixOutputColumn> = (0..outputs)
        .map(|i| {
            let info = mixes::output_info(i);
            let minus = m.mix_minuses.get(i);
            MixOutputColumn {
                name: info.name.into(),
                short: info.short.into(),
                certain: info.certainty.is_established(),
                mix_minus: minus.is_some_and(|x| x.is_mix_minus()),
                mix_minus_known: minus.is_some(),
            }
        })
        .collect();
    if let Some(fresh) = update(g.get_outputs(), columns) {
        g.set_outputs(fresh);
    }

    let same_shape = LAST.with(|last| {
        last.borrow().as_ref().is_some_and(|l| {
            l.rows.len() == next.rows.len()
                && l.rows
                    .iter()
                    .zip(&next.rows)
                    .all(|(a, b)| a.source == b.source && a.cells.len() == b.cells.len())
        })
    });
    let current = g.get_rows();
    if same_shape && current.row_count() == next.rows.len() {
        for (i, row) in next.rows.iter().enumerate() {
            let Some(shown) = current.row_data(i) else { continue };
            if let Some(fresh) = update(shown.cells.clone(), row.cells.clone()) {
                current.set_row_data(i, MixSourceRow { cells: fresh, ..shown.clone() });
            }
            if shown.name.as_str() != row.name
                || shown.detail.as_str() != row.detail
                || shown.colour != color(row.colour)
            {
                let mut changed = current.row_data(i).unwrap_or(shown);
                changed.name = row.name.as_str().into();
                changed.detail = row.detail.as_str().into();
                changed.colour = color(row.colour);
                current.set_row_data(i, changed);
            }
        }
    } else {
        g.set_rows(model(
            next.rows
                .iter()
                .map(|r| MixSourceRow {
                    source: r.source as i32,
                    name: r.name.as_str().into(),
                    detail: r.detail.as_str().into(),
                    colour: color(r.colour),
                    cells: model(r.cells.clone()),
                })
                .collect(),
        ));
    }

    let phones: Vec<MixHeadphone> = m
        .headphones
        .iter()
        .zip(&next.headphone_counts)
        .map(|(h, n)| MixHeadphone {
            name: format!("Headphones {}", h.index + 1).into(),
            colour: color(h.colour.unwrap_or(NEUTRAL)),
            detail: h.kind.map_or("Type not reported", |k| k.label()).into(),
            sources: *n,
            knob: h.knob.map_or(-1.0, |k| k as f32),
        })
        .collect();
    if let Some(fresh) = update(g.get_headphones(), phones) {
        g.set_headphones(fresh);
    }
    g.set_headphones_disabled(m.headphones_disabled == Some(true));

    let o = &m.outputs;
    g.set_has_output(o.path.is_some());
    g.set_monitor_level(o.monitor.level.map(|l| format!("{} (knob)", percent(l))).unwrap_or_default().into());
    g.set_monitor_muted(o.monitor.muted == Some(true));
    g.set_monitor_auto_mute(o.monitor.auto_mute == Some(true));
    g.set_monitor_auto_mute_active(o.monitor.auto_mute_active == Some(true));
    g.set_monitor_fixed(o.monitor.fixed == Some(true));
    g.set_bluetooth_level(o.bluetooth.level.unwrap_or(0.0) as f32);
    g.set_bluetooth_muted(o.bluetooth.muted == Some(true));
    g.set_bluetooth_auto_mute(o.bluetooth.auto_mute == Some(true));
    g.set_bluetooth_auto_mute_active(o.bluetooth.auto_mute_active == Some(true));
    let output_rows = if o.path.is_some() {
        vec![
            ("USB multitrack mode".into(), o.multitrack.map_or("n/a".into(), |m| m.label().to_string())),
            ("Multitrack processing bypass".into(), on_off(o.multitrack_bypass)),
            ("Solo heard before the fader".into(), on_off(o.prefader)),
            (
                "Recording multitrack mode".into(),
                o.recording_multitrack.map_or("n/a".into(), |m| m.label().to_string()),
            ),
            ("Recording compression".into(), raw(o.recording_compression_quality)),
            ("Recording processing bypass".into(), on_off(o.recording_processing_bypass)),
        ]
    } else {
        Vec::new()
    };
    g.set_output_rows(info_rows(output_rows));

    g.set_has_master(next.master.is_some());
    g.set_master_rows(info_rows(next.master.clone().unwrap_or_default()));

    g.set_has_ducker(m.ducker_depth.is_some());
    g.set_ducker_depth(m.ducker_depth.unwrap_or(0.0) as f32);
    g.set_has_emergency_mute(m.emergency_mute.is_some());
    g.set_emergency_mute(m.emergency_mute == Some(true));

    let sx = &m.streamer_x;
    let presets: Vec<MixPreset> = sx
        .presets
        .iter()
        .map(|p| MixPreset {
            index: p.index as i32,
            name: SharedString::from(p.name.as_str()),
            created: p.created,
            active: sx.active_preset == Some(p.index as i64),
        })
        .collect();
    if let Some(fresh) = update(g.get_presets(), presets) {
        g.set_presets(fresh);
    }
    let active = sx
        .active_preset
        .and_then(|a| sx.presets.iter().find(|p| p.index as i64 == a && p.created))
        .map(|p| format!("Active: {}", p.name))
        .unwrap_or_else(|| "No preset active".into());
    let summary = if sx.levels.is_empty() {
        active
    } else {
        format!("{active} · {} source send levels (read-only)", sx.levels.len())
    };
    g.set_streamer_summary(if sx.presets.is_empty() && sx.levels.is_empty() {
        "".into()
    } else {
        summary.into()
    });
    let rc = &m.rc_sync;
    let sync = if rc.blocks.is_empty() {
        String::new()
    } else {
        format!(
            "Console sync mirror: {} sources × {} outputs, {} with mix-minus, state {}.",
            rc.blocks.len(),
            rc.mix_minuses.len(),
            rc.mix_minuses.iter().filter(|x| x.is_mix_minus()).count(),
            raw(rc.state)
        )
    };
    g.set_sync_summary(sync.into());

    LAST.with(|last| *last.borrow_mut() = Some(next));
}

fn send(edit: &Editor, f: impl FnOnce(&Node) -> Option<Change> + Send + 'static) {
    edit(Box::new(move |tree| f(tree).into_iter().collect()));
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let g = ui.global::<MixesPage>();
    let e = edit.clone();
    g.on_cell_clicked(move |source, output| {
        if let Ok(output) = usize::try_from(output) {
            send(&e, move |tree| mixes::mix_mute_toggle(tree, i64::from(source), output));
        }
    });
    let e = edit.clone();
    g.on_mix_minus_clicked(move |output| {
        if let Ok(output) = usize::try_from(output) {
            send(&e, move |tree| mixes::mix_minus_toggle(tree, output));
        }
    });
    let toggle = |switch: OutputSwitch| {
        let e = edit.clone();
        move || send(&e, move |tree| mixes::output_switch_toggle(tree, switch))
    };
    g.on_monitor_mute_clicked(toggle(OutputSwitch::MonitorMute));
    g.on_monitor_auto_mute_clicked(toggle(OutputSwitch::MonitorAutoMute));
    g.on_bluetooth_mute_clicked(toggle(OutputSwitch::BluetoothMute));
    g.on_bluetooth_auto_mute_clicked(toggle(OutputSwitch::BluetoothAutoMute));
    let e = edit.clone();
    g.on_bluetooth_level_changed(move |level| {
        send(&e, move |tree| mixes::bluetooth_level_write(tree, f64::from(level)));
    });
    let e = edit.clone();
    g.on_ducker_depth_changed(move |db| {
        send(&e, move |tree| mixes::ducker_depth_write(tree, f64::from(db)));
    });
    g.on_preset_selected(move |index| {
        if let Ok(index) = usize::try_from(index) {
            send(&edit, move |tree| mixes::streamer_preset_write(tree, index));
        }
    });
}
