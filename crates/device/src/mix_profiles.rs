//! A mix of one output kept under a name, to bring back later on the same output or on another.
//!
//! A profile is what an output plays, cell by cell, written as a custom mix. Bringing it back goes
//! through the same engine as the undo of the Mixes page and its copy of an output
//! ([`mixes::restore_edit`]): it writes nothing that page does not already write, and the guard
//! asks for the same consents. Nothing here is written to the console by itself.

use openstentor_protocol::{Change, Node};

use crate::level::{Anchored, position_to_db};
use crate::mixes::{self, CellMemo, CellState, MixEdit, OutputKind, OutputMemo, OutputMode};

/// The most characters a name may have.
pub const MAX_CHARS: usize = 32;

/// A name as it is kept: spaces collapsed, no control characters, at most [`MAX_CHARS`] characters.
pub fn clean(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain: String = joined.chars().filter(|c| !c.is_control()).take(MAX_CHARS).collect();
    plain.trim().to_string()
}

/// A mix under a name.
#[derive(Clone, Debug, PartialEq)]
pub struct MixProfile {
    pub name: String,
    /// One cell per source, as the output played it.
    pub cells: Vec<CellMemo>,
}

/// A cell as a profile keeps it: an own level counts by itself, wherever the fader is, and never goes
/// past the top of the scale. None for an own level without a number.
pub fn kept(cell: CellMemo) -> Option<CellMemo> {
    if cell.state != CellState::Unlinked {
        return Some(CellMemo::plain(cell.source, cell.state));
    }
    let level = cell.level.filter(|level| level.is_finite())?.clamp(-1.0, 1.0);
    Some(CellMemo { level: Some(level), anchor: None, ..cell })
}

/// How an output plays a source.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub state: CellState,
    /// From 0 (silence) to 1.
    pub level: f32,
}

impl Heard {
    /// In decibels, `-inf` for silence and for a source that is off.
    pub fn db(self) -> f64 {
        position_to_db(f64::from(self.level))
    }

    /// It has a level of its own, or it follows its fader, wherever that fader is.
    pub fn on(self) -> bool {
        match self.state {
            CellState::Linked => true,
            CellState::Unlinked => self.level > 0.0,
            CellState::Disabled => false,
        }
    }

    /// Whether the source starts to play when it goes from this to `after`. One that was off does
    /// whatever its level is, since it passes at its fader first; one that goes on following its
    /// fader does not.
    pub fn starts(self, after: Heard) -> bool {
        match (self.state, after.state) {
            (CellState::Disabled, then) => then != CellState::Disabled,
            (CellState::Linked, CellState::Linked) => false,
            _ => self.level <= 0.0 && after.on(),
        }
    }
}

/// How `output` plays each source now. Outside a custom mix a source plays at its fader, whatever its
/// cell keeps.
pub(crate) fn heard(tree: &Node, output: usize) -> Vec<(i64, Heard)> {
    let Some(memo) = mixes::effective_memo(tree, output) else { return Vec::new() };
    let custom = mixes::output_mode(tree, output) == Some(OutputMode::Custom);
    let matrix = mixes::matrix(tree);
    memo.cells
        .iter()
        .filter_map(|cell| {
            let stored = matrix.iter().find(|b| b.source == cell.source)?.cells.get(output)?;
            let level = match (cell.state, stored.value) {
                (CellState::Disabled, _) | (_, None) => 0.0,
                (_, Some(value)) if custom || stored.linked() => value.position(),
                (_, Some(value)) => value.anchor.clamp(0.0, 1.0),
            };
            Some((cell.source, Heard { state: cell.state, level }))
        })
        .collect()
}

/// One source of a [`Preview`].
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub source: i64,
    pub now: Heard,
    pub after: Heard,
    /// The profile does not know this source: it stays as it plays.
    pub unknown: bool,
}

impl Line {
    pub fn changes(&self) -> bool {
        self.now.state != self.after.state || (self.now.level - self.after.level).abs() >= mixes::HALF_STEP
    }

    /// Louder than now, by more than the rounding of a reading.
    pub fn louder(&self) -> bool {
        self.after.db() > self.now.db() + 0.05
    }
}

/// What writes would change on an output, source by source.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub output: usize,
    /// What the output plays from then on, when that changes.
    pub mode: Option<OutputMode>,
    /// Every source of the console: those that become louder than now first, then the loudest.
    pub lines: Vec<Line>,
    /// Sources turned on that are heard at their fader, above their own level, until it is set.
    pub passing: Vec<i64>,
    /// The source of the output itself, kept off (see [`mixes::keep_echo_out`]).
    pub echo: Option<i64>,
    /// The source of the output itself, when the output plays it then: whoever is there hears
    /// themselves.
    pub itself: Option<i64>,
    /// Sources of the profile that this console does not have: they are left out.
    pub missing: usize,
}

impl Preview {
    /// What `changes` do to `output`.
    pub fn of(tree: &Node, output: usize, changes: &[Change]) -> Preview {
        let then = mixes::carried_out(tree, changes);
        let (before, mode) = (mixes::output_mode(tree, output), mixes::output_mode(&then, output));
        let mut lines: Vec<Line> = heard(tree, output)
            .into_iter()
            .zip(heard(&then, output))
            .map(|((source, now), (_, after))| Line { source, now, after, unknown: false })
            .collect();
        lines.sort_by(|a, b| {
            b.louder().cmp(&a.louder()).then_with(|| b.after.level.total_cmp(&a.after.level))
        });
        let above = |line: &Line| {
            mixes::mix_path(tree, line.source, output)
                .and_then(|path| Anchored::from_node(tree.at(&path)?))
                .is_some_and(|value| value.anchor_db() > line.after.db())
        };
        let passing = lines
            .iter()
            .filter(|l| l.now.state == CellState::Disabled && l.after.state == CellState::Unlinked)
            .filter(|l| before == Some(OutputMode::Custom) && above(l))
            .map(|l| l.source)
            .collect();
        let itself = OutputKind::from_index(output)
            .echo_source()
            .filter(|own| lines.iter().any(|l| l.source == *own && l.after.on()));
        let mode = mode.filter(|_| mode != before);
        Preview { output, mode, lines, passing, echo: None, itself, missing: 0 }
    }

    /// Nothing would change.
    pub fn is_empty(&self) -> bool {
        self.mode.is_none() && !self.lines.iter().any(Line::changes)
    }
}

impl MixProfile {
    /// What `output` plays now, under `name`. None when the output does not exist.
    pub fn capture(tree: &Node, output: usize, name: &str) -> Option<MixProfile> {
        let memo = mixes::effective_memo(tree, output)?;
        let name = clean(name);
        let cells = memo.cells.into_iter().filter_map(kept).collect();
        (!name.is_empty()).then_some(MixProfile { name, cells })
    }

    /// `output` as this profile makes it play, with the source that [`mixes::keep_echo_out`] turned
    /// off. A source that the profile does not know stays as it plays.
    fn target(&self, tree: &Node, output: usize) -> Option<(OutputMemo, Option<i64>)> {
        let mut memo = mixes::effective_memo(tree, output)?;
        for cell in &mut memo.cells {
            if let Some(wanted) = self.cells.iter().find(|c| c.source == cell.source) {
                *cell = wanted.clone();
            }
        }
        let echo = mixes::keep_echo_out(tree, &mut memo);
        Some((memo, echo))
    }

    /// The writes that make `output` play this profile as its own choice of sources. Nothing for
    /// an output that does not exist or that already plays it.
    pub fn edit(&self, tree: &Node, output: usize) -> Option<MixEdit> {
        let (memo, _) = self.target(tree, output)?;
        let edit = mixes::restore_edit(tree, &memo);
        (!edit.is_empty()).then_some(edit)
    }

    /// What [`MixProfile::edit`] would change, source by source.
    pub fn preview(&self, tree: &Node, output: usize) -> Option<Preview> {
        let (memo, echo) = self.target(tree, output)?;
        let mut preview = Preview::of(tree, output, &mixes::restore_edit(tree, &memo).changes);
        for line in &mut preview.lines {
            line.unknown = !self.cells.iter().any(|c| c.source == line.source);
        }
        preview.echo = echo;
        preview.missing =
            self.cells.iter().filter(|c| mixes::mix_path(tree, c.source, output).is_none()).count();
        Some(preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;
    use crate::mixes::output_memo;
    use openstentor_protocol::Value;

    fn tree() -> Node {
        SimulatedConsole::realistic().with_demo_mixes().tree.expect("tree")
    }

    #[test]
    fn a_name_is_cleaned_and_cut() {
        assert_eq!(clean("  Live \n  show "), "Live show");
        assert_eq!(clean(&"x".repeat(90)).chars().count(), MAX_CHARS);
        assert!(MixProfile::capture(&tree(), 1, "   ").is_none());
    }

    #[test]
    fn what_an_output_plays_is_kept_cell_by_cell_whatever_its_mode() {
        let tree = tree();
        let own = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        let state =
            |p: &MixProfile, source: i64| p.cells.iter().find(|c| c.source == source).map(|c| c.state);
        assert_eq!(state(&own, 12), Some(CellState::Disabled));
        assert_eq!(state(&own, 13), Some(CellState::Unlinked));
        let main = MixProfile::capture(&tree, 0, "All").expect("profile");
        assert!(main.cells.iter().all(|c| c.state == CellState::Linked && c.level.is_none()));
        assert!(MixProfile::capture(&tree, 99, "Nowhere").is_none());
    }

    #[test]
    fn bringing_a_profile_back_on_another_output_makes_it_play_the_same_mix() {
        let tree = tree();
        let profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        let edit = profile.edit(&tree, 2).expect("something to write");
        let after = mixes::carried_out(&tree, &edit.changes);
        let expected = OutputMemo { output: 2, mode: Some(OutputMode::Custom), cells: profile.cells.clone() };
        assert!(expected.holds(&after));
        assert!(edit.cell_levels, "an own level needs the consent the page already asks for");
        assert!(edit.dangers().contains(&crate::guard::Danger::CellLevel));
    }

    #[test]
    fn bringing_it_back_where_it_already_plays_writes_nothing() {
        let tree = tree();
        let profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        assert!(profile.edit(&tree, 1).is_none());
        assert!(profile.preview(&tree, 1).expect("preview").is_empty());
    }

    fn set(tree: &mut Node, source: i64, output: usize, key: &str, value: Value) {
        let path = mixes::mix_path(tree, source, output).expect("cell");
        tree.at_mut(&path).expect("cell").set(key, value);
    }

    fn own(source: i64, level: f32) -> CellMemo {
        CellMemo { source, state: CellState::Unlinked, level: Some(level), anchor: None }
    }

    fn line(preview: &Preview, source: i64) -> &Line {
        preview.lines.iter().find(|l| l.source == source).expect("line")
    }

    #[test]
    fn the_preview_has_every_source_with_its_level() {
        let tree = tree();
        let profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        let preview = profile.preview(&tree, 2).expect("preview");
        assert_eq!(preview.mode, Some(OutputMode::Custom));
        assert_eq!(preview.lines.len(), mixes::matrix(&tree).len());
        assert_eq!(line(&preview, 12).after.state, CellState::Disabled);
        assert_eq!(line(&preview, 12).after.db(), f64::NEG_INFINITY);
        assert_eq!(line(&preview, 13).after, Heard { state: CellState::Unlinked, level: 0.35 });
        assert_eq!(preview.missing, 0);
        let back = MixProfile::capture(&tree, 0, "All").expect("profile");
        let preview = back.preview(&tree, 1).expect("preview");
        assert_eq!(line(&preview, 12).after.state, CellState::Linked);
        assert_eq!(line(&preview, 13).after.state, CellState::Linked);
        assert_eq!(preview.mode, None, "that output already plays its own choice");
        assert!(preview.passing.is_empty(), "a source that follows its fader is meant to play there");
    }

    #[test]
    fn what_becomes_louder_comes_first_whatever_its_fader() {
        let mut tree = tree();
        set(&mut tree, 12, 2, "mixLevelWithAnchor", Value::String("0|0".into()));
        set(&mut tree, 0, 2, "mixLevelWithAnchor", Value::String("0.9|0.9".into()));
        set(&mut tree, 13, 2, "mixLevelWithAnchor", Value::String("0.5|0.5".into()));
        let cells = vec![own(12, 0.8), own(13, 0.2)];
        let preview = MixProfile { name: "X".into(), cells }.preview(&tree, 2).expect("preview");
        assert_eq!(preview.lines[0].source, 12, "its fader is down and it plays all the same");
        assert!(preview.lines[0].louder() && (preview.lines[0].after.db() - 1.5).abs() < 1e-4);
        assert_eq!(preview.lines.iter().filter(|l| l.louder()).count(), 1);
        let levels: Vec<f32> = preview.lines[1..].iter().map(|l| l.after.level).collect();
        assert!(levels.windows(2).all(|w| w[0] >= w[1]), "then the loudest: {levels:?}");
        assert!(!line(&preview, 13).louder() && line(&preview, 13).changes());
    }

    #[test]
    fn a_source_the_profile_does_not_know_stays_as_it_plays() {
        let mut tree = tree();
        set(&mut tree, 0, 2, "mixLink", Value::Bool(false));
        set(&mut tree, 0, 2, "mixLevelWithAnchor", Value::String("1|0.2".into()));
        let profile = MixProfile { name: "X".into(), cells: vec![own(13, 0.2)] };
        let preview = profile.preview(&tree, 2).expect("preview");
        let (left, known) = (line(&preview, 0), line(&preview, 13));
        assert!(left.unknown && !left.changes(), "the level kept in its cell was not heard: {left:?}");
        assert!(!known.unknown);
        let after = mixes::carried_out(&tree, &profile.edit(&tree, 2).expect("edit").changes);
        assert_eq!(output_memo(&after, 2).expect("memo").cells[0].state, CellState::Linked);
    }

    #[test]
    fn an_output_in_mix_minus_keeps_its_own_source_off() {
        let mut tree = tree();
        let (chat, _) = tree.children_named("MIXMINUSES").nth(8).expect("chat");
        tree.children[chat].set("outputMixMinus", Value::Int(1));
        let profile = MixProfile::capture(&tree, 0, "All").expect("profile");
        let preview = profile.preview(&tree, 8).expect("preview");
        assert_eq!(preview.echo, Some(8));
        assert_eq!(line(&preview, 8).after.state, CellState::Disabled);
        let after = mixes::carried_out(&tree, &profile.edit(&tree, 8).expect("edit").changes);
        assert_eq!(output_memo(&after, 8).expect("memo").cells[8].state, CellState::Disabled);
        assert_eq!(profile.preview(&tree, 1).expect("headphones").echo, None);
    }

    #[test]
    fn a_second_profile_on_the_same_caller_still_keeps_its_own_source_off() {
        let mut tree = tree();
        let (chat, _) = tree.children_named("MIXMINUSES").nth(8).expect("chat");
        tree.children[chat].set("outputMixMinus", Value::Int(1));
        let first = MixProfile::capture(&tree, 0, "Podcast").expect("profile");
        let after = mixes::carried_out(&tree, &first.edit(&tree, 8).expect("edit").changes);
        assert_eq!(mixes::output_mode(&after, 8), Some(OutputMode::Custom));
        let second = MixProfile::capture(&tree, 1, "Gaming").expect("profile");
        let preview = second.preview(&after, 8).expect("preview");
        assert_eq!((preview.echo, preview.itself), (Some(8), None));
        assert_eq!(line(&preview, 8).after.state, CellState::Disabled);
        let again = mixes::carried_out(&after, &second.edit(&after, 8).expect("edit").changes);
        assert_eq!(output_memo(&again, 8).expect("memo").cells[8].state, CellState::Disabled);
        assert_eq!(output_memo(&again, 8).expect("memo").cells[12].state, CellState::Disabled);
    }

    #[test]
    fn an_output_that_plays_its_own_source_on_purpose_is_named() {
        let mut tree = tree();
        let (chat, _) = tree.children_named("MIXMINUSES").nth(8).expect("chat");
        tree.children[chat].set("outputMixMinus", Value::Int(2));
        for key in ["mixDisabled", "mixMute"] {
            set(&mut tree, 8, 8, key, Value::Bool(false));
        }
        set(&mut tree, 8, 8, "mixLink", Value::Bool(true));
        set(&mut tree, 8, 8, "mixLevelWithAnchor", Value::String("0.5|0.5".into()));
        let louder = MixProfile { name: "X".into(), cells: vec![own(8, 0.8)] };
        let preview = louder.preview(&tree, 8).expect("preview");
        assert_eq!((preview.echo, preview.itself), (None, Some(8)));
        assert!(line(&preview, 8).louder());
        let off = MixProfile { name: "X".into(), cells: vec![CellMemo::plain(8, CellState::Disabled)] };
        assert_eq!(off.preview(&tree, 8).expect("preview").itself, None);
        assert_eq!(louder.preview(&tree, 1).expect("headphones").itself, None, "nobody talks from there");
    }

    #[test]
    fn a_source_that_passes_at_its_fader_before_its_own_level_is_told() {
        let mut tree = tree();
        set(&mut tree, 12, 1, "mixLevelWithAnchor", Value::String("0.7|0.7".into()));
        let quiet = MixProfile { name: "X".into(), cells: vec![own(12, 0.1)] };
        assert_eq!(quiet.preview(&tree, 1).expect("preview").passing, [12]);
        assert!(quiet.preview(&tree, 2).expect("preview").passing.is_empty(), "heard once it is right");
        let loud = MixProfile { name: "X".into(), cells: vec![own(12, 0.9)] };
        assert!(loud.preview(&tree, 1).expect("preview").passing.is_empty());
    }

    #[test]
    fn an_own_level_is_kept_within_the_scale_and_never_without_a_number() {
        let cell = |level| CellMemo { source: 1, state: CellState::Unlinked, level, anchor: Some(0.4) };
        assert_eq!(kept(cell(Some(7.0))), Some(own(1, 1.0)));
        assert_eq!(kept(cell(Some(0.3))), Some(own(1, 0.3)));
        assert_eq!(kept(cell(Some(-3.0))), Some(own(1, -1.0)));
        assert_eq!(kept(cell(Some(f32::NAN))), None);
        assert_eq!(kept(cell(Some(f32::INFINITY))), None);
        assert_eq!(kept(cell(None)), None);
        let off = CellMemo::plain(1, CellState::Disabled);
        assert_eq!(kept(CellMemo { level: Some(0.4), ..off.clone() }), Some(off));
        let mut tree = tree();
        set(&mut tree, 13, 1, "mixLevelWithAnchor", Value::String("1.35591|0.755906".into()));
        let profile = MixProfile::capture(&tree, 1, "Loud").expect("profile");
        assert_eq!(profile.cells.iter().find(|c| c.source == 13), Some(&own(13, 1.0)));
    }

    #[test]
    fn a_source_the_console_does_not_have_is_left_out_and_counted() {
        let tree = tree();
        let mut profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        profile.cells.push(CellMemo::plain(900, CellState::Linked));
        let preview = profile.preview(&tree, 2).expect("preview");
        assert_eq!(preview.missing, 1);
        let edit = profile.edit(&tree, 2).expect("edit");
        let after = mixes::carried_out(&tree, &edit.changes);
        assert!(output_memo(&after, 2).is_some());
    }
}
