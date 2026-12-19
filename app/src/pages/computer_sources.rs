//! The Microphones tab: where each source stands in the left column, so that the page can draw a
//! cable to it. Pure functions of the list the applications choose from.

use slint::{Color, SharedString};

use crate::computer::{CombinedView, SourceChoice, SourceId, SourceKind};
use crate::pages::computer::ConsoleLayout;
use crate::{SourceKey, SourceRow};

pub const KIND_DEFAULT: i32 = 0;
pub const KIND_COMBINED: i32 = 1;
pub const KIND_CHAT: i32 = 2;
pub const KIND_MAIN: i32 = 3;
pub const KIND_FADERS: i32 = 4;
pub const KIND_DEVICE: i32 = 5;
pub const KIND_VIRTUAL: i32 = 6;
/// `SourceRow.status` of a source that does not carry what its name says.
pub const STATUS_TROUBLE: i32 = 5;

/// One line of the left column: a source, or the line that holds the faders as keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    /// Position in the list of sources; `None` for the line of faders.
    pub index: Option<usize>,
    pub kind: i32,
}

/// The order of the left column: the virtual channels, what the console prepares for calls, the main
/// mix, combined sources, the faders as keys, then what the system chooses and the computer's inputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    pub lines: Vec<Line>,
    /// Positions in the list of sources of the faders, in the console's order.
    pub keys: Vec<usize>,
}

fn kind_number(kind: SourceKind) -> i32 {
    match kind {
        SourceKind::Virtual => KIND_VIRTUAL,
        SourceKind::Default => KIND_DEFAULT,
        SourceKind::Combined => KIND_COMBINED,
        SourceKind::Chat => KIND_CHAT,
        SourceKind::Main => KIND_MAIN,
        SourceKind::Fader => KIND_FADERS,
        SourceKind::Device => KIND_DEVICE,
    }
}

pub fn arrange(sources: &[SourceChoice]) -> Arrangement {
    let of = |kind: SourceKind| -> Vec<usize> {
        sources.iter().enumerate().filter(|(_, s)| s.kind == kind).map(|(i, _)| i).collect()
    };
    let mut lines = Vec::new();
    for kind in [SourceKind::Virtual, SourceKind::Chat, SourceKind::Main, SourceKind::Combined] {
        lines.extend(of(kind).into_iter().map(|i| Line { index: Some(i), kind: kind_number(kind) }));
    }
    let keys = of(SourceKind::Fader);
    if !keys.is_empty() {
        lines.push(Line { index: None, kind: KIND_FADERS });
    }
    for kind in [SourceKind::Default, SourceKind::Device] {
        lines.extend(of(kind).into_iter().map(|i| Line { index: Some(i), kind: kind_number(kind) }));
    }
    Arrangement { lines, keys }
}

impl Arrangement {
    /// Line and key of a source, as the page draws its jack: the key is -1 outside the faders, and
    /// both are -1 for a source that is not listed.
    pub fn place(&self, index: i32) -> (i32, i32) {
        let Ok(index) = usize::try_from(index) else { return (-1, -1) };
        if let Some(slot) = self.keys.iter().position(|k| *k == index)
            && let Some(row) = self.lines.iter().position(|l| l.index.is_none())
        {
            return (row as i32, slot as i32);
        }
        self.lines.iter().position(|l| l.index == Some(index)).map_or((-1, -1), |row| (row as i32, -1))
    }

    /// The line that holds the faders, or -1.
    pub fn group(&self) -> i32 {
        self.lines.iter().position(|l| l.index.is_none()).map_or(-1, |p| p as i32)
    }
}

fn rgb(argb: u32) -> Color {
    Color::from_rgb_u8((argb >> 16) as u8, (argb >> 8) as u8, argb as u8)
}

/// The lines of the left column and the keys of the faders, for the page.
pub fn rows(
    arrangement: &Arrangement,
    sources: &[SourceChoice],
    names: &[SharedString],
    details: &[SharedString],
    layout: &ConsoleLayout,
    combined: &[CombinedView],
) -> (Vec<SourceRow>, Vec<SourceKey>) {
    let text =
        |i: usize| (names.get(i).cloned().unwrap_or_default(), details.get(i).cloned().unwrap_or_default());
    let lines = arrangement
        .lines
        .iter()
        .map(|line| {
            let Some(i) = line.index else {
                return SourceRow { index: -1, kind: line.kind, ..SourceRow::default() };
            };
            let (name, _) = text(i);
            let choice = sources.get(i);
            let trouble = choice.map(|s| s.trouble.as_str()).filter(|t| !t.is_empty());
            let mine = choice
                .filter(|s| s.kind == SourceKind::Combined)
                .and_then(|s| combined.iter().find(|c| c.name == s.name));
            SourceRow {
                index: i as i32,
                kind: line.kind,
                name,
                detail: choice.map(|s| s.detail.as_str().into()).unwrap_or_default(),
                slug: mine.map(|c| c.slug.as_str().into()).unwrap_or_default(),
                status: match trouble {
                    Some(_) => STATUS_TROUBLE,
                    None => mine.map_or(-1, |c| crate::pages::computer::status_number(c.status)),
                },
                status_text: trouble
                    .or(mine.map(|c| c.status_text.as_str()))
                    .map(SharedString::from)
                    .unwrap_or_default(),
                recommended: sources.get(i).is_some_and(|s| s.recommended),
            }
        })
        .collect();
    let keys = arrangement
        .keys
        .iter()
        .map(|&i| {
            let (name, detail) = text(i);
            let fader = match sources.get(i).map(|s| &s.id) {
                Some(SourceId::Console(channel)) => layout.faders.iter().find(|f| f.channel == *channel),
                _ => None,
            };
            SourceKey {
                index: i as i32,
                name,
                detail,
                label: fader.map(|f| f.label.as_str().into()).unwrap_or_default(),
                colour: fader.and_then(|f| f.colour).map(rgb).unwrap_or_default(),
                has_colour: fader.is_some_and(|f| f.colour.is_some()),
            }
        })
        .collect();
    (lines, keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(kind: SourceKind, name: &str) -> SourceChoice {
        SourceChoice {
            id: SourceId::Node(name.to_owned()),
            name: name.to_owned(),
            detail: String::new(),
            kind,
            recommended: false,
            trouble: String::new(),
        }
    }

    fn sample() -> Vec<SourceChoice> {
        vec![
            choice(SourceKind::Default, "default"),
            choice(SourceKind::Combined, "clean"),
            choice(SourceKind::Chat, "chat"),
            choice(SourceKind::Main, "main"),
            choice(SourceKind::Fader, "one"),
            choice(SourceKind::Fader, "two"),
            choice(SourceKind::Device, "usb"),
        ]
    }

    #[test]
    fn the_column_runs_from_what_is_for_calls_to_the_other_inputs() {
        let a = arrange(&sample());
        let order: Vec<Option<usize>> = a.lines.iter().map(|l| l.index).collect();
        assert_eq!(order, [Some(2), Some(3), Some(1), None, Some(0), Some(6)]);
        assert_eq!(a.keys, [4, 5]);
        assert_eq!(a.group(), 3);
    }

    #[test]
    fn a_virtual_channel_comes_first() {
        let mut sources = sample();
        sources.push(choice(SourceKind::Virtual, "mine"));
        let a = arrange(&sources);
        assert_eq!(a.lines[0], Line { index: Some(7), kind: KIND_VIRTUAL });
    }

    #[test]
    fn a_source_in_trouble_says_so_in_place_of_its_status() {
        let mut sources = sample();
        sources[1].trouble = "It needs something.".into();
        sources[1].recommended = true;
        let names: Vec<SharedString> = sources.iter().map(|s| s.name.as_str().into()).collect();
        let a = arrange(&sources);
        let (rows, _) = rows(&a, &sources, &names, &names, &ConsoleLayout::default(), &[]);
        assert_eq!(rows[2].status, STATUS_TROUBLE);
        assert_eq!(rows[2].status_text, "It needs something.");
        assert_eq!(rows[0].status, -1);
    }

    #[test]
    fn a_fader_is_a_key_on_the_line_of_faders() {
        let a = arrange(&sample());
        assert_eq!(a.place(5), (3, 1));
        assert_eq!(a.place(0), (4, -1));
        assert_eq!(a.place(-1), (-1, -1));
        assert_eq!(a.place(40), (-1, -1));
    }

    #[test]
    fn without_faders_there_is_no_line_for_them() {
        let a = arrange(&[choice(SourceKind::Default, "default")]);
        assert_eq!(a.group(), -1);
        assert_eq!(a.lines.len(), 1);
    }
}
