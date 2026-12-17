//! The names a person gives to the channels of a console.
//!
//! They live on the computer only: nothing here is written to the console. A name is kept with the
//! channel (the fader it is on) and remembers the source the channel played when it was given. While
//! the channel plays another source the name is not shown, the name of that source is, and the name
//! comes back with the source it was given for. When that source is put on another channel, the name
//! goes with it. Emptying a name gives the name of the source back. Naming a channel, or emptying its
//! name, only ever changes the name of the source it plays: the one of another source is kept aside.

use std::collections::BTreeMap;

use openstentor_i18n::tr;
use openstentor_protocol::Node;

use crate::inputs::{self, Source};
use crate::layout::Layout;

/// The most characters a name may have.
pub const MAX_CHARS: usize = 32;

/// One name, and the source its channel played when it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    pub name: String,
    pub source: i64,
}

/// The names of the channels of one console, by channel (fader) index from 0. A name whose place was
/// taken by the name of another source is kept past the last channel, where no channel shows it but
/// its source does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelNames {
    given: BTreeMap<usize, Given>,
}

/// A name as it is kept: no control characters, spaces collapsed, at most [`MAX_CHARS`] characters.
pub fn clean(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let joined: String = words.join(" ").chars().filter(|c| !c.is_control()).collect();
    joined.chars().take(MAX_CHARS).collect::<String>().trim().to_string()
}

impl ChannelNames {
    pub fn is_empty(&self) -> bool {
        self.given.is_empty()
    }

    /// What is kept, for writing it to a file.
    pub fn entries(&self) -> impl Iterator<Item = (usize, &Given)> {
        self.given.iter().map(|(channel, given)| (*channel, given))
    }

    /// Names read back from a file. A name that is empty once cleaned is left out.
    pub fn from_entries(entries: impl IntoIterator<Item = (usize, Given)>) -> ChannelNames {
        let given = entries
            .into_iter()
            .filter_map(|(channel, given)| {
                let name = clean(&given.name);
                (!name.is_empty()).then_some((channel, Given { name, ..given }))
            })
            .collect();
        ChannelNames { given }
    }

    /// The name of `channel`: the one kept for it while it plays the source the name was given for,
    /// else the one of that source, given on a channel it has left.
    pub fn name(&self, tree: &Node, channel: usize) -> Option<&str> {
        let source = inputs::channel_source(tree, channel)?;
        if let Some(given) = self.given.get(&channel).filter(|g| g.source == source) {
            return Some(given.name.as_str());
        }
        self.left_behind(tree, channel, source).map(|g| g.name.as_str())
    }

    /// The name given to `source` on another channel, which does not play it any more.
    fn left_behind(&self, tree: &Node, channel: usize, source: i64) -> Option<&Given> {
        self.given
            .iter()
            .find(|(c, g)| {
                **c != channel && g.source == source && inputs::channel_source(tree, **c) != Some(source)
            })
            .map(|(_, g)| g)
    }

    /// The name given to `source`, wherever it was given, for a source that plays on no channel.
    pub fn remembered(&self, source: i64) -> Option<&str> {
        self.given.values().find(|g| g.source == source).map(|g| g.name.as_str())
    }

    /// The name of `source`: the one shown where it plays, else the one it was given.
    pub fn of_source(&self, tree: &Node, source: i64) -> Option<&str> {
        self.for_source(tree, source).or_else(|| self.remembered(source))
    }

    /// The name kept for `channel` when its source is no longer the one it was given for and that
    /// source plays on no channel.
    pub fn waiting(&self, tree: &Node, channel: usize) -> Option<&Given> {
        let given = self.given.get(&channel)?;
        let count = tree.children_named("CHANNEL").count();
        let played = (0..count).any(|c| inputs::channel_source(tree, c) == Some(given.source));
        (inputs::channel_source(tree, channel) != Some(given.source) && !played).then_some(given)
    }

    /// The name shown for the first channel that plays `source`, if it has one.
    pub fn for_source(&self, tree: &Node, source: i64) -> Option<&str> {
        let count = tree.children_named("CHANNEL").count();
        (0..count)
            .filter(|c| inputs::channel_source(tree, *c) == Some(source))
            .find_map(|c| self.name(tree, c))
    }

    /// What `channel` is called on screen: its name, else the name of its source. Empty when it
    /// plays nothing.
    pub fn shown(&self, tree: &Node, layout: &Layout, channel: usize) -> String {
        match inputs::channel_source(tree, channel) {
            None => String::new(),
            Some(source) => self
                .name(tree, channel)
                .map_or_else(|| Source::from_id(source).shown_on(layout), str::to_string),
        }
    }

    /// Gives `channel` a name for the source it plays now; an empty name takes the name of that source
    /// away. A channel that plays nothing cannot be named. True when something changed.
    pub fn set(&mut self, tree: &Node, channel: usize, name: &str) -> bool {
        let Some(source) = inputs::channel_source(tree, channel) else { return false };
        let name = clean(name);
        let before = self.given.clone();
        self.given.retain(|c, g| {
            g.source != source || (*c != channel && inputs::channel_source(tree, *c) == Some(source))
        });
        if !name.is_empty()
            && let Some(other) = self.given.insert(channel, Given { name, source })
        {
            self.keep_aside(tree, other);
        }
        self.given != before
    }

    /// Keeps a name whose place was taken: on the channel that plays its source when that one has no
    /// name of its own, else past the last channel.
    fn keep_aside(&mut self, tree: &Node, given: Given) {
        let count = tree.children_named("CHANNEL").count();
        let home = (0..count).find(|c| inputs::channel_source(tree, *c) == Some(given.source));
        let place = home.filter(|c| !self.given.contains_key(c));
        let place = place.or_else(|| (count..).find(|c| !self.given.contains_key(c)));
        if let Some(place) = place {
            self.given.insert(place, given);
        }
    }

    /// The channels, by index, that carry `wanted` as their name, whatever the case.
    pub fn channels_called(&self, tree: &Node, wanted: &str) -> Vec<usize> {
        let wanted = wanted.trim().to_lowercase();
        (0..tree.children_named("CHANNEL").count())
            .filter(|c| self.name(tree, *c).is_some_and(|n| n.to_lowercase() == wanted))
            .collect()
    }

    /// One short sentence for a channel whose name waits for its source to come back; none when the
    /// name is shown or there is none.
    pub fn waiting_sentence(&self, tree: &Node, layout: &Layout, channel: usize) -> Option<String> {
        let given = self.waiting(tree, channel)?;
        Some(tr!(
            "The name {name} belongs to {source}: it shows again with that source.",
            name = format!("\u{201c}{}\u{201d}", given.name),
            source = Source::from_id(given.source).shown_on(layout)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::sample().tree.expect("sample tree")
    }

    fn move_to(tree: &mut Node, channel: usize, source: i64) {
        let (i, _) = tree.children_named("CHANNEL").nth(channel).expect("channel");
        tree.children[i].set("channelInputSource", openstentor_protocol::Value::Int(source as i32));
    }

    #[test]
    fn a_name_is_cleaned_and_cut_to_its_length() {
        assert_eq!(clean("  Alice \n  Martin\t"), "Alice Martin");
        assert_eq!(clean("A\u{7}lice"), "Alice");
        assert_eq!(clean(&"x".repeat(80)).chars().count(), MAX_CHARS);
        assert_eq!(clean("   "), "");
    }

    #[test]
    fn a_named_channel_is_shown_by_its_name_and_an_unnamed_one_by_its_source() {
        let tree = tree();
        let layout = Layout::of(&tree);
        let mut names = ChannelNames::default();
        assert_eq!(names.shown(&tree, &layout, 0), Source::Combo(1).shown_on(&layout));
        assert!(names.set(&tree, 0, "Alice"));
        assert_eq!(names.shown(&tree, &layout, 0), "Alice");
        assert_eq!(names.name(&tree, 0), Some("Alice"));
        assert_eq!(names.for_source(&tree, 0), Some("Alice"));
        assert_eq!(names.name(&tree, 1), None);
        assert!(!names.set(&tree, 0, "Alice"), "the same name changes nothing");
    }

    #[test]
    fn emptying_a_name_gives_the_source_back() {
        let tree = tree();
        let layout = Layout::of(&tree);
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        assert!(names.set(&tree, 0, "  "));
        assert!(names.is_empty());
        assert_eq!(names.shown(&tree, &layout, 0), Source::Combo(1).shown_on(&layout));
        assert!(!names.set(&tree, 0, ""), "nothing to take away");
    }

    #[test]
    fn a_name_waits_while_the_channel_plays_another_source_and_comes_back_with_the_first() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, 1);
        let layout = Layout::of(&tree);
        assert_eq!(names.name(&tree, 0), None);
        assert_eq!(names.shown(&tree, &layout, 0), Source::from_id(1).shown_on(&layout));
        assert_eq!(names.waiting(&tree, 0).map(|g| g.name.as_str()), Some("Alice"));
        let sentence = names.waiting_sentence(&tree, &layout, 0).expect("sentence");
        assert!(sentence.contains("Alice") && sentence.contains(&Source::Combo(1).shown_on(&layout)));
        move_to(&mut tree, 0, 0);
        assert_eq!(names.name(&tree, 0), Some("Alice"));
        assert!(names.waiting(&tree, 0).is_none());
    }

    #[test]
    fn naming_again_while_it_waits_replaces_the_name_for_the_new_source() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, 1);
        assert!(names.set(&tree, 0, "Guest"));
        assert_eq!(names.name(&tree, 0), Some("Guest"));
        assert_eq!(names.for_source(&tree, 1), Some("Guest"));
        assert_eq!(names.for_source(&tree, 0), None);
        assert_eq!(names.of_source(&tree, 0), Some("Alice"), "the first name is not lost");
        move_to(&mut tree, 0, 0);
        assert_eq!(names.name(&tree, 0), Some("Alice"));
    }

    #[test]
    fn a_channel_without_a_source_cannot_be_named() {
        let mut tree = tree();
        move_to(&mut tree, 0, -1);
        let layout = Layout::of(&tree);
        let mut names = ChannelNames::default();
        assert!(!names.set(&tree, 0, "Alice"));
        assert!(names.is_empty());
        assert_eq!(names.shown(&tree, &layout, 0), "");
    }

    #[test]
    fn names_are_found_whatever_their_case_and_only_while_shown() {
        let tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        names.set(&tree, 1, "Guest");
        assert_eq!(names.channels_called(&tree, " alice "), [0]);
        assert_eq!(names.channels_called(&tree, "bob"), Vec::<usize>::new());
        let mut other = tree.clone();
        move_to(&mut other, 0, 5);
        assert_eq!(names.channels_called(&other, "alice"), Vec::<usize>::new());
    }

    #[test]
    fn a_name_goes_with_its_source_to_another_channel_and_comes_back_with_it() {
        let mut tree = tree();
        let layout = Layout::of(&tree);
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, -1);
        move_to(&mut tree, 8, 0);
        assert_eq!(names.name(&tree, 8), Some("Alice"));
        assert_eq!(names.shown(&tree, &layout, 8), "Alice");
        assert_eq!(names.of_source(&tree, 0), Some("Alice"));
        assert!(names.waiting(&tree, 0).is_none(), "a source that plays elsewhere does not wait");
        move_to(&mut tree, 8, 8);
        move_to(&mut tree, 0, 0);
        assert_eq!(names.name(&tree, 0), Some("Alice"));
        assert_eq!(names.name(&tree, 8), None);
    }

    #[test]
    fn two_names_that_swap_places_follow_their_sources() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        names.set(&tree, 1, "Bob");
        move_to(&mut tree, 0, 1);
        move_to(&mut tree, 1, 0);
        assert_eq!(names.name(&tree, 0), Some("Bob"));
        assert_eq!(names.name(&tree, 1), Some("Alice"));
    }

    #[test]
    fn renaming_after_a_swap_changes_the_name_that_is_shown_and_no_other() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        names.set(&tree, 1, "Bob");
        move_to(&mut tree, 0, 1);
        move_to(&mut tree, 1, 0);
        assert!(names.set(&tree, 0, "Robert"));
        assert_eq!(names.name(&tree, 0), Some("Robert"));
        assert_eq!(names.name(&tree, 1), Some("Alice"));
        assert_eq!(names.entries().count(), 2);
        move_to(&mut tree, 0, 0);
        move_to(&mut tree, 1, 1);
        assert_eq!(names.name(&tree, 0), Some("Alice"));
        assert_eq!(names.name(&tree, 1), Some("Robert"));
    }

    #[test]
    fn emptying_after_a_swap_takes_away_the_name_that_is_shown() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        names.set(&tree, 1, "Bob");
        move_to(&mut tree, 0, 1);
        move_to(&mut tree, 1, 0);
        assert!(names.set(&tree, 0, ""));
        assert_eq!(names.name(&tree, 0), None);
        assert_eq!(names.name(&tree, 1), Some("Alice"));
        assert_eq!(names.entries().count(), 1);
    }

    #[test]
    fn three_names_that_turned_round_all_survive_a_renaming() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        for (channel, name) in ["Alice", "Bob", "Carol"].into_iter().enumerate() {
            names.set(&tree, channel, name);
        }
        for (channel, source) in [(0, 1), (1, 2), (2, 0)] {
            move_to(&mut tree, channel, source);
        }
        assert!(names.set(&tree, 0, "Robert"));
        let shown = |tree: &Node, names: &ChannelNames| -> Vec<String> {
            (0..3).map(|c| names.name(tree, c).unwrap_or_default().to_string()).collect()
        };
        assert_eq!(shown(&tree, &names), ["Robert", "Carol", "Alice"]);
        let again = ChannelNames::from_entries(names.entries().map(|(c, g)| (c, g.clone())));
        assert_eq!(shown(&tree, &again), ["Robert", "Carol", "Alice"], "from its file too");
        for channel in 0..3 {
            move_to(&mut tree, channel, channel as i64);
        }
        assert_eq!(shown(&tree, &again), ["Alice", "Robert", "Carol"]);
        assert_eq!(again.channels_called(&tree, "alice"), [0]);
    }

    #[test]
    fn a_source_that_moved_is_found_by_its_name_where_it_plays() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, -1);
        move_to(&mut tree, 8, 0);
        assert_eq!(names.channels_called(&tree, "alice"), [8]);
    }

    #[test]
    fn a_source_that_plays_nowhere_keeps_its_name_for_the_lists() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, -1);
        assert_eq!(names.of_source(&tree, 0), Some("Alice"));
        assert_eq!(names.remembered(5), None);
    }

    #[test]
    fn naming_a_source_again_on_its_new_channel_drops_the_old_entry() {
        let mut tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        move_to(&mut tree, 0, -1);
        move_to(&mut tree, 8, 0);
        assert!(names.set(&tree, 8, "Alicia"));
        assert_eq!(names.entries().count(), 1);
        assert_eq!(names.name(&tree, 8), Some("Alicia"));
    }

    #[test]
    fn what_is_read_back_from_a_file_is_cleaned() {
        let names = ChannelNames::from_entries([
            (0, Given { name: "  Alice  ".into(), source: 0 }),
            (1, Given { name: "   ".into(), source: 1 }),
        ]);
        assert_eq!(
            names.entries().map(|(c, g)| (c, g.name.clone())).collect::<Vec<_>>(),
            [(0, "Alice".into())]
        );
    }
}
