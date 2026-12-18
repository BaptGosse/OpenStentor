//! What dropping something on a pad or a bank means: moving, copying, swapping, or sending sounds.

use openstentor_i18n::tr;
use std::path::{Path, PathBuf};

use openstentor_device::pads::ops::{self, PadOperation};
use openstentor_device::pads::{BANKS, Grid, PadType};
use openstentor_protocol::Node;

/// What was dragged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Pad(i32),
    Sound(PathBuf),
    /// Every waiting sound.
    Tray,
}

impl Payload {
    pub fn parse(text: &str) -> Option<Payload> {
        if let Some(rest) = text.strip_prefix("pad:") {
            return rest.parse().ok().map(Payload::Pad);
        }
        if let Some(rest) = text.strip_prefix("sound:") {
            return (!rest.is_empty()).then(|| Payload::Sound(PathBuf::from(rest)));
        }
        (text == "tray:all").then_some(Payload::Tray)
    }

    pub fn text(&self) -> String {
        match self {
            Payload::Pad(i) => format!("pad:{i}"),
            Payload::Sound(p) => format!("sound:{}", p.display()),
            Payload::Tray => "tray:all".into(),
        }
    }

    /// 1 for a pad, 2 for sounds, 0 otherwise: what the drop targets ask the interface.
    pub fn code(text: &str) -> i32 {
        match Payload::parse(text) {
            Some(Payload::Pad(_)) => 1,
            Some(Payload::Sound(_) | Payload::Tray) => 2,
            None => 0,
        }
    }
}

/// What a drop asks the application to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    Operation {
        operation: PadOperation,
        done: String,
        undo: String,
    },
    /// Sounds for pads, each `(pad, file)`; `from_tray` removes the sent ones from the waiting sounds.
    Send {
        sends: Vec<(i32, PathBuf)>,
        from_tray: bool,
    },
}

/// `pad 3 of bank 2`.
pub fn pad_words(grid: Grid, index: i32) -> String {
    match grid.slot_of(index) {
        Some((bank, slot)) => tr!("pad {pad} of bank {bank}", pad = slot + 1, bank = bank + 1),
        None => tr!("pad {pad}", pad = i64::from(index) + 1),
    }
}

/// `Bank 2 pad 3`, for lists.
pub fn pad_label(grid: Grid, index: i32) -> String {
    match grid.slot_of(index) {
        Some((bank, slot)) => tr!("Bank {bank} pad {pad}", bank = bank + 1, pad = slot + 1),
        None => format!("Pad {}", i64::from(index) + 1),
    }
}

/// True when the slot holds nothing a drop could destroy.
pub fn is_free(tree: &Node, index: i32) -> bool {
    ops::capture(tree, index).is_none_or(|c| c.kind() == PadType::Empty && c.files.is_empty())
}

/// Free slots of the bank of `from`, from `from` on, in the console's numbering.
pub fn free_from(tree: &Node, from: i32) -> Vec<i32> {
    let grid = Grid::of(tree);
    let Some((bank, slot)) = grid.slot_of(from) else { return Vec::new() };
    (slot..grid.per_bank()).filter_map(|s| grid.pad_index(bank, s)).filter(|i| is_free(tree, *i)).collect()
}

pub fn free_in_bank(tree: &Node, bank: usize) -> Vec<i32> {
    free_from(tree, Grid::of(tree).pad_index(bank, 0).unwrap_or(-1))
}

pub fn accepts_sound(tree: &Node, target: i32) -> Result<(), String> {
    match ops::capture(tree, target).map(|c| c.kind()) {
        None | Some(PadType::Empty | PadType::Sound) => Ok(()),
        Some(other) => Err(tr!(
            "{pad} is not a sound pad ({kind}). A sound can go on an empty pad or on a sound pad.",
            pad = capitalise(&pad_words(Grid::of(tree), target)),
            kind = kind_words(other)
        )),
    }
}

fn kind_words(kind: PadType) -> String {
    match kind {
        PadType::Effect => tr!("effects"),
        PadType::Mixer => tr!("mixer"),
        PadType::Trigger => tr!("MIDI trigger"),
        PadType::Video => tr!("sync"),
        PadType::Other(_) => tr!("another type"),
        PadType::Sound | PadType::Empty => tr!("sound"),
    }
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

fn operation(operation: PadOperation, done: String, undo: String) -> Plan {
    Plan::Operation { operation, done, undo }
}

/// A pad dropped on a pad: moved to an empty one, swapped with a full one, copied with `copy`.
fn pad_on_pad(tree: &Node, from: i32, to: i32, copy: bool) -> Result<Option<Plan>, String> {
    if from == to {
        return Ok(None);
    }
    if ops::capture(tree, from).is_none() {
        return Err(tr!("{pad} has nothing in it.", pad = capitalise(&pad_words(Grid::of(tree), from))));
    }
    let (a, b) = (pad_words(Grid::of(tree), from), pad_words(Grid::of(tree), to));
    Ok(Some(if copy {
        operation(PadOperation::Copy { from, to }, tr!("Copied {a} to {b}", a = a, b = b), tr!("Undo copy"))
    } else if is_free(tree, to) {
        operation(PadOperation::Move { from, to }, tr!("Moved {a} to {b}", a = a, b = b), tr!("Undo move"))
    } else {
        operation(
            PadOperation::Swap { a: from, b: to },
            tr!("Swapped {a} and {b}", a = a, b = b),
            tr!("Undo swap"),
        )
    }))
}

/// A pad dropped on a bank: it goes to the first free pad of that bank.
pub fn pad_on_bank(tree: &Node, from: i32, bank: usize, copy: bool) -> Result<Option<Plan>, String> {
    if bank >= BANKS {
        return Err(tr!("There is no such bank."));
    }
    if Grid::of(tree).slot_of(from).is_some_and(|(b, _)| b == bank) && !copy {
        return Ok(None);
    }
    let Some(to) = free_in_bank(tree, bank).first().copied() else {
        return Err(tr!("Bank {bank} is full. Clear a pad there, or choose another bank.", bank = bank + 1));
    };
    pad_on_pad(tree, from, to, copy)
}

/// What dropping `payload` on pad `target` does.
pub fn on_pad(
    tree: &Node,
    payload: &Payload,
    target: i32,
    copy: bool,
    waiting: &[PathBuf],
) -> Result<Option<Plan>, String> {
    match payload {
        Payload::Pad(from) => pad_on_pad(tree, *from, target, copy),
        Payload::Sound(path) => {
            accepts_sound(tree, target)?;
            Ok(Some(Plan::Send { sends: vec![(target, path.clone())], from_tray: false }))
        }
        Payload::Tray => {
            let free = free_from(tree, target);
            if free.is_empty() {
                return Err(tr!(
                    "There is no free pad from {pad} to the end of its bank. Drop on an empty pad.",
                    pad = pad_words(Grid::of(tree), target)
                ));
            }
            let sends: Vec<(i32, PathBuf)> = free.into_iter().zip(waiting.iter().cloned()).collect();
            if sends.is_empty() {
                return Err(tr!("There are no waiting sounds."));
            }
            Ok(Some(Plan::Send { sends, from_tray: true }))
        }
    }
}

/// The waiting sounds sent to the free pads of `bank`, in order.
pub fn tray_to_bank(tree: &Node, bank: usize, waiting: &[PathBuf]) -> Result<Plan, String> {
    let free = free_in_bank(tree, bank);
    if free.is_empty() {
        return Err(tr!("Bank {bank} is full. Choose another bank.", bank = bank + 1));
    }
    let sends: Vec<(i32, PathBuf)> = free.into_iter().zip(waiting.iter().cloned()).collect();
    if sends.is_empty() {
        return Err(tr!("There are no waiting sounds."));
    }
    Ok(Plan::Send { sends, from_tray: true })
}

pub fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn filled(tree: &Node) -> Vec<i32> {
        (0..64).filter(|i| !is_free(tree, *i)).collect()
    }

    #[test]
    fn payloads_survive_their_text() {
        for p in [Payload::Pad(12), Payload::Sound("/music/a b.wav".into()), Payload::Tray] {
            assert_eq!(Payload::parse(&p.text()), Some(p));
        }
        assert_eq!(Payload::parse("pad:x"), None);
        assert_eq!(Payload::code("pad:3"), 1);
        assert_eq!(Payload::code("sound:/a.wav"), 2);
        assert_eq!(Payload::code("hello"), 0);
    }

    #[test]
    fn a_pad_moves_to_an_empty_slot_and_swaps_with_a_full_one() {
        let t = tree();
        let full = filled(&t);
        let from = full[0];
        let free = (0..64).find(|i| is_free(&t, *i)).expect("a free slot");
        let moved = on_pad(&t, &Payload::Pad(from), free, false, &[]).expect("plan").expect("some");
        assert!(matches!(moved, Plan::Operation { operation: PadOperation::Move { .. }, .. }));
        let other = full[1];
        let swapped = on_pad(&t, &Payload::Pad(from), other, false, &[]).expect("plan").expect("some");
        assert!(matches!(swapped, Plan::Operation { operation: PadOperation::Swap { .. }, .. }));
        let copied = on_pad(&t, &Payload::Pad(from), other, true, &[]).expect("plan").expect("some");
        assert!(matches!(copied, Plan::Operation { operation: PadOperation::Copy { .. }, .. }));
        assert_eq!(on_pad(&t, &Payload::Pad(from), from, false, &[]), Ok(None));
    }

    #[test]
    fn sounds_only_go_on_sound_pads_and_empty_ones() {
        let t = tree();
        let effect = openstentor_device::pads::pads(&t)
            .into_iter()
            .find(|p| p.kind == PadType::Effect)
            .expect("an effects pad")
            .index;
        let err = on_pad(&t, &Payload::Sound("/a.wav".into()), effect, false, &[]).expect_err("refused");
        assert!(err.contains("effects"), "{err}");
        let free = (0..64).find(|i| is_free(&t, *i)).expect("free");
        assert!(matches!(
            on_pad(&t, &Payload::Sound("/a.wav".into()), free, false, &[]),
            Ok(Some(Plan::Send { .. }))
        ));
    }

    #[test]
    fn the_tray_fills_the_free_pads_that_follow() {
        let t = tree();
        let waiting: Vec<PathBuf> = (0..20).map(|i| PathBuf::from(format!("/s/{i}.wav"))).collect();
        let target = (0..64).find(|i| is_free(&t, *i)).expect("a free pad");
        let planned = on_pad(&t, &Payload::Tray, target, false, &waiting);
        let Ok(Some(Plan::Send { sends, from_tray })) = planned else {
            panic!("a plan, got {planned:?}");
        };
        assert!(from_tray && sends.len() <= 8);
        assert!(sends.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(sends.iter().all(|(i, _)| is_free(&t, *i)));
    }

    #[test]
    fn a_full_bank_refuses_with_a_remedy() {
        let t = tree();
        let full_bank = (0..BANKS).find(|b| free_in_bank(&t, *b).is_empty());
        if let Some(bank) = full_bank {
            let err = pad_on_bank(&t, 63, bank, false).expect_err("full");
            assert!(err.contains("full"));
        }
        assert!(pad_on_bank(&t, 0, 9, false).is_err());
    }
}
