//! What the strips of the Mixes page need beyond the cells: where the fader of the console is,
//! and an own level on an output that does not play a custom mix yet.

use openstentor_device::mixes::{self, CellState, MixEdit, OutputMode};
use openstentor_device::signal::Reading;
use openstentor_protocol::Node;

/// Position of the fader that a source follows on an output, from 0 to 1. `fallback` is used
/// when the console does not report it.
pub fn fader_position(reading: &Reading, source: i64, output: usize, fallback: f32) -> f32 {
    reading.cell(source, output).and_then(|c| c.value).map_or(fallback, |v| v.anchor.clamp(0.0, 1.0))
}

/// Gives a source its own level on an output. An output that plays the main mix or a mix-minus
/// becomes a custom mix that plays what it played, once its cells are right, so that the other
/// sources stay as they are; this is the same step as choosing "My own choice", and it is undone the
/// same way.
pub fn own_level_edit(tree: &Node, source: i64, output: usize, position: f32) -> Option<MixEdit> {
    if mixes::output_mode(tree, output) == Some(OutputMode::Custom) {
        return mixes::cell_level_edit(tree, source, output, position);
    }
    if !position.is_finite() {
        return None;
    }
    let mut memo = mixes::effective_memo(tree, output)?;
    let cell = memo.cells.iter_mut().find(|c| c.source == source)?;
    cell.state = CellState::Unlinked;
    cell.level = Some(position.clamp(0.0, 1.0));
    Some(mixes::restore_edit(tree, &memo))
}
