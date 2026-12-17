//! A mix of one output kept under a name, to bring back later on the same output or on another.
//!
//! A profile is what an output plays, cell by cell, written as a custom mix. Bringing it back goes
//! through the same engine as the undo of the Mixes page and its copy of an output
//! ([`mixes::restore_edit`]): it writes nothing that page does not already write, and the guard
//! asks for the same consents. Nothing here is written to the console by itself.

use openstentor_protocol::Node;

use crate::mixes::{self, CellMemo, CellState, MixEdit, OutputMemo, OutputMode};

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

/// What bringing a profile back would change on an output, by source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// The output does not play its own choice of sources yet: it would from now on.
    pub starts_own_choice: bool,
    pub turned_on: Vec<i64>,
    pub turned_off: Vec<i64>,
    /// Sources that get a level of their own, or another one.
    pub own_level: Vec<i64>,
    /// Sources that go back to their fader.
    pub follow_fader: Vec<i64>,
    /// Sources of the profile that this console does not have: they are left out.
    pub missing: usize,
}

impl Preview {
    /// Nothing would change.
    pub fn is_empty(&self) -> bool {
        !self.starts_own_choice
            && self.turned_on.is_empty()
            && self.turned_off.is_empty()
            && self.own_level.is_empty()
            && self.follow_fader.is_empty()
    }
}

impl MixProfile {
    /// What `output` plays now, under `name`. None when the output does not exist.
    pub fn capture(tree: &Node, output: usize, name: &str) -> Option<MixProfile> {
        let memo = mixes::effective_memo(tree, output)?;
        let name = clean(name);
        (!name.is_empty()).then_some(MixProfile { name, cells: memo.cells })
    }

    fn present(&self, tree: &Node, output: usize) -> impl Iterator<Item = &CellMemo> {
        self.cells.iter().filter(move |c| mixes::mix_path(tree, c.source, output).is_some())
    }

    /// The writes that make `output` play this profile as its own choice of sources. Nothing for
    /// an output that does not exist or that already plays it.
    pub fn edit(&self, tree: &Node, output: usize) -> Option<MixEdit> {
        mixes::output_memo(tree, output)?;
        let cells: Vec<CellMemo> = self.present(tree, output).cloned().collect();
        let edit = mixes::restore_edit(tree, &OutputMemo { output, mode: Some(OutputMode::Custom), cells });
        (!edit.is_empty()).then_some(edit)
    }

    /// What [`MixProfile::edit`] would change, source by source.
    pub fn preview(&self, tree: &Node, output: usize) -> Option<Preview> {
        let now = mixes::effective_memo(tree, output)?;
        let mut preview = Preview {
            starts_own_choice: mixes::output_mode(tree, output) != Some(OutputMode::Custom),
            missing: self.cells.len() - self.present(tree, output).count(),
            ..Preview::default()
        };
        for cell in self.present(tree, output) {
            let Some(current) = now.cells.iter().find(|c| c.source == cell.source) else { continue };
            let near = |a: Option<f32>, b: Option<f32>| match (a, b) {
                (Some(a), Some(b)) => (a - b).abs() < 0.5 / 127.0,
                (a, b) => a == b,
            };
            match (current.state, cell.state) {
                (CellState::Disabled, CellState::Disabled) => {}
                (CellState::Disabled, _) => preview.turned_on.push(cell.source),
                (_, CellState::Disabled) => preview.turned_off.push(cell.source),
                (CellState::Linked, CellState::Linked) => {}
                (_, CellState::Linked) => preview.follow_fader.push(cell.source),
                (CellState::Unlinked, CellState::Unlinked) if near(current.level, cell.level) => {}
                (_, CellState::Unlinked) => preview.own_level.push(cell.source),
            }
        }
        Some(preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;
    use crate::mixes::output_memo;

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

    #[test]
    fn the_preview_says_what_would_change() {
        let tree = tree();
        let profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        let preview = profile.preview(&tree, 2).expect("preview");
        assert!(preview.starts_own_choice);
        assert!(preview.turned_off.contains(&12));
        assert!(preview.own_level.contains(&13));
        assert!(preview.turned_on.is_empty() && preview.follow_fader.is_empty());
        assert_eq!(preview.missing, 0);
        let back = MixProfile::capture(&tree, 0, "All").expect("profile");
        let preview = back.preview(&tree, 1).expect("preview");
        assert!(preview.turned_on.contains(&12) && preview.follow_fader.contains(&13));
        assert!(!preview.starts_own_choice, "that output already plays its own choice");
    }

    #[test]
    fn a_source_the_console_does_not_have_is_left_out_and_counted() {
        let tree = tree();
        let mut profile = MixProfile::capture(&tree, 1, "Podcast").expect("profile");
        profile.cells.push(CellMemo { source: 900, state: CellState::Linked, level: None });
        let preview = profile.preview(&tree, 2).expect("preview");
        assert_eq!(preview.missing, 1);
        let edit = profile.edit(&tree, 2).expect("edit");
        let after = mixes::carried_out(&tree, &edit.changes);
        assert!(output_memo(&after, 2).is_some());
    }
}
