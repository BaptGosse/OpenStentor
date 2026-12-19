//! Sounds dropped from the file manager onto the pads: which file goes to which pad.

use openstentor_i18n::{tr, trn};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use openstentor_device::pads::ops;
use openstentor_device::pads::{Grid, PadType};
use openstentor_protocol::Node;

use super::moves::file_name;

pub const SOUND_EXTENSIONS: [&str; 10] =
    ["wav", "flac", "mp3", "ogg", "opus", "m4a", "aac", "aif", "aiff", "wma"];

/// How many names a message gives before it counts the others.
const NAMED: usize = 3;

/// What a pad holds, for a drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Nothing on it.
    Free,
    /// A sound pad: a drop may replace its sound.
    Sound,
    /// Effects, mixer, trigger and the like: never touched by a drop of sounds.
    Other,
}

/// Where the sounds of a drop go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub sends: Vec<(i32, PathBuf)>,
    /// Pads that had a sound and receive another.
    pub replaced: usize,
    /// Sounds that found no pad in the rest of the bank.
    pub left_over: usize,
}

/// Whether the file is a sound, by its extension.
pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SOUND_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// Sounds and the names of what is not a sound. A file given twice is kept once.
pub fn split_audio(files: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<String>) {
    let mut sounds: Vec<PathBuf> = Vec::new();
    let mut others = Vec::new();
    for file in files {
        if !is_audio(&file) {
            others.push(file_name(&file));
        } else if !sounds.contains(&file) {
            sounds.push(file);
        }
    }
    (sounds, others)
}

/// Orders files by name as a person reads it: without regard to case, numbers by value
/// (`kick 2` before `kick 10`).
pub fn sort_by_name(files: &mut [PathBuf]) {
    files.sort_by(|a, b| natural(&file_name(a), &file_name(b)).then_with(|| a.cmp(b)));
}

fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (n, m) = (number(&mut a), number(&mut b));
                let order = n.len().cmp(&m.len()).then_with(|| n.cmp(&m));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// The digits at the front of `chars`, without their leading zeros.
fn number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(c) = chars.peek().copied().filter(char::is_ascii_digit) {
        digits.push(c);
        chars.next();
    }
    digits.trim_start_matches('0').to_string()
}

/// The pads of the bank of `from`, from `from` on, with what they hold.
pub fn slots_from(tree: &Node, from: i32) -> Vec<(i32, Slot)> {
    let grid = Grid::of(tree);
    let Some((bank, first)) = grid.slot_of(from) else { return Vec::new() };
    (first..grid.per_bank())
        .filter_map(|s| grid.pad_index(bank, s))
        .map(|i| {
            let slot = match ops::capture(tree, i) {
                None => Slot::Free,
                Some(c) if c.kind() == PadType::Empty && c.files.is_empty() => Slot::Free,
                Some(c) if c.kind() == PadType::Sound => Slot::Sound,
                Some(_) => Slot::Other,
            };
            (i, slot)
        })
        .collect()
}

/// Files in order over the pads, one each. Pads that hold a sound are skipped, or given another
/// when `replace`; other kinds of pad are always skipped.
pub fn lay_out(slots: &[(i32, Slot)], files: &[PathBuf], replace: bool) -> Layout {
    let mut layout = Layout::default();
    let mut pads = slots.iter().filter(|(_, s)| *s == Slot::Free || (replace && *s == Slot::Sound));
    for file in files {
        match pads.next() {
            Some((index, slot)) => {
                layout.replaced += usize::from(*slot == Slot::Sound);
                layout.sends.push((*index, file.clone()));
            }
            None => layout.left_over += 1,
        }
    }
    layout
}

/// The pads that already have a sound and lie where the files would go if every one were replaced.
pub fn sounds_in_the_way(slots: &[(i32, Slot)], files: &[PathBuf]) -> usize {
    lay_out(slots, files, true).replaced
}

fn names(list: &[String]) -> String {
    let shown = list.iter().take(NAMED).cloned().collect::<Vec<_>>().join(", ");
    match list.len().saturating_sub(NAMED) {
        0 => shown,
        more => tr!("{names} and {n} more", names = shown, n = more),
    }
}

/// One message for what a drop left out: files that are not sounds, then sounds without a pad.
pub fn left_out(others: &[String], left_over: usize) -> Option<String> {
    let mut parts = Vec::new();
    if !others.is_empty() {
        parts.push(trn!(
            "{files} is not a sound and was left out.",
            "{files} are not sounds and were left out.",
            others.len(),
            files = names(others)
        ));
    }
    if left_over > 0 {
        parts.push(trn!(
            "{n} sound did not fit in the bank.",
            "{n} sounds did not fit in the bank.",
            left_over
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(|n| PathBuf::from(format!("/m/{n}"))).collect()
    }

    fn slots(kinds: &[Slot]) -> Vec<(i32, Slot)> {
        kinds.iter().enumerate().map(|(i, k)| (i as i32 + 10, *k)).collect()
    }

    #[test]
    fn non_audio_files_are_named_and_duplicates_dropped() {
        let (sounds, others) = split_audio(paths(&["a.WAV", "notes.txt", "a.WAV", "b.flac", "cover.png"]));
        assert_eq!(sounds, paths(&["a.WAV", "b.flac"]));
        assert_eq!(others, vec!["notes.txt".to_string(), "cover.png".to_string()]);
        assert_eq!(split_audio(paths(&["noextension"])).1, vec!["noextension".to_string()]);
    }

    #[test]
    fn the_order_is_by_name_with_numbers_by_value() {
        let mut files = paths(&["Kick 10.wav", "kick 2.wav", "Snare.wav", "kick 1.wav", "kick 02.wav"]);
        sort_by_name(&mut files);
        assert_eq!(files, paths(&["kick 1.wav", "kick 02.wav", "kick 2.wav", "Kick 10.wav", "Snare.wav"]));
    }

    #[test]
    fn files_fill_the_free_pads_in_order_and_skip_sounds() {
        let s = slots(&[Slot::Free, Slot::Sound, Slot::Free, Slot::Other, Slot::Free]);
        let layout = lay_out(&s, &paths(&["a.wav", "b.wav", "c.wav", "d.wav"]), false);
        assert_eq!(
            layout.sends,
            vec![(10, "/m/a.wav".into()), (12, "/m/b.wav".into()), (14, "/m/c.wav".into())]
        );
        assert_eq!((layout.replaced, layout.left_over), (0, 1));
    }

    #[test]
    fn replacing_takes_the_sound_pads_too_but_never_the_others() {
        let s = slots(&[Slot::Sound, Slot::Free, Slot::Other, Slot::Sound]);
        let files = paths(&["a.wav", "b.wav", "c.wav", "d.wav"]);
        let layout = lay_out(&s, &files, true);
        assert_eq!(
            layout.sends.iter().map(|(i, _)| *i).collect::<Vec<_>>(),
            vec![10, 11, 13],
            "the pad of another kind is passed over"
        );
        assert_eq!((layout.replaced, layout.left_over), (2, 1));
        assert_eq!(sounds_in_the_way(&s, &files), 2);
    }

    #[test]
    fn nothing_is_asked_when_no_sound_is_in_the_way() {
        let s = slots(&[Slot::Free, Slot::Free, Slot::Sound]);
        assert_eq!(sounds_in_the_way(&s, &paths(&["a.wav", "b.wav"])), 0);
        assert_eq!(sounds_in_the_way(&s, &paths(&["a.wav", "b.wav", "c.wav"])), 1);
    }

    #[test]
    fn what_is_left_out_is_said_once() {
        assert_eq!(left_out(&[], 0), None);
        let one = left_out(&["a.txt".into()], 0).expect("message");
        assert!(one.contains("a.txt") && one.contains("not a sound"), "{one}");
        let many: Vec<String> = (1..=5).map(|i| format!("f{i}.txt")).collect();
        let text = left_out(&many, 2).expect("message");
        assert!(text.contains("f1.txt, f2.txt, f3.txt and 2 more"), "{text}");
        assert!(text.contains("2 sounds did not fit"), "{text}");
    }

    #[test]
    fn slots_start_under_the_pointer_and_stop_at_the_end_of_the_bank() {
        let tree = openstentor_device::SimulatedConsole::realistic().tree.expect("tree");
        let grid = Grid::of(&tree);
        let from = grid.pad_index(0, 3).expect("pad");
        let found = slots_from(&tree, from);
        assert_eq!(found.len(), grid.per_bank() - 3);
        assert_eq!(found[0].0, from);
        assert!(found.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
