//! The threshold handle that slides along the curve of the gate, the de-esser and the compressor.

use openstentor_device::processing::{self, ParamValue, Section};
use openstentor_i18n::tr;
use openstentor_protocol::{Change, Node};
use slint::ComponentHandle;

use super::render::section_by_id;
use super::{channel_of, name_of, plots, processing_edit, record};
use crate::pages::Editor;
use crate::{AppWindow, ChannelsPage};

/// The property that holds the threshold of a processor that has a transfer curve.
pub fn threshold_name(section: Section) -> Option<&'static str> {
    match section {
        Section::NoiseGate => Some("noiseGateThreshold"),
        Section::DeEsser => Some("deesserThreshold"),
        Section::Compressor => Some("compressorThreshold"),
        _ => None,
    }
}

/// The writes of putting the threshold of `section` at position `x` of the input axis, from 0 (the
/// lowest level of the plot) to 1 (0 dB), in steps of half a decibel.
pub fn threshold_move(tree: &Node, channel: usize, section: Section, x: f64) -> Vec<Change> {
    let Some(name) = threshold_name(section) else { return Vec::new() };
    let Some(param) = processing::param(name) else { return Vec::new() };
    let db = (plots::y_to_db(x, plots::TRANSFER_INPUT_DB) * 2.0).round() / 2.0;
    let Some(raw) = param.from_display(db) else { return Vec::new() };
    processing_edit(tree, channel, name, ParamValue::Float(raw))
}

pub fn wire(ui: &AppWindow, edit: &Editor) {
    let page = ui.global::<ChannelsPage>();
    let (w, e) = (ui.as_weak(), edit.clone());
    page.on_threshold_moved(move |channel, id, x| {
        let (Some(ch), Some(section)) = (channel_of(channel), section_by_id(id)) else { return };
        let x = f64::from(x);
        let label = tr!(
            "{section} of channel {channel}",
            section = super::render::title(section),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("threshold:{ch}:{id}"), label, move |tree| {
            threshold_move(tree, ch, section, x)
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::simulator::SimulatedConsole;

    #[test]
    fn only_processors_with_a_transfer_curve_have_a_threshold() {
        assert_eq!(threshold_name(Section::Compressor), Some("compressorThreshold"));
        assert_eq!(threshold_name(Section::NoiseGate), Some("noiseGateThreshold"));
        assert_eq!(threshold_name(Section::DeEsser), Some("deesserThreshold"));
        assert_eq!(threshold_name(Section::Eq), None);
    }

    #[test]
    fn the_handle_writes_a_threshold_in_half_decibels() {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        let changes = threshold_move(&tree, 0, Section::Compressor, 0.125);
        assert!(
            changes
                .iter()
                .any(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "compressorThreshold"))
        );
        assert!(threshold_move(&tree, 0, Section::Eq, 0.5).is_empty());
    }
}
