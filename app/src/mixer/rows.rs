//! The lines of a page of a mixer that is described by rows, whatever its family. A line is told by
//! its `key`, such as `volume.Music` or `gate.threshold`; what is done on it comes back as a [`Change`].

use slint::{Model as _, ModelRc, SharedString, VecModel};

use crate::SettingRow;

/// How a line is drawn.
pub const HEADING: i32 = 0;
pub const SLIDER: i32 = 1;
pub const CHOICE: i32 = 2;
pub const SWITCH: i32 = 3;
pub const SEGMENTS: i32 = 4;
/// Keys of a sample: what it holds, then play and stop.
pub const SAMPLE: i32 = 5;
/// A list and the key that loads the choice.
pub const LOAD: i32 = 6;
pub const KEY: i32 = 7;
/// A name to type and the key that saves under it.
pub const SAVE_AS: i32 = 8;

/// What was done on a line.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Moved(f32),
    Chosen(usize),
    Switched(bool),
    /// The first or the second key of a line.
    Pressed(usize),
    Named(String),
}

pub fn row(kind: i32, key: impl Into<SharedString>, label: impl Into<SharedString>) -> SettingRow {
    SettingRow { kind, key: key.into(), label: label.into(), current: -1, ..Default::default() }
}

pub fn heading(label: String) -> SettingRow {
    row(HEADING, "", label)
}

pub fn slider(
    key: impl Into<SharedString>,
    label: String,
    value: f32,
    range: (f32, f32),
    unit: &str,
) -> SettingRow {
    SettingRow {
        value,
        minimum: range.0,
        maximum: range.1,
        step: 1.0,
        unit: unit.into(),
        ..row(SLIDER, key, label)
    }
}

pub fn list(
    kind: i32,
    key: impl Into<SharedString>,
    label: String,
    choices: Vec<String>,
    current: Option<usize>,
) -> SettingRow {
    SettingRow {
        choices: ModelRc::new(VecModel::from(
            choices.into_iter().map(SharedString::from).collect::<Vec<_>>(),
        )),
        current: current.and_then(|i| i32::try_from(i).ok()).unwrap_or(-1),
        ..row(kind, key, label)
    }
}

pub fn switch(key: impl Into<SharedString>, label: String, checked: bool) -> SettingRow {
    SettingRow { checked, ..row(SWITCH, key, label) }
}

pub fn advanced(row: SettingRow) -> SettingRow {
    SettingRow { advanced: true, ..row }
}

pub fn position<T: PartialEq>(all: &[T], value: T) -> Option<usize> {
    all.iter().position(|v| *v == value)
}

/// Keeps the lines that did not change, so that an open list stays open.
pub fn sync(model: &VecModel<SettingRow>, rows: Vec<SettingRow>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (i, mut new) in rows.into_iter().enumerate() {
        let Some(old) = model.row_data(i) else { continue };
        if old.choices.iter().eq(new.choices.iter()) {
            new.choices = old.choices.clone();
        }
        if old != new {
            model.set_row_data(i, new);
        }
    }
}
